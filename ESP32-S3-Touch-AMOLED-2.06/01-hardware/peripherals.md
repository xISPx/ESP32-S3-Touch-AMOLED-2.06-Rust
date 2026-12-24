# Периферия платы

## 1. Дисплей AMOLED CO5300

| Параметр | Значение |
| --- | --- |
| Диагональ | 2.06″ |
| Разрешение | 410 × 502 |
| Цвета | 16.7 млн (панель); в BSP/Arduino используется RGB565 |
| Драйвер | CO5300 |
| Интерфейс | QSPI |
| Пины | SIO0–3 = GPIO4–7, SCL = GPIO11, CS = GPIO12, RESET = GPIO8, TE = GPIO13 |
| Яркость | до 600 нит |
| Смещение колонок | **22 пикселя** (`col_offset1 = 22`, в BSP `esp_lcd_panel_set_gap(panel, 0x16, 0)`) |

### Инициализация (BSP, ESP-IDF)

BSP инициализирует панель командами (таблица `lcd_init_cmds`):

| Команда | Параметры | Задержка |
| --- | --- | --- |
| `0x11` (Sleep Out) | — | 120 мс |
| `0xC4` | `0x80` | — |
| `0x44` | `0x01 0xD1` | — |
| `0x35` (TE On) | `0x00` | — |
| `0x53` | `0x20` | 10 мс |
| `0x63` | `0xFF` | 10 мс |
| `0x51` (Brightness) | `0x00` (старт — выключено) | 10 мс |
| `0x2A` (Column Address) | `0x00 0x16 0x01 0xAF` → колонки 22…431 (410 шт.) | — |
| `0x2B` (Row Address) | `0x00 0x00 0x01 0xF5` → строки 0…501 (502 шт.) | — |
| `0x29` (Display On) | — | 10 мс |

> BSP держит эмиссию AMOLED выключенной до отрисовки первого кадра; включать яркость
> (`bsp_display_backlight_on()` / `bsp_display_brightness_set(n)`) нужно **после** отрисовки.

### Яркость

- Управление — запись байта в команду/адрес **`0x51`** по QSPI:
  `0x00` — темнее всего (подсветка/эмиссия выключена), `0xFF` — максимальная яркость.
- BSP: `param = brightness_percent * 255 / 100` (0…100 %).
- В заводской прошивке настройка Display: **20–100 %**.
- Панель: 600 нит максимум.

### Arduino-драйвер Arduino_GFX

```cpp
Arduino_DataBus *bus = new Arduino_ESP32QSPI(
  LCD_CS, LCD_SCLK, LCD_SDIO0, LCD_SDIO1, LCD_SDIO2, LCD_SDIO3);

Arduino_GFX *gfx = new Arduino_CO5300(bus, LCD_RESET,
  0 /* rotation */, LCD_WIDTH, LCD_HEIGHT,
  22 /* col_offset1 */, 0 /* row_offset1 */, 0 /* col_offset2 */, 0 /* row_offset2 */);
```

Без `22` изображение будет смещено. `TE` (GPIO13) в Arduino-примерах напрямую не
используется, но доступен для синхронизации кадров (анти-тиринг).

---

## 2. Тач FT3168

| Параметр | Значение |
| --- | --- |
| Контроллер | FT3168 |
| Интерфейс | I2C (0x38), INT (GPIO38), RESET (GPIO9) |
| Драйвер Arduino | `Arduino_DriveBus` (`Arduino_FT3x68`, адрес `0x38`) |
| Драйвер ESP-IDF | BSP + esp_lcd_touch / esp_lvgl_port |

Работает по общей I2C (GPIO14/15). Прерывание `TP_INT` (GPIO38) в Arduino-примерах
поднимает флаг `IIC_Interrupt_Flag`; координаты читаются как `TOUCH_COORDINATE_X/Y`.

> При несоответствии поворота дисплея и тача правьте отображение координат в своём коде
> (в примерах используется rotation = 0).

---

## 3. IMU QMI8658C (6 осей)

| Параметр | Значение |
| --- | --- |
| Чип | QMI8658C: акселерометр + гироскоп |
| Интерфейс | I2C (типичный адрес **0x6B**, `QMI8658_L_SLAVE_ADDRESS`), INT1 = GPIO21 |
| Драйвер Arduino | `SensorLib` |
| Драйвер ESP-IDF | `waveshare/qmi8658` |

Примеры и типовые настройки:

- Arduino `04_LVGL_QMI8658_ui`: акселерометр ±4g, ODR 1000 Гц, график X/Y/Z (LVGL Chart),
  вывод `{ACCEL: x,y,z}` / `{GYRO: x,y,z}`.
- ESP-IDF `04_Immersive_block`: ±8g, 500 Гц, 200 сэмплов калибровки уровня, bias + deadzone,
  15 фигур, реакция на наклон, перекалибровка кнопкой **BOOT**.
- Заводская прошивка Gravitysphere: положить плашмя, дождаться калибровки, наклонять;
  перекалибровка — тап по экрану или **BOOT**.

---

## 4. RTC PCF85063ATL

| Параметр | Значение |
| --- | --- |
| Чип | PCF85063ATL (семейство PCF85063A) |
| Интерфейс | I2C (адрес **0x51**), INT = GPIO39 |
| Резервное питание | от AXP2101 (батарейная цепь) |
| Драйвер Arduino | `SensorLib` (`SensorPCF85063`) |

