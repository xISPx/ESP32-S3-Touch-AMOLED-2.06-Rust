# Waveshare ESP32-S3-Touch-AMOLED-2.06 — Rust Watch

**English** | [Русский](README.ru.md)

**`no_std` Rust smartwatch firmware for the Waveshare ESP32-S3-Touch-AMOLED-2.06 board** — built with [`esp-hal`](https://github.com/esp-rs/esp-hal) 1.3 + [Embassy](https://embassy.dev/). Includes full hardware documentation (English & Russian), three watch faces, touch & button UI, applications, power telemetry from AXP2101, deep sleep with RTC/button wake-up, persistent settings and a dual-image setup with the original **XiaoZhi AI** firmware.

> Board: **Waveshare ESP32-S3-Touch-AMOLED-2.06** (ESP32-S3, 2.06″ 410×502 AMOLED, FT3168 touch, AXP2101 PMU, PCF85063 RTC, QMI8658C IMU, ES8311/ES7210 audio). Detailed board documentation is in the [`ESP32-S3-Touch-AMOLED-2.06/`](ESP32-S3-Touch-AMOLED-2.06/) folder (mostly Russian; datasheets and schematics are language-independent).

> 🌐 **Flash in your browser (no tools needed):** [Online flasher — English](https://xispx.github.io/ESP32-S3-Touch-AMOLED-2.06-Rust/) · [Онлайн-прошивальщик — Русский](https://xispx.github.io/ESP32-S3-Touch-AMOLED-2.06-Rust/ru/)
> 📦 **Ready-made firmware:** [GitHub Releases v0.1.0](https://github.com/xISPx/ESP32-S3-Touch-AMOLED-2.06-Rust/releases/tag/v0.1.0)

---

## Contents

- [Features](#features)
- [Hardware platform](#hardware-platform)
- [Firmware architecture](#firmware-architecture)
- [Controls](#controls)
- [Watch faces and apps](#watch-faces-and-apps)
- [Power management and deep sleep](#power-management-and-deep-sleep)
- [Dual-image: WATCH + original XiaoZhi AI](#dual-image-watch--original-xiaozhi-ai)
- [Repository structure](#repository-structure)
- [Build and flash](#build-and-flash)
- [Documentation](#documentation)
- [Status and roadmap](#status-and-roadmap)
- [License](#license)

---

## Features

- **`no_std` Rust** (`#![no_std]`, `#![no_main]`), with no PSRAM, TF card, audio or BLE in the watch image.
- **3 watch faces** with live time from the PCF85063 RTC:
  - **Minimal** — large `HH:MM`, weekday, date, seconds, steps and battery level.
  - **Info Dashboard** — large clock + 2×2 tiles (Battery, Steps, Alarm, Timer) and day progress bar.
  - **Analog Classic** — round dial with 60 ticks, hour/minute/second hands, date and battery level.
- **CO5300 AMOLED display** 410×502 over 80 MHz QSPI: band renderer (16-row strips, RGB565), anti-aliased NotoSans fonts (SMALL / MEDIUM / LARGE), rounded cards, circles, lines and progress bars.
- **FT3168 capacitive touch** (I²C): tap, long tap, swipes ←/→/↑/↓.
- **BOOT / PWR buttons**: debouncing, short and long (>0.7 s) press; the release of the button that woke the board from deep sleep is ignored.
- **Application menu** (8 items): Faces, XiaoZhi AI, Stopwatch, Timer, Alarm, Steps, Settings, Battery/Diagnostics.
- **Stopwatch**, **Timer** (presets 1/3/5/10/15/30/60 min, pause/resume, reset, vibration on completion), **Alarm** (time, on/off, wake from deep sleep, vibration).
- **AXP2101 telemetry**: charging state, battery voltage (mV), VBUS presence, charge status; shown on faces and in the Battery app.
- **Steps**: software pedometer from the QMI8658C accelerometer (magnitude peaks with gravity low-pass, hysteresis and 280 ms refractory interval); the counter is stored in RTC-backed persistent memory (survives deep sleep/reset) and reset by holding BOOT in the Steps app (counts while the watch is awake; the on-chip QMI8658 pedometer engine did not emit events on this board).
- **Persistent settings** in the `selector` flash partition: watch face, brightness, alarm (time + on/off) with CRC32.
- **Deep sleep** after 15 s of idle time on a watch face: display off, touch held in reset, watchdog disabled; wake-up by buttons or by an RTC timer at the next minute boundary; a minimal timer-wake path avoids initializing USB/display/touch.
- **Dual-image**: stock ESP-IDF bootloader, WATCH in `factory`, original XiaoZhi v2.6.0 in `ota_0`/`ota_1`; launch XiaoZhi from the WATCH menu, return to WATCH by holding BOOT (~3 s) in XiaoZhi (patched build).
- **Documentation**: detailed Russian-language board guide (pinout, display, power, examples, flashing), plus datasheets (PDF), schematics and mechanical drawings.

---

## Hardware platform

| Component | Parameters | Use in WATCH |
| --- | --- | --- |
| MCU | ESP32-S3 (Xtensa LX7, up to 240 MHz) | 80 MHz in active mode |
| Flash | 32 MB (QIO, 80 MHz) | Dual-image partition table, settings |
| PSRAM | 8 MB (unused) | Deliberately not used by WATCH |
| Display | CO5300 AMOLED, 410×502, 600 nits, QSPI, 22 px column offset | `display.rs` driver, band renderer |
| Touch | FT3168 (FT5x06-compatible), I²C `0x38`, INT GPIO38, RESET GPIO9 | `touch.rs` driver + gesture recognizer |
| PMU | AXP2101, I²C `0x34` | ADC, charge state, battery/VBUS voltages |
| RTC | PCF85063 (ATL), I²C `0x51` | Exact time/date, minute wake-ups |
| IMU | QMI8658C, I²C `0x6B` | Accelerometer ±4 g / 112 Hz for software pedometer (gyroscope reserved for wrist raise) |
| Audio | ES8311 / ES7210 / NS4150B | Not used by WATCH (used by XiaoZhi) |
| Vibration | Motor on GPIO18 (active high) | 400 ms pattern, 15 s for alarm/timer |
| USB | Native USB Serial/JTAG (GPIO19/20) | Logs, flashing |

### Pinout (main signals)

| Signal | GPIO |
| --- | --- |
| I²C SCL / SDA | 14 / 15 |
| BOOT (active low) / PWR (active high) | 0 / 10 |
| LCD SIO0..3 | 4 / 5 / 6 / 7 |
| LCD RESET / SCLK / CS | 8 / 11 / 12 |
| LCD TE | 13 |
| Touch RESET / INT | 9 / 38 |
| RTC INT | 39 |
| IMU INT1 | 21 |
| Motor | 18 |

Full pin map: [`watch/src/board/pins.rs`](watch/src/board/pins.rs).

---

## Firmware architecture

```text
watch/src/
├── main.rs        — init, view state machine (Face/FacePicker/Menu/App),
│                    event loop, sleep/wake, vibration
├── apps.rs        — WatchState, Stats, StopwatchState, TimerState, AlarmState
├── board/pins.rs  — GPIO map (single source of truth)
├── display.rs     — CO5300 driver (QSPI, commands, window, brightness), Screen::render bands
├── gfx.rs         — Band renderer: RGB565 blend, rect/round_rect, circle/ring, thick lines, text
├── imu.rs         — QMI8658C accelerometer driver (±4 g, 112 Hz, I2C 0x6B)
├── pedo.rs        — software pedometer (acceleration magnitude peaks) + RTC-persistent steps
├── fonts.rs       — generated anti-aliased fonts (SMALL/MEDIUM/LARGE)
├── ui.rs          — watch faces, menu, app screens
├── input.rs       — Button: 60 ms debounce, Short/Long (700 ms)
├── touch.rs       — FT3168 + TouchTracker (Tap/LongPress/Swipe)
├── power.rs       — AXP2101 (ADC channels, status, percent, voltages)
├── rtc.rs         — PCF85063 (BCD read/write)
├── settings.rs    — settings in `selector` (0x720000) + XiaoZhi slot (0x721000)
├── ota.rs         — write/erase `otadata` for boot-slot switching
├── trig.rs        — sin/cos table for analog hands
└── tools/         — host helper scripts (font generator)
```

**Rendering**: the panel is drawn in horizontal bands of 16 rows. For each band the RGB565 buffer (13 KB) is cleared, filled with clipped primitives and pushed to the CO5300 (window `0x2A/0x2B`, RAMWR `0x2C`, pixel data `0x32` in Quad mode). The first frame after wake-up is rendered at brightness 0; brightness is enabled only after the whole frame has been written — this eliminates the green uninitialized-GRAM flash.

**Dependencies**: `esp-hal 1.3.0` (`esp32s3`, `unstable`, `rt`), `embassy-executor 0.10.0`, `embassy-time 0.5.2`, `esp-rtos 0.5.0`, `esp-bootloader-esp-idf 0.7.0`, `esp-log 0.1.0`, `esp-backtrace 0.21.0`, `log 0.4`; toolchain `esp` (Xtensa Rust 1.100.0.0 via `espup`).

---

## Controls

### Buttons

| Action | Watch face | Menu | Face picker | Application |
| --- | --- | --- | --- | --- |
| **BOOT** short | next face | next item | next face | primary action |
| **PWR** short | open menu | select item | confirm selection | secondary action / back |
| **BOOT** long | — | — | — | Alarm: ON/OFF |
| **PWR** long | — | back to face | confirm | back to menu |

### Touch (FT3168)

| Gesture | Watch face | Menu | Face picker | Application |
| --- | --- | --- | --- | --- |
| **Swipe ← / →** | next / previous face | → back to face | cycle faces | ← secondary, → back |
| **Swipe ↑** | open menu | next item | confirm | — |
| **Swipe ↓** | open face picker | previous item | confirm | — |
| **Tap** | — | open row by coordinates | confirm | primary action |
| **Long tap** | open face picker | — | — | Alarm: ON/OFF |

Note: when woken from deep sleep by a button, its release is ignored — no action is triggered.

### App actions

- **Stopwatch**: BOOT/tap — start/stop; PWR/swipe ← — reset; hold PWR / swipe → — back.
- **Timer**: idle — BOOT/tap cycles duration, PWR/swipe ← starts; running — BOOT/tap pauses/resumes, PWR/swipe ← resets; on expiry — vibration, `TIME UP`, automatic screen switch; acknowledge with BOOT/PWR/tap; hold PWR — back.
- **Alarm**: BOOT/tap — hour +1, PWR/swipe ← — minute +1, long BOOT/tap — ON/OFF, hold PWR / swipe → — back. Wakes from deep sleep at the minute boundary (15 s vibration, `ALARM!`).
- **Settings**: BOOT/tap — brightness (15/30/45/65/85/100 %), PWR/swipe ← — back; value is persisted.
- **XiaoZhi AI**: confirmation screen; PWR/tap — write `otadata` and reboot into XiaoZhi; BOOT/swipe → — back.
- **Steps**: shows the current step count (LARGE digits), goal 8000 with progress bar; hold BOOT (or long tap) — reset counter to 0; PWR/swipe → — back. Steps are also shown on Minimal, Info Dashboard and Analog faces; detected steps keep the watch awake (idle sleep timer is extended).
- **Battery**: percentage, battery voltage, status (charging/USB/on battery), VBUS, PMU address.

---

## Watch faces and apps

- **Minimal**: weekday (accent), date, large `HH:MM` (LARGE 96 px), seconds, divider, `STEPS` and real AXP2101 battery level.
- **Info Dashboard**: clock on the left, weekday/date/seconds on the right; `BATTERY`, `STEPS` (goal 8000), `ALARM`, `TIMER` tiles; day progress bar.
- **Analog Classic**: outer rings, 60 minute ticks (hour markers thicker, 12 o'clock accent), 12/3/6/9 numerals, hands, center hub, date and `STEPS … BAT …%` footer.
- **Menu**: 8 rows with colored icon tiles, selected-item highlight, current time in the header.
- **Face picker**: full-screen preview + top banner `BOOT: NEXT  PWR: SET`.

Fonts are generated by [`watch/tools/gen_fonts.py`](watch/tools/gen_fonts.py) from NotoSans (Regular 17 px, Bold 26 px, Display Bold 96 px for digits) as 8-bit alpha masks.

---

## Power management and deep sleep

1. **Active mode**: CPU at 80 MHz, RTC poll every ~300 ms, PMU poll every 2 s, screen refresh when seconds/data change.
2. **Sleep condition**: view is `Face`, no active alarm/timer/ring, stopwatch stopped, and **15 s** without input.
3. **Preparation**: brightness 0, motor off, TP_RESET held low, RWDT disabled; `LowPower::set_wakeup_deadline()` schedules the next minute boundary (+300 ms), then `sleep_deep(RtcSleepConfig::default())` (note: not `deep()`, which turns off the RTC regulator and breaks timer wake-up).
4. **Button wake-up** (BOOT/PWR via GPIO wake low-power path): full boot, settings reload, first frame at brightness 0, then brightness on.
5. **RTC-timer wake-up**: minimal path — only I²C, flash/settings, RTC, button wake configuration; no USB, display or touch. If the time matches an enabled alarm — full path, `ALARM!` and vibration; otherwise the chip goes straight back to sleep until the next minute.
6. **Persistence**: watch face, brightness and alarm are stored in `selector` and survive sleep/reset.

> Development notes: while the board sleeps the USB port is absent — press BOOT/PWR to wake it before flashing. `esp_log::init_usb!` holds a WakeLock and prevents light sleep, but deep sleep still works.

---

## Dual-image: WATCH + original XiaoZhi AI

The project uses the stock ESP-IDF bootloader from the original XiaoZhi firmware and a custom 32 MB partition table:

| Partition | Offset | Size | Type | Purpose |
| --- | --- | --- | --- | --- |
| `nvs` | `0x009000` | 16 KB | data/nvs | XiaoZhi NVS |
| `otadata` | `0x00d000` | 8 KB | data/ota | boot slot selection (`seq=1` → `ota_0`, `seq=2` → `ota_1`) |
| `phy_init` | `0x00f000` | 4 KB | data/phy | PHY calibration |
| `ota_0` | `0x020000` | 3 MB | app/ota_0 | XiaoZhi slot 0 |
| `ota_1` | `0x320000` | 3 MB | app/ota_1 | XiaoZhi slot 1 (OTA) |
| `factory` | `0x620000` | 1 MB | app/factory | **WATCH** (no_std Rust) |
| `selector` | `0x720000` | 64 KB | data/0x82 | WATCH settings (`+0x000`) and XiaoZhi slot (`+0x1000`) |
| `assets` | `0x800000` | 8 MB | data/0x82 | XiaoZhi assets |

**Boot logic:**
- empty `otadata` (0xFF) → ESP-IDF bootloader starts `factory` → **WATCH**;
- valid `otadata` (`ota_seq`, `ota_state=2`, CRC32 over the 4 LE bytes of `ota_seq` only; for seq=1 CRC = `0x4743989A`) → **XiaoZhi** from `ota_0`/`ota_1`;
- launching XiaoZhi from the WATCH menu: `ota.rs` erases both `otadata` sectors and writes an entry for the slot stored at `selector+0x1000` (magic `"XZLT"`, 0 = `ota_0`, 1 = `ota_1`), then `software_reset()`;
- **exit from XiaoZhi to WATCH** (patch in the XiaoZhi v2.6.0 source for this board): holding BOOT for ~3 s saves the active OTA slot to `selector+0x1000`, erases `otadata` (`0xd000..0xf000`) and calls `esp_restart()` — the bootloader falls back to `factory` (WATCH). **Verified on hardware:** launching XiaoZhi from the menu and returning to WATCH by holding BOOT both work.

XiaoZhi source patch: `main/boards/waveshare/esp32-s3-touch-amoled-2.06/esp32-s3-touch-amoled-2.06.cc` (`boot_button_.OnLongPress` handler + `boot_button_(BOOT_BUTTON_GPIO, false, 3000)`). The patched image is built from XiaoZhi v2.6.0 source with ESP-IDF v6.1; only the app (`ota_0`) and assets are written, the stock bootloader and partition table remain untouched.

---

## Repository structure

```text
.
├── README.md                  — this file (English, primary)
├── README.ru.md               — full Russian version
├── PLAN.md                    — detailed plan, architecture, energy budget, phases (RU)
├── CHECKLIST.md               — checklist, phase statuses, measurement/decision/session logs (RU)
├── LICENSE                    — MIT
├── ESP32-S3-Touch-AMOLED-2.06/ — detailed board documentation (RU)
│   ├── README.md, QUICKSTART.md
│   ├── 01-hardware/           — pinout, power, peripherals, display/UI spec, drawings, STEP
│   ├── 02-software/           — ESP-IDF, Arduino, factory firmware, XiaoZhi, flashing
│   └── 03-reference/          — datasheets PDF, resources, FAQ, troubleshooting
└── watch/                     — WATCH firmware (Rust, no_std)
    ├── Cargo.toml, Cargo.lock, .cargo/config.toml
    ├── src/                   — sources (see “Firmware architecture”)
    └── tools/gen_fonts.py     — font generator
```

---

## Build and flash

### Requirements

- Rust with the Xtensa toolchain: `espup install` (Xtensa Rust 1.100.0.0 / `esp`), `espflash 4.7.0`, standalone `esptool 5.7.0` (for merged images / partition writes), `pyserial` (reset/log capture).
- Environment:
  ```bash
  export PATH="$HOME/.cargo/bin:$PATH"
  . "$HOME/export-esp.sh"
  ```

### Build

```bash
cd watch
cargo +esp build --release
```

### Option A — full flash (WATCH as the only image)

```bash
espflash flash --chip esp32s3 --port /dev/ttyACM1 target/xtensa-esp32s3-none-elf/release/watch
```

### Option B — write WATCH into `factory` of the dual-image layout (recommended)

```bash
espflash save-image --chip esp32s3 --flash-size 32mb --flash-mode qio --flash-freq 80mhz \
  target/xtensa-esp32s3-none-elf/release/watch /tmp/opencode/watch_app.bin

esptool --chip esp32s3 --port /dev/serial/by-id/usb-Espressif_USB_JTAG_serial_debug_unit_* \
  --baud 460800 write-flash --flash-size 32MB 0x620000 /tmp/opencode/watch_app.bin
```

> Do not use `espflash flash` for the dual-image layout: it overwrites the bootloader and partition table.  
> If the board is sleeping (USB port absent), press **BOOT** or **PWR** to wake it.  
> Reset without reflashing: an RTS/DTR pulse via pyserial (`USB_UART_CHIP_RESET`).

### Returning to WATCH after launching XiaoZhi

- In the patched XiaoZhi build: hold **BOOT** for ~3 s.
- Manually: enter download mode (BOOT + reset / replug USB) and erase `otadata`:
  ```bash
  esptool --chip esp32s3 --port <PORT> --baud 460800 write-flash --flash-size 32MB 0xd000 otadata_blank.bin
  ```
  where `otadata_blank.bin` is 8192 bytes of `0xFF`.

### Building the patched XiaoZhi (optional)

The exit patch lives in the XiaoZhi v2.6.0 source tree (`main/boards/waveshare/esp32-s3-touch-amoled-2.06/esp32-s3-touch-amoled-2.06.cc`). Build with ESP-IDF v6.1 (`python scripts/build.py waveshare/esp32-s3-touch-amoled-2.06`) and write `build/xiaozhi.bin` to `ota_0` (`0x20000`) and `build/generated_assets.bin` to `assets` (`0x800000`).

---

## Documentation

Detailed board documentation lives in [`ESP32-S3-Touch-AMOLED-2.06/`](ESP32-S3-Touch-AMOLED-2.06/) (Russian):

- [README.md](ESP32-S3-Touch-AMOLED-2.06/README.md) — board overview and documentation map;
- [QUICKSTART.md](ESP32-S3-Touch-AMOLED-2.06/QUICKSTART.md) — quick start;
- `01-hardware/` — pinout, power, peripherals, display & UI specification, mechanical drawing PDF/PNG, STEP model;
- `02-software/` — ESP-IDF, Arduino, factory firmware, XiaoZhi AI, flashing & recovery;
- `03-reference/datasheets/` — PDF datasheets (ESP32-S3, CO5300, FT3168, AXP2101, PCF85063, QMI8658, ES8311/ES7210, etc.), resources, FAQ, troubleshooting.

Project planning: [`PLAN.md`](PLAN.md) (architecture, energy budget, phases, Russian) and [`CHECKLIST.md`](CHECKLIST.md) (detailed checklist and session/measurement logs, Russian).

---

## Status and roadmap

| Area | Status |
| --- | --- |
| WATCH skeleton: toolchain, build, logging, I2C, buttons, RWDT | ✅ works |
| CO5300 driver + band renderer + fonts | ✅ visually verified |
| Three watch faces, menu, face picker, navigation | ✅ verified |
| FT3168 touch + gestures | ✅ verified |
| Apps: Stopwatch, Timer, Alarm, Settings, Battery | ✅ working |
| AXP2101: charge, %, voltage, VBUS | ✅ working |
| Settings in `selector` | ✅ working |
| Deep sleep (15 s), button & RTC-minute wake, alarm from sleep | ✅ verified |
| XiaoZhi: launch from menu (`otadata`) | ✅ working |
| XiaoZhi: exit patch (hold BOOT 3 s) | ✅ built with ESP-IDF v6.1 and verified on hardware |
| Steps: QMI8658C accelerometer + software pedometer (persistent, reset in app) | ✅ verified on hardware |
| Wrist raise / gyroscope features | 📋 planned |
| Current measurements (deep sleep ≤ 100 µA, ≥ 7 days autonomy) | 📋 needs a current meter |
| Optional NTP → PCF85063 patch in XiaoZhi | 📋 planned |

Known limitations of the current dev build: stopwatch/timer state does not survive deep sleep (sleep is disabled while those apps are active); steps are counted while the watch is awake (during deep sleep the accelerometer is not sampled; the on-chip QMI8658 pedometer engine did not produce events on this board, hence the software detector); wrist raise is not implemented; USB logging is enabled in active mode and holds a WakeLock (not initialized on the minimal timer-wake path).

---

## License

[MIT](LICENSE) © 2026 xISPx

Open-source components used: `esp-hal` / Embassy (MIT/Apache-2.0), original XiaoZhi ESP32 (MIT), Noto Sans fonts (SIL OFL 1.1), and Waveshare/Espressif documentation and datasheets under their respective licenses.
