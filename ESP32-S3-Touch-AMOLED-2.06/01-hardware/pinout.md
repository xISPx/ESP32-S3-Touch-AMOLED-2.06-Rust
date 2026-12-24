# Распиновка и распределение GPIO

## Сводная таблица Peripheral Quick Reference

| Блок | Микросхема | Интерфейс | GPIO | Комментарий |
| --- | --- | --- | --- | --- |
| MCU | ESP32-S3R8 | — | — | 8 МБ PSRAM, 32 МБ Flash; Wi‑Fi + BLE |
| AMOLED | CO5300, 2.06″ 410×502 | QSPI | GPIO4/5/6/7 (SIO0–3), GPIO11 (SCL), GPIO12 (CS), GPIO8 (RESET), GPIO13 (TE) | Выделенная QSPI-шина |
| Тач | FT3168 | I2C + INT + RESET | GPIO14 (SCL), GPIO15 (SDA), GPIO38 (TP_INT), GPIO9 (TP_RESET) | I2C общая с другими устройствами |
| Питание | AXP2101 | I2C | GPIO14 (ESP32_SCL), GPIO15 (ESP32_SDA) | Питание, зарядка, АКБ; кнопка PWR |
| IMU | QMI8658C (6 осей) | I2C + INT | GPIO14/15, GPIO21 (QMI_INT1) | Ориентация, жесты, шагомер |
| RTC | PCF85063ATL | I2C + INT | GPIO14 (RTC_SCL), GPIO15 (RTC_SDA), GPIO39 (RTC_INT) | Прерывание RTC → GPIO39 |
| TF-карта | Слот TF | TF SPI / SDMMC 1-bit | GPIO1 (MOSI/CMD), GPIO2 (SCK/CLK), GPIO3 (MISO/D0), GPIO17 (SDCS) | Логи, медиа, файлы |
| Аудиокодек | ES8311 | I2C + I2S | GPIO14/15, GPIO16 (MCLK), GPIO40 (I2S_DSDIN), GPIO41 (I2S_SCLK), GPIO45 (I2S_LRCK) | Воспроизведение; GPIO46 — усилитель |
| АЦП микрофонов | ES7210 | I2C + I2S | GPIO14/15, GPIO16 (MCLK), GPIO41 (I2S_SCLK), GPIO42 (I2S_ASDOUT), GPIO45 (I2S_LRCK) | Два микрофона |
| Усилитель + динамик | NS4150B | GPIO | GPIO46 (PA_CTRL) | Включение усилителя |
| Вибромотор | — | GPIO | GPIO18 (MOTOR, по схеме V1.0) | В вики-таблице не указан; см. примечание ниже |
| Native USB | USB D-/D+ | USB | GPIO19 (USB_N), GPIO20 (USB_P) | Type‑C: прошивка, связь, отладка |
| Debug UART | UART0 | UART | GPIO43 (U0TXD), GPIO44 (U0RXD) | Выведены на площадки |
| System & Buttons | BOOT, PWR, SYS_OUT | GPIO / PMU | GPIO0 (BOOT), GPIO10 (SYS_OUT / PWR) | GPIO0 — загрузочный; GPIO10 — состояние PWR |

## Подробное назначение GPIO

| GPIO | Метка | Назначение |
| --- | --- | --- |
| `GPIO0` | BOOT | Режим загрузки и чтение кнопки BOOT: **низкий уровень = нажата**. Загрузочный пин, не занимать периферией |
| `GPIO1` | SD_MOSI | TF: данные наружу / CMD (в SDMMC — CMD) |
| `GPIO2` | SD_SCK | TF: тактирование / CLK |
| `GPIO3` | SD_MISO | TF: данные внутрь / D0 |
| `GPIO4` | QSPI_SIO0 | CO5300: линия данных 0 |
| `GPIO5` | QSPI_SIO1 | CO5300: линия данных 1 |
| `GPIO6` | QSPI_SIO2 | CO5300: линия данных 2 |
| `GPIO7` | QSPI_SIO3 | CO5300: линия данных 3 |
| `GPIO8` | LCD_RESET | Сброс AMOLED |
| `GPIO9` | TP_RESET | Сброс FT3168 |
| `GPIO10` | SYS_OUT | Схема кнопки PWR: **высокий уровень = нажата** во время работы |
| `GPIO11` | QSPI_SCL | CO5300: тактирование QSPI |
| `GPIO12` | LCD_CS | CO5300: выбор чипа |
| `GPIO13` | LCD_TE | Tearing Effect — синхронизация кадров |
| `GPIO14` | ESP32_SCL / TP_SCL / RTC_SCL | Общая I2C SCL: тач, AXP2101, QMI8658C, PCF85063ATL, ES8311, ES7210 |
| `GPIO15` | ESP32_SDA / TP_SDA / RTC_SDA | Общая I2C SDA |
| `GPIO16` | I2S_MCLK | Общий MCLK для ES8311 и ES7210 |
| `GPIO17` | SDCS | TF: выбор чипа (CS) |
| `GPIO18` | MOTOR | **Вибромотор** (управление через транзистор; присутствует в схеме V1.0) |
| `GPIO19` | USB_N | Native USB D− |
| `GPIO20` | USB_P | Native USB D+ |
| `GPIO21` | QMI_INT1 | Прерывание QMI8658C |
| `GPIO38` | TP_INT | Прерывание FT3168 |
| `GPIO39` | RTC_INT | Прерывание PCF85063ATL |
| `GPIO40` | I2S_DSDIN | I2S данные воспроизведения: ESP32-S3 → ES8311 |
| `GPIO41` | I2S_SCLK | Общий битовый клок I2S (ES8311 + ES7210) |
| `GPIO42` | I2S_ASDOUT | I2S данные захвата: ES7210 → ESP32-S3 |
| `GPIO43` | U0TXD | UART0 TX (отладочная площадка) |
| `GPIO44` | U0RXD | UART0 RX (отладочная площадка) |
| `GPIO45` | I2S_LRCK | Общий LRCLK (ES8311 + ES7210) |
| `GPIO46` | PA_CTRL | Управление усилителем NS4150B |

