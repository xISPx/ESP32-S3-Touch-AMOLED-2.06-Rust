# Заметки по схеме V1.0 и справочные данные

Источник: `hardware/schematic/ESP32-S3-Touch-AMOLED-2.06-Schematic-V1.0.pdf`
из репозитория Waveshare.

## Карта I2C-адресов (подтверждено кодом)

Общая шина: **GPIO14 (SCL) / GPIO15 (SDA)**.

| Устройство | 7-битный адрес | Где подтверждено |
| --- | --- | --- |
| AXP2101 | `0x34` | пример ESP-IDF `01_AXP2101` (`device_address = 0x34`) |
| FT3168 | `0x38` | `Arduino_FT3x68.h`: `FT3168_DEVICE_ADDRESS 0x38` |
| QMI8658C | `0x6B` | `SensorLib`: `QMI8658_L_SLAVE_ADDRESS (0x6B)`; ESP-IDF `04`: `QMI8658_ADDRESS_HIGH` |
| PCF85063ATL | `0x51` | `SensorLib`: `PCF85063_SLAVE_ADDRESS = 0x51` |
| ES8311 | `0x18` | `es8311.h`: `ES8311_ADDRRES_0 0x18` |
| ES7210 | `0x40` | `ES7210_CODEC_DEFAULT_ADDR` (стандартный адрес ES7210) |

## Что видно в схеме

- **GPIO18 → MOTOR**: управление вибромотором через транзисторный ключ (резисторы
  R12 4.7 кОм и др.). Заводская прошивка подтверждает: `MOTOR_GPIO = GPIO_NUM_18`.
- **GPIO10 → SYS_OUT**: схема чтения кнопки PWR (в работе высокий уровень = нажата);
  в схеме присутствует подтяжка 10 кОм.
- **AXP2101**: вход VBUS от Type‑C, цепь заряда/питания с индуктивностью 1 мкГн 2.5×2×1.2 (3.5 А),
  выходы ALDO1/ALDO2/ALDO3/BLDO1/BLDO2/CPUSLDO, вход `TS` с термистором 10 кОм,
  сигнал `CHGLED`, прерывание `AXP_IRQ` (EXIO5).
- **USB Type‑C**: VBUS, CC1, native USB D−/D+ (DN/DP) на ESP32-S3.
- **ES7210** (U8), **ES8311**, **NS4150B** (усилитель), **PCF85063ATL` (U6)**, **QMI8658C** (U5)
  — на общей I2C и I2S-шине (MCLK GPIO16, SCLK GPIO41, LRCK GPIO45).
- **TF-слот**: CLK = GPIO2, CMD = GPIO1, D0 = GPIO3, CS = GPIO17.
- **Камера/дисплей CO5300**: QSPI SIO0–3 = GPIO4–7, SCL = GPIO11, CS = GPIO12,
  RESET = GPIO8; в команде `0x2A` окно начинается с `0x16` (22) — это аппаратное
  объяснение смещения 22 пикселя.

## Возможности BSP ESP-IDF (из `esp32_s3_touch_amoled_2_06.h`)

| Capability | Значение |
| --- | --- |
| `BSP_CAPS_DISPLAY` | 1 |
| `BSP_CAPS_TOUCH` | 1 |
| `BSP_CAPS_BUTTONS` | 0 |
| `BSP_CAPS_AUDIO` / `SPEAKER` / `MIC` | 1 / 1 / 1 |
| `BSP_CAPS_SDCARD` | 1 |
| `BSP_CAPS_IMU` | **0** (IMU не входит в базовый BSP; QMI8658 подключается отдельным компонентом `waveshare/qmi8658`) |

Пины BSP:

- I2C: SCL = 14, SDA = 15.
- I2S: MCLK = 16, SCLK = 41, LCLK(WS) = 45, DOUT = 40, DIN = 42, PA = 46.
- LCD: CS = 12, PCLK = 11, DATA0–3 = 4–7, RST = 8, TOUCH_RST = 9, TOUCH_INT = 38.
- SD: D0 = 3, CMD = 1, CLK = 2.
- Размеры: `BSP_LCD_H_RES = 410`, `BSP_LCD_V_RES = 502`.
- Цвет: RGB565, big-endian, 16 бит/пиксель; `BSP_LCD_BIGENDIAN = 1`.

## Механика и прочее

| Вопрос | Ответ |
| --- | --- |
| Винты | **KM1.7×5** (указано в FAQ) |
| 3D-файлы корпуса | Не предоставляются |
| Водозащита | Нет; держать сухим |
| Аккумулятор | 4×27×28 мм, 400 мАч (рекомендация) |
| Разборка | Осторожно со шлейфом: не тянуть, не перекручивать, поддерживать плату/шлейф |
| Нагрузка на 3.3 В | ≤ ~50 мА внешним устройствам |
| Максимальная яркость | 600 нит (команда 0x51, 0x00…0xFF) |
