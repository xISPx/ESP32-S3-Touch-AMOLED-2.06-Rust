//! WATCH — no_std Rust firmware for ESP32-S3-Touch-AMOLED-2.06.
//!
//! Dev firmware: CPU 80 MHz, I2C, PCF85063 RTC, AXP2101 telemetry, buttons
//! BOOT/PWR with debounce and short/long press, RWDT, CO5300 AMOLED (band
//! renderer, 3 watch faces), launcher, stopwatch, timer, alarm, settings and
//! XiaoZhi boot-slot switch. Stays awake for development.

#![no_std]
#![no_main]

mod apps;
mod board;
mod display;
mod fonts;
mod gfx;
mod imu;
mod input;
mod ota;
mod pedo;
mod power;
mod rtc;
mod settings;
mod touch;
mod trig;
mod ui;

use apps::{TimerPhase, WatchState, APP_ALARM, APP_BATTERY, APP_FACES, APP_SETTINGS, APP_STEPS, APP_STOPWATCH, APP_TIMER, APP_XIAOZHI};
use embassy_executor::Spawner;
use embassy_time::{Duration, Instant, Timer};
use esp_backtrace as _;
use esp_hal::Blocking;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::flash::{Config as FlashConfig, Flash};
use esp_hal::gpio::{Event, Input, InputConfig, Level, Output, OutputConfig, Pull, WakeupConfig};
use esp_hal::i2c::master::{Config as I2cConfig, I2c};
use esp_hal::rtc_cntl::sleep::{LowPower, RtcSleepConfig};
use esp_hal::rtc_cntl::{Rtc, RwdtStage, WakeupSource};
use esp_hal::system::software_reset;
use esp_hal::time::Duration as HalDuration;
use esp_hal::timer::timg::TimerGroup;
use input::{BtnEvent, Button};
use rtc::DateTime;
use touch::{Gesture, TouchTracker};

esp_bootloader_esp_idf::esp_app_desc!();