```cpp
SensorPCF85063 rtc;
rtc.begin(Wire, IIC_SDA, IIC_SCL);
rtc.setDateTime(...);
rtc.getDateTime();
```

Особенности:

- Официальный пример `03_LVGL_PCF85063_simpleTime` **записывает фиксированную дату при каждом
  старте** — в реальном проекте меняйте на пользовательскую настройку/NTP/запись при первом запуске.
- Сообщение об ошибке `Failed to find PCF8563` — устаревший текст, чип на плате PCF85063.
- Заводское приложение RTC: «Refresh RTC» (перечитать) и «Set from system time» (записать
  системное время; требует корректного времени/синхронизации по сети).

---

## 5. Аудиотракт

### Состав

| Компонент | Роль | Интерфейс | Адрес / пины |
| --- | --- | --- | --- |
| ES8311 | Аудиокодек (ЦАП/АЦП) | I2C + I2S | I2C 0x18; MCLK=16, DSDIN=40, SCLK=41, LRCK=45 |
| ES7210 | АЦП микрофонов | I2C + I2S | I2C 0x40 (ES7210_CODEC_DEFAULT_ADDR); ASDOUT=42, MCLK=16, SCLK=41, LRCK=45 |
| NS4150B | Усилитель динамика | GPIO | PA_CTRL = GPIO46 (высокий уровень — включён) |

### BSP (ESP-IDF)

- `bsp_audio_init()` — стандартный I2S TX/RX (по умолчанию mono, duplex, 16 бит, 22050 Гц).
- `bsp_audio_init_tx_std_rx_tdm(...)` — TX стандартный I2S + RX в TDM (4 слота); TX и RX
  делят MCLK/BCLK/LRCK, частота должна совпадать.
- `bsp_audio_init_voice_24k()` — голосовой профиль **24 кГц, 16 бит, stereo** (TDM RX, 4 слота;
  маски подключённых микрофонов `MIC1_FL | MIC2_FR | MIC3_RE`, `MIC4_NA` не подключён).
- `bsp_audio_codec_speaker_init()` / `bsp_audio_codec_microphone_init()` — устройства
  `esp_codec_dev` для ES8311 (DAC, PA pin GPIO46, master_mode=false, use_mclk=true) и ES7210.
- ES8311: I2C-адрес `ES8311_CODEC_DEFAULT_ADDR` (0x18), `pa_pin = GPIO46`.

### Arduino (пример 08_ES8311)

- I2S: 16 кГц, 16 бит, stereo; `i2s.setPins(41, 45, 40, 42, 16)` (BCLK, WS, DOUT, DIN, MCLK).
- ES8311 создаётся по адресу `ES8311_ADDRRES_0` (0x18), MCLK = 16 кГц × 256.
- Громкость `EXAMPLE_VOICE_VOLUME = 85` (0–100), усиление микрофона `EXAMPLE_MIC_GAIN = 3` (0–7).
- `pinMode(46, OUTPUT); digitalWrite(46, HIGH);` — включает усилитель.
- Сначала проигрывает встроенный PCM (canon.h), затем loopback: mic → speaker.

---

## 6. TF-карта

| Параметр | Значение |
| --- | --- |
| Пины | CLK = GPIO2, CMD/MOSI = GPIO1, D0/MISO = GPIO3, CS = GPIO17 |
| Режим в примерах | SDMMC **1-bit** (`SD_MMC.setPins(CLK, CMD, DATA)`, `SD_MMC.begin("/sdcard", true)`) |
| ФС | рекомендуется FAT32 |
| Ардуино | `SD_MMC` (встроен в ESP32 Arduino Core) |
| ESP-IDF (BSP) | `bsp_sdcard_mount()` через SDMMC (D0/CMD/CLK) |

Примечание: в таблице wiki интерфейс назван «TF SPI», но примеры Arduino/ESP-IDF
монтируют карту в 1-битном SDMMC-режиме (используются CLK/CMD/D0). CS (GPIO17) при этом
присутствует в `pin_config.h` как `SDMMC_CS`.

Карта нужна для: Gallery (`photos/`), MusicPlayer (`music/`), Recorder (`Waveshare/Recordings/`),
VideoPlayer (`video/` и др.), AIChats-истории (`Waveshare/AIChats/`), диагностики
(`Waveshare/Diagnostics/device-diagnostics.txt`).

---

## 7. Вибромотор

| Параметр | Значение |
| --- | --- |
| Управление | **GPIO18** (сеть `MOTOR` в схеме V1.0) |
| Логика | высокий уровень включает мотор (через транзисторный ключ) |
| Ограничение заводского теста | максимум **250 мс** за одно удержание |

В заводской прошивке (`VibrationTest.hpp`) задано:
`MOTOR_GPIO = GPIO_NUM_18`, `MOTOR_MAX_ON_MS = 250`; удержание кнопки HOLD включает
вибрацию, отпускание — останавливает. В официальной таблице GPIO вики пин не указан,
в `pin_config.h` Arduino его тоже нет — задавайте `18` вручную.

---

## 8. USB и UART

- **Native USB**: GPIO19 (D−), GPIO20 (D+), Type‑C. Прошивка, USB CDC, отладка.
- **UART0**: GPIO43 (U0TXD), GPIO44 (U0RXD) — отладочные площадки.
- В Arduino-примерах 01–07 отладочный вывод идёт через `HWCDC USBSerial` — поэтому в
  Arduino IDE нужно включить **USB CDC On Boot = Enabled**; скорость монитора **115200**.