> **Про GPIO18.** В официальной таблице GPIO на вики Waveshare пин `GPIO18` не описан,
> но в принципиальной схеме V1.0 он подключён к цепи `MOTOR` (через резисторы/транзистор)
> и используется заводским приложением Vibration. В Arduino `pin_config.h` его тоже нет —
> при работе с вибромотором задайте пин вручную и сверьтесь со схемой.
> В некоторых редакциях документации GPIO17 может фигурировать как `SDCS` — не путать.

## Зарезервированные отладочные площадки

| Площадка | GPIO | Назначение |
| --- | --- | --- |
| `U0TXD` | GPIO43 | UART0 TX (отладка) |
| `U0RXD` | GPIO44 | UART0 RX (отладка) |
| `ESP32_SCL` | GPIO14 | Общая I2C SCL |
| `ESP32_SDA` | GPIO15 | Общая I2C SDA |
| `USB'_N` | GPIO19 | Native USB D− |
| `USB'_P` | GPIO20 | Native USB D+ |
| `VBUS`, `VCC3V3`, `GND` | Питание | Внешнее питание / опорный вывод |

## Ограничения и мультиплексирование

- **GPIO14/15** — общая I2C-шина. Внешние устройства: без конфликтов адресов, с совместимыми уровнями.
- **GPIO19/20** — native USB; их занятие нарушит прошивку/связь/отладку по USB.
- **GPIO43/44** — UART0, обычно лог/отладка; подумайте прежде чем занимать.
- **GPIO0** — загрузочный и кнопка BOOT; не назначать на постоянную периферию.
- Дисплей, тач, аудио, TF, IMU, RTC занимают перечисленные выше GPIO — при вторичной
  разработке учитывайте, нужно ли отключать/совмещать существующие драйверы.
- Все периферийные линии дисплея (QSPI + RESET + TE) и тача (INT + RESET) заняты —
  для внешних устройств остаются фактически только I2C, UART0 и USB (плюс площадки питания
  и свободные пины, если не используются штатные функции).

## Значения из `examples/arduino/libraries/board_config/pin_config.h`

```c
#define XPOWERS_CHIP_AXP2101

#define LCD_SDIO0 4
#define LCD_SDIO1 5
#define LCD_SDIO2 6
#define LCD_SDIO3 7
#define LCD_SCLK 11
#define LCD_CS 12
#define LCD_RESET 8
#define LCD_WIDTH 410
#define LCD_HEIGHT 502

// TOUCH
#define IIC_SDA 15
#define IIC_SCL 14
#define TP_INT 38
#define TP_RESET 9

// SD
const int SDMMC_CLK = 2;
const int SDMMC_CMD = 1;
const int SDMMC_DATA = 3;
const int SDMMC_CS = 17;
```

Именно этот `pin_config.h` обязателен для примеров 2.06 — не подменяйте его файлами от
2.16 или других размеров (иначе сместятся изображение, координаты тача и пины периферии).

## Кнопки

| Кнопка | GPIO / линия | Логика и функции |
| --- | --- | --- |
| **BOOT** | GPIO0, активный низкий уровень | Удержать при включении → download mode (восстановление при сбое прошивки или занятом USB). В работе читать GPIO0: **0 = нажата**. Программируется: клик, двойной, мультиклик, долгое нажатие |
| **PWR** | GPIO10 (SYS_OUT), активный высокий уровень | В работе: **1 = нажата**; долгое удержание **~6 с** → выключение. В выключенном состоянии (зарядка возможна) короткое нажатие → включение. Поддерживает клики/мультиклики/долгое (не более 6 с, иначе выключение) |

## Адреса I2C (для справки)

Общая шина I2C (GPIO14 SCL / GPIO15 SDA) объединяет:

| Устройство | 7-битный адрес (типичный) | Примечание |
| --- | --- | --- |
| AXP2101 | `0x34` | Указан в официальном примере `01_AXP2101` |
| FT3168 | `0x38` | Тач-контроллер |
| QMI8658C | `0x6B` / `0x6A` (SA0) | Зависит от исполнения; см. `SensorLib` / BSP |
| PCF85063A | `0x51` | RTC |
| ES8311 | `0x18` | Аудиокодек |
| ES7210 | `0x40` | Аудио-АЦП |

> Точные адреса QMI8658/FT3168/ES8311/ES7210 сверяйте с драйверами из репозитория
> (`SensorLib`, `Arduino_DriveBus`, BSP) — они могут быть переопределены в коде драйвера.