#[embassy_executor::task]
async fn heartbeat() {
    loop {
        log::info!("WATCH alive");
        Timer::after(Duration::from_secs(5)).await;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Face,
    FacePicker,
    Menu,
    App(u8),
}

fn render(
    screen: &mut display::Screen<'static>,
    view: View,
    state: &WatchState,
    menu_sel: usize,
    dt: &DateTime,
) {
    let t0 = Instant::now();
    let res = screen.render(|b| match view {
        View::Face => ui::draw_face(b, state.face, dt, state),
        View::FacePicker => ui::draw_face_picker(b, state.face, dt, state),
        View::Menu => ui::draw_menu(b, menu_sel, dt),
        View::App(i) => ui::draw_app(b, i as usize, dt, state),
    });
    if let Err(e) = res {
        log::error!("DISPLAY: render failed: {:?}", e);
    }
    log::debug!("DISPLAY: frame {} ms", (Instant::now() - t0).as_millis());
}

fn settings_from_state(state: &WatchState) -> settings::Settings {
    settings::Settings {
        face: state.face,
        brightness_idx: state.brightness_idx,
        alarm_hour: state.alarm.hour,
        alarm_minute: state.alarm.minute,
        alarm_enabled: state.alarm.enabled,
    }
}

fn persist(flash: &mut Flash<'_, Blocking>, state: &WatchState) {
    let s = settings_from_state(state);
    if let Err(e) = settings::save(flash, &s) {
        log::error!("SETTINGS: save failed: {:?}", e);
    }
}

fn update_power(i2c: &mut I2c<'_, Blocking>, state: &mut WatchState) -> bool {
    match power::read_status(i2c) {
        Ok(p) => {
            let changed = state.stats.battery_pct != p.percent
                || state.stats.charging != p.charging
                || state.stats.vbus_in != p.vbus_in
                || state.stats.battery_mv != p.battery_mv
                || state.stats.vbus_mv != p.vbus_mv;
            state.stats.battery_pct = p.percent;
            state.stats.charging = p.charging;
            state.stats.vbus_in = p.vbus_in;
            state.stats.battery_mv = p.battery_mv;
            state.stats.vbus_mv = p.vbus_mv;
            state.stats.system_mv = p.system_mv;
            changed
        }
        Err(_) => false,
    }
}

#[esp_hal::main]
async fn main(spawner: Spawner) {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::_80MHz);
    let peripherals = esp_hal::init(config);

    let wake = esp_hal::rtc_cntl::wakeup_cause();
    let timer_only_wake = wake.contains(WakeupSource::Timer)
        && !wake.iter().any(|s| s != WakeupSource::Timer);

    // Early hardware shared by the full boot path and the minimal timer-wake path.
    // Shared I2C bus: SCL=GPIO14, SDA=GPIO15.
    let i2c_cfg = I2cConfig::default().with_frequency(esp_hal::time::Rate::from_khz(100));
    let mut i2c = match I2c::new(peripherals.I2C0, i2c_cfg) {
        Ok(bus) => bus.with_sda(peripherals.GPIO15).with_scl(peripherals.GPIO14),
        Err(_) => {
            let d = Delay::new();
            loop {
                d.delay_millis(500);
            }
        }
    };

    // Flash: otadata slot switching + persistent settings in `selector`.
    let mut flash = match Flash::new(peripherals.FLASH, FlashConfig::default()) {
        Ok(f) => f,
        Err(_) => loop {},
    };
    let saved = settings::load(&mut flash);

    let mut rtc_dt = match rtc::read_datetime(&mut i2c) {
        Ok(dt) => dt,
        Err(_) => rtc::DateTime {
            year: 2026,
            month: 1,
            day: 1,
            weekday: 4,
            hour: 0,
            minute: 0,
            second: 0,
        },
    };

    // Buttons: BOOT=GPIO0 (active low, pull-up), PWR=GPIO10 (active high, pull-down).
    let mut boot_pin = Input::new(
        peripherals.GPIO0,
        InputConfig::default().with_pull(Pull::Up),
    );
    let mut pwr_pin = Input::new(
        peripherals.GPIO10,
        InputConfig::default().with_pull(Pull::Down),
    );
    boot_pin.listen(Event::LowLevel);
    pwr_pin.listen(Event::HighLevel);
    let wake_cfg = WakeupConfig::default().with_low_power_path(true);
    let boot_wake_ok = boot_pin.apply_wakeup_config(&wake_cfg).is_ok();
    let pwr_wake_ok = pwr_pin.apply_wakeup_config(&wake_cfg).is_ok();

    let mut lp = LowPower::new(peripherals.LPWR);

    // Minimal path for RTC-timer wakes: stay quiet unless the alarm is due.
    let mut woke_for_alarm = false;
    if timer_only_wake {
        let s = saved.unwrap_or_default();
        let alarm_due = s.alarm_enabled
            && rtc_dt.hour == s.alarm_hour
            && rtc_dt.minute == s.alarm_minute
            && rtc_dt.second <= 1;
        if !alarm_due {
            let wait_ms = (60u64 - (rtc_dt.second.min(59) as u64)) * 1000 + 300;
            lp.set_wakeup_deadline(
                esp_hal::time::Instant::now() + HalDuration::from_millis(wait_ms),
            );
            lp.sleep_deep(RtcSleepConfig::default());
        }
        woke_for_alarm = true;
    }

    // Full boot / alarm-wake path.
    esp_log::init_usb!(peripherals);
    log::info!("WATCH boot: esp-hal 1.3.0 + Embassy (80 MHz, dev mode)");
    if wake.is_empty() {
        log::info!("Wake cause: boot/reset");
    } else {
        log::info!("Wake cause: {:?}", wake);
    }
    log::info!(
        "BOOT wake config {}  PWR wake config {}",
        if boot_wake_ok { "OK" } else { "ERR" },
        if pwr_wake_ok { "OK" } else { "ERR" }
    );

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    let mut boot_btn = Button::new(boot_pin.is_low());
    let mut pwr_btn = Button::new(pwr_pin.is_high());

    // Vibration motor (GPIO18, active high).
    let mut motor = Output::new(peripherals.GPIO18, Level::Low, OutputConfig::default());

    // Shared delay helper (display reset + touch reset).
    let mut delay = Delay::new();

    // PMU AXP2101 telemetry setup.
    match power::init(&mut i2c) {
        Ok(()) => log::info!("POWER: AXP2101 ADC channels enabled"),
        Err(e) => log::error!("POWER: AXP2101 init failed: {:?}", e),
    }

    // Touch FT3168: release reset (GPIO9, active low pulse) and probe 0x38.
    let mut tp_rst = Output::new(peripherals.GPIO9, Level::Low, OutputConfig::default());
    match touch::init(&mut i2c, &mut tp_rst, &mut delay) {
        Ok(()) => log::info!("TOUCH: FT3168 ready at 0x{:02X}", touch::FT_ADDR),
        Err(e) => log::error!("TOUCH: FT3168 init failed: {:?}", e),
    }
    let mut touch_tracker = TouchTracker::new();

    // IMU QMI8658C accelerometer for the software pedometer.
    let imu_ok = match imu::init(&mut i2c) {
        Ok(true) => {
            log::info!("IMU: QMI8658 accelerometer configured (±4 g, 112 Hz)");
            true
        }
        Ok(false) => {
            log::info!("IMU: QMI8658 accelerometer already configured");
            true
        }
        Err(e) => {
            log::error!("IMU: QMI8658 init failed: {:?}", e);
            false
        }
    };

    let mut pedo = pedo::SoftwarePedometer::new();
    let mut state = WatchState::new();
    update_power(&mut i2c, &mut state);
    state.stats.steps = pedo.steps();
    log::info!("PEDO: steps={} (persistent)", state.stats.steps);
    log::info!(
        "POWER: battery={} charging={} vbus={} mv={}",
        state.stats.battery_pct,
        state.stats.charging,
        state.stats.vbus_in,
        state.stats.battery_mv
    );
    log::info!(
        "RTC: {:04}-{:02}-{:02} {:02}:{:02}:{:02} (weekday {})",
        rtc_dt.year, rtc_dt.month, rtc_dt.day, rtc_dt.hour, rtc_dt.minute, rtc_dt.second, rtc_dt.weekday
    );

    // Display CO5300: init QSPI and show the first watch face.
    log::info!("DISPLAY: init CO5300...");
    let mut lcd_rst = display::make_reset_pin(peripherals.GPIO8);
    let lcd_spi = match display::init_spi(
        peripherals.SPI2,
        peripherals.GPIO11,
        peripherals.GPIO12,
        peripherals.GPIO4,
        peripherals.GPIO5,
        peripherals.GPIO6,
        peripherals.GPIO7,
    ) {
        Ok(spi) => spi,
        Err(e) => {
            log::error!("DISPLAY: SPI init failed: {:?}", e);
            loop {
                Timer::after(Duration::from_secs(1)).await;
            }
        }
    };
    let mut screen = display::Screen::new(lcd_spi);
    if let Err(e) = screen.init(&mut lcd_rst, &mut delay) {
        log::error!("DISPLAY: init failed: {:?}", e);
        loop {
            Timer::after(Duration::from_secs(1)).await;
        }
    }
    if let Some(s) = saved {
        state.face = s.face;
        state.brightness_idx = s.brightness_idx;
        state.alarm.hour = s.alarm_hour;
        state.alarm.minute = s.alarm_minute;
        state.alarm.enabled = s.alarm_enabled;
        log::info!(
            "SETTINGS: loaded face={} brightness={}% alarm={:02}:{:02} {}",
            ui::face_name(state.face),
            state.brightness_pct(),
            state.alarm.hour,
            state.alarm.minute,
            if state.alarm.enabled { "on" } else { "off" }
        );
    } else {
        log::info!("SETTINGS: using defaults (face=MINIMAL brightness=45%)");
    }
    let mut menu_sel: usize = 0;
    let mut view = View::Face;
    if woke_for_alarm {
        state.alarm_ringing = true;
        state.alarm_armed = false;
        state.ring_started = Some(Instant::now());
        log::info!("ALARM: ringing (woke from deep sleep)");
        view = View::App(APP_ALARM as u8);
    }

    // Draw the first frame while the panel brightness is still 0, then turn it on:
    // avoids flashing uninitialised GRAM (green frame) on wake from deep sleep.
    render(&mut screen, view, &state, menu_sel, &rtc_dt);
    if let Err(e) = screen.set_brightness(state.brightness_pct()) {
        log::error!("DISPLAY: brightness failed: {:?}", e);
    }
    log::info!(
        "UI ready: face={} brightness={}% view={}",
        ui::face_name(state.face),
        state.brightness_pct(),
        if woke_for_alarm { "ALARM" } else { "FACE" }
    );

    spawner.spawn(heartbeat().unwrap());

    // RTC watchdog: 5 s timeout, fed continuously in dev mode.
    let mut rtc_ctrl = Rtc::new(peripherals.RTC_TIMER);
    rtc_ctrl
        .rwdt
        .set_timeout(RwdtStage::Stage0, HalDuration::from_secs(5));
    rtc_ctrl.rwdt.enable();

    let mut last_rtc_poll = Instant::now();
    let mut last_power_poll = Instant::now();
    let mut last_step_poll = Instant::now();
    let mut last_anim = Instant::now();
    let mut last_activity = Instant::now();

    loop {
        Timer::after(Duration::from_millis(20)).await;
        let now = Instant::now();
        rtc_ctrl.rwdt.feed();

        // ---- Timer expiry (background) ----
        if state.timer.poll() {
            log::info!("TIMER: time up");
            state.ring_started = Some(now);
            view = View::App(APP_TIMER as u8);
            last_anim = now;
            render(&mut screen, view, &state, menu_sel, &rtc_dt);
        }

        // ---- Vibration pattern (alarm / timer) ----
        if let Some(t0) = state.ring_started {
            if !state.is_ringing() {
                state.ring_started = None;
                motor.set_low();
            } else if now - t0 >= Duration::from_millis(15_000) {
                motor.set_low();
            } else {
                let ms = (now - t0).as_millis();
                if (ms / 400) % 2 == 0 {
                    motor.set_high();
                } else {
                    motor.set_low();
                }
            }
        } else {
            motor.set_low();
        }

        // ---- RTC poll (~300 ms) ----
        if now - last_rtc_poll >= Duration::from_millis(300) {
            last_rtc_poll = now;
            if let Ok(dt) = rtc::read_datetime(&mut i2c) {
                let second_changed = dt.second != rtc_dt.second;
                rtc_dt = dt;
                if second_changed && matches!(view, View::Face | View::FacePicker) {
                    render(&mut screen, view, &state, menu_sel, &rtc_dt);
                }

                let matches = state.alarm.enabled
                    && dt.hour == state.alarm.hour
                    && dt.minute == state.alarm.minute;
                if !matches {
                    state.alarm_armed = true;
                }
                if matches
                    && state.alarm_armed
                    && dt.second <= 1
                    && !state.alarm_ringing
                {
                    state.alarm_armed = false;
                    state.alarm_ringing = true;
                    state.ring_started = Some(now);
                    log::info!("ALARM: ringing at {:02}:{:02}", dt.hour, dt.minute);
                    view = View::App(APP_ALARM as u8);
                    last_anim = now;
                    render(&mut screen, view, &state, menu_sel, &rtc_dt);
                }
            }
        }

        // ---- Software pedometer (accelerometer sampled each ~20 ms loop) ----
        if imu_ok && now - last_step_poll >= Duration::from_millis(20) {
            last_step_poll = now;
            if pedo.update(&mut i2c, now) {
                state.stats.steps = pedo.steps();
                last_activity = now;
                log::info!("PEDO: steps={}", state.stats.steps);
                if matches!(view, View::Face | View::FacePicker)
                    || matches!(view, View::App(i) if i as usize == APP_STEPS)
                {
                    render(&mut screen, view, &state, menu_sel, &rtc_dt);
                }
            }
        }

        // ---- PMU poll (every 2 s) ----
        if now - last_power_poll >= Duration::from_secs(2) {
            last_power_poll = now;
            if update_power(&mut i2c, &mut state) {
                if matches!(view, View::Face | View::FacePicker)
                    || matches!(view, View::App(i) if i as usize == APP_BATTERY)
                {
                    render(&mut screen, view, &state, menu_sel, &rtc_dt);
                }
            }
        }

        // ---- Live app redraws (stopwatch / timer / ringing flash) ----
        let animate = match view {
            View::App(i) => {
                let i = i as usize;
                (i == APP_STOPWATCH && state.stopwatch.running())
                    || (i == APP_TIMER
                        && (state.timer.phase == TimerPhase::Running
                            || state.timer.phase == TimerPhase::Done))
                    || (i == APP_ALARM && state.alarm_ringing)
            }
            _ => false,
        };
        if animate && now - last_anim >= Duration::from_millis(150) {
            last_anim = now;
            render(&mut screen, view, &state, menu_sel, &rtc_dt);
        }

        // ---- BOOT button ----
        // ---- Buttons + touch gestures mapped to actions ----
        let mut boot_ev = boot_btn.update(boot_pin.is_low(), now);
        let mut pwr_ev = pwr_btn.update(pwr_pin.is_high(), now);

        // Poll FT3168 and recognize gestures.
        let tp_point = touch::read(&mut i2c).unwrap_or(None);
        if let Some(g) = touch_tracker.update(now, tp_point) {
            log::info!("TOUCH: {:?}", g);
            last_activity = now;
            if state.alarm_ringing {
                // Any touch dismisses a ringing alarm.
                pwr_ev = Some(BtnEvent::Short);
            } else if state.timer.phase == TimerPhase::Done {
                pwr_ev = Some(BtnEvent::Short);
            } else {
                match (view, g) {
                    (View::Face, Gesture::SwipeLeft)
                    | (View::FacePicker, Gesture::SwipeLeft) => boot_ev = Some(BtnEvent::Short),
                    (View::Face, Gesture::SwipeRight) => {
                        state.face = (state.face + ui::FACE_COUNT - 1) % ui::FACE_COUNT;
                        log::info!("FACE -> {}", ui::face_name(state.face));
                        persist(&mut flash, &state);
                        render(&mut screen, view, &state, menu_sel, &rtc_dt);
                    }
                    (View::FacePicker, Gesture::SwipeRight) => {
                        state.face = (state.face + ui::FACE_COUNT - 1) % ui::FACE_COUNT;
                        log::info!("FACE preview -> {}", ui::face_name(state.face));
                        render(&mut screen, view, &state, menu_sel, &rtc_dt);
                    }
                    (View::Face, Gesture::SwipeUp) => {
                        view = View::Menu;
                        menu_sel = 0;
                        render(&mut screen, view, &state, menu_sel, &rtc_dt);
                    }
                    (View::Face, Gesture::SwipeDown)
                    | (View::Face, Gesture::LongPress(..)) => {
                        view = View::FacePicker;
                        render(&mut screen, view, &state, menu_sel, &rtc_dt);
                    }
                    (View::FacePicker, Gesture::Tap(..))
                    | (View::FacePicker, Gesture::SwipeDown)
                    | (View::FacePicker, Gesture::SwipeUp) => pwr_ev = Some(BtnEvent::Short),
                    (View::Menu, Gesture::SwipeUp) => boot_ev = Some(BtnEvent::Short),
                    (View::Menu, Gesture::SwipeDown) => {
                        menu_sel = (menu_sel + ui::MENU.len() - 1) % ui::MENU.len();
                        render(&mut screen, view, &state, menu_sel, &rtc_dt);
                    }
                    (View::Menu, Gesture::SwipeRight) => pwr_ev = Some(BtnEvent::Long),
                    (View::Menu, Gesture::Tap(x, y)) => {
                        let yi = y as i32;
                        let xi = x as i32;
                        if (72..456).contains(&yi) && (22..=388).contains(&xi) {
                            menu_sel = ((yi - 72) / 48).clamp(0, 7) as usize;
                            pwr_ev = Some(BtnEvent::Short);
                        }
                    }
                    (View::App(_), Gesture::Tap(..)) => boot_ev = Some(BtnEvent::Short),
                    (View::App(i), Gesture::LongPress(..))
                        if i as usize == APP_ALARM || i as usize == APP_STEPS =>
                    {
                        boot_ev = Some(BtnEvent::Long)
                    }
                    (View::App(_), Gesture::SwipeRight) => pwr_ev = Some(BtnEvent::Long),
                    (View::App(_), Gesture::SwipeLeft) => pwr_ev = Some(BtnEvent::Short),
                    _ => {}
                }
            }
        }

        if let Some(ev) = boot_ev {
            log::debug!("BOOT: {:?}", ev);
            last_activity = now;
            if state.alarm_ringing {
                state.alarm_ringing = false;
                state.ring_started = None;
                log::info!("ALARM: dismissed");
                render(&mut screen, view, &state, menu_sel, &rtc_dt);
            } else if state.timer.phase == TimerPhase::Done {
                state.timer.reset();
                state.ring_started = None;
                log::info!("TIMER: dismissed");
                render(&mut screen, view, &state, menu_sel, &rtc_dt);
            } else {
                match ev {
                    BtnEvent::Short => match view {
                        View::Face => {
                            state.face = (state.face + 1) % ui::FACE_COUNT;
                            log::info!("FACE -> {}", ui::face_name(state.face));
                            persist(&mut flash, &state);
                            render(&mut screen, view, &state, menu_sel, &rtc_dt);
                        }
                        View::FacePicker => {
                            state.face = (state.face + 1) % ui::FACE_COUNT;
                            log::info!("FACE preview -> {}", ui::face_name(state.face));
                            render(&mut screen, view, &state, menu_sel, &rtc_dt);
                        }
                        View::Menu => {
                            menu_sel = (menu_sel + 1) % ui::MENU.len();
                            render(&mut screen, view, &state, menu_sel, &rtc_dt);
                        }
                        View::App(i) => match i as usize {
                            APP_STOPWATCH => {
                                state.stopwatch.toggle();
                                log::info!(
                                    "STOPWATCH: {}",
                                    if state.stopwatch.running() { "start" } else { "stop" }
                                );
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                            APP_TIMER => {
                                if state.timer.phase == TimerPhase::Idle {
                                    state.timer.next_preset();
                                    log::info!("TIMER: preset {} min", state.timer.preset_min());
                                } else {
                                    state.timer.toggle();
                                    log::info!(
                                        "TIMER: {:?}",
                                        state.timer.phase
                                    );
                                }
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                            APP_ALARM => {
                                state.alarm.next_hour();
                                persist(&mut flash, &state);
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                            APP_SETTINGS => {
                                let pct = state.next_brightness();
                                let _ = screen.set_brightness(pct);
                                log::info!("SETTINGS: brightness {}%", pct);
                                persist(&mut flash, &state);
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                            _ => {
                                view = View::Menu;
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                        },
                    },
                    BtnEvent::Long => {
                        if let View::App(i) = view {
                            match i as usize {
                                APP_ALARM => {
                                    state.alarm.enabled = !state.alarm.enabled;
                                    log::info!(
                                        "ALARM: {}",
                                        if state.alarm.enabled { "on" } else { "off" }
                                    );
                                    persist(&mut flash, &state);
                                    render(&mut screen, view, &state, menu_sel, &rtc_dt);
                                }
                                APP_STEPS => {
                                    pedo.reset();
                                    state.stats.steps = 0;
                                    log::info!("PEDO: steps reset");
                                    render(&mut screen, view, &state, menu_sel, &rtc_dt);
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }

        // ---- PWR button ----
        if let Some(ev) = pwr_ev {
            log::debug!("PWR: {:?}", ev);
            last_activity = now;
            if state.alarm_ringing {
                state.alarm_ringing = false;
                state.ring_started = None;
                log::info!("ALARM: dismissed");
                render(&mut screen, view, &state, menu_sel, &rtc_dt);
            } else if state.timer.phase == TimerPhase::Done {
                state.timer.reset();
                state.ring_started = None;
                log::info!("TIMER: dismissed");
                render(&mut screen, view, &state, menu_sel, &rtc_dt);
            } else {
                match ev {
                    BtnEvent::Short => match view {
                        View::Face => {
                            view = View::Menu;
                            menu_sel = 0;
                            render(&mut screen, view, &state, menu_sel, &rtc_dt);
                        }
                        View::FacePicker => {
                            view = View::Face;
                            log::info!("FACE selected: {}", ui::face_name(state.face));
                            persist(&mut flash, &state);
                            render(&mut screen, view, &state, menu_sel, &rtc_dt);
                        }
                        View::Menu => {
                            if menu_sel == APP_FACES {
                                view = View::FacePicker;
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            } else {
                                if menu_sel == APP_BATTERY {
                                    update_power(&mut i2c, &mut state);
                                }
                                view = View::App(menu_sel as u8);
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                        }
                        View::App(i) => match i as usize {
                            APP_XIAOZHI => {
                                let slot = settings::load_xiaozhi_slot(&mut flash);
                                log::info!(
                                    "XIAOZHI: writing otadata (ota_{}) and rebooting...",
                                    slot
                                );
                                let _ = screen.render(|b| ui::draw_starting(b));
                                Timer::after(Duration::from_millis(300)).await;
                                match ota::set_boot_slot(&mut flash, slot) {
                                    Ok(()) => {
                                        Timer::after(Duration::from_millis(200)).await;
                                        software_reset()
                                    }
                                    Err(e) => {
                                        log::error!("XIAOZHI: otadata write failed: {:?}", e);
                                        view = View::Menu;
                                        render(&mut screen, view, &state, menu_sel, &rtc_dt);
                                    }
                                }
                            }
                            APP_STOPWATCH => {
                                state.stopwatch.reset();
                                log::info!("STOPWATCH: reset");
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                            APP_TIMER => {
                                state.timer.reset();
                                log::info!("TIMER: reset");
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                            APP_ALARM => {
                                state.alarm.next_minute();
                                persist(&mut flash, &state);
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                            _ => {
                                view = View::Menu;
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                        },
                    },
                    BtnEvent::Long => {
                        if state.alarm_ringing {
                            state.alarm_ringing = false;
                        }
                        if state.timer.phase == TimerPhase::Done {
                            state.timer.reset();
                        }
                        state.ring_started = None;
                        match view {
                            View::App(_) => {
                                view = View::Menu;
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                            View::Menu | View::FacePicker => {
                                view = View::Face;
                                log::info!("HOME: {}", ui::face_name(state.face));
                                render(&mut screen, view, &state, menu_sel, &rtc_dt);
                            }
                            View::Face => {}
                        }
                    }
                }
            }
        }

        // ---- Deep sleep on inactivity (face only, nothing running) ----
        if view == View::Face
            && !state.is_ringing()
            && !state.stopwatch.running()
            && state.timer.phase == TimerPhase::Idle
            && now - last_activity >= Duration::from_secs(15)
        {
            log::info!(
                "SLEEP: idle 15 s -> deep sleep until next minute (sec {})",
                rtc_dt.second
            );
            let _ = screen.set_brightness(0);
            motor.set_low();
            tp_rst.set_low();
            rtc_ctrl.rwdt.disable();
            rtc_ctrl.rwdt.feed();
            let wait_ms = (60u64 - (rtc_dt.second.min(59) as u64)) * 1000 + 300;
            lp.set_wakeup_deadline(
                esp_hal::time::Instant::now() + HalDuration::from_millis(wait_ms),
            );
            lp.sleep_deep(RtcSleepConfig::default());
        }
    }
}
