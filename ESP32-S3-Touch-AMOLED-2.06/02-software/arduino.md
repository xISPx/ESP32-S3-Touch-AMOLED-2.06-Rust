# Разработка в Arduino IDE

## Что понадобится

- Плата ESP32-S3-Touch-AMOLED-2.06, USB-кабель с передачей данных.
- Установленная Arduino IDE.
- Пакет плат **`esp32 by Espressif Systems`** версии **3.3.11** (для текущих примеров).
- Скачанный репозиторий примеров:
  <https://github.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06/tree/main/examples/arduino/examples>
- Библиотеки и конфиги из `examples/arduino/libraries`.

> Общие основы Arduino/ESP32: <https://docs.waveshare.com/ESP32-Arduino-Tutorials>
> (примеры в общем туториале используют ESP32-S3-Zero — пины сверяйте со своей платой).

## Настройки платы в Arduino IDE

| Параметр | Значение |
| --- | --- |
| Board | `ESP32S3 Dev Module` |
| Port | COM-порт платы (Linux: `/dev/ttyACM0`) |
| USB CDC On Boot | **Enabled** |
| Flash Size | соответствует встроенным **32 МБ** |
| PSRAM | **Enable OPI PSRAM** |
| Partition Scheme | для LVGL-примеров — схема с достаточным местом под приложение |
| Serial Monitor | **115200** |

**Важно про порт:** Type‑C на плате — native USB ESP32‑S3. Примеры 01–07 выводят отладку
через `HWCDC USBSerial`. В собственном коде с `Serial` включайте `USB CDC On Boot`.

## Установка библиотек

Содержимое `examples/arduino/libraries` (копировать в папку библиотек Arduino):

```
examples/arduino/libraries
├── Arduino_DriveBus        # драйвер I2C тач-контроллера FT3168
├── Arduino_GFX             # v1.6.0, драйвер CO5300 AMOLED + графика ("GFX Library for Arduino")
├── SensorLib               # v0.3.1, PCF85063 RTC, QMI8658 IMU
├── XPowersLib              # v0.2.6, AXP2101 PMU
├── lvgl                    # v9.3.0
├── board_config
│   └── pin_config.h        # пины и параметры платы 2.06
└── lv_conf.h               # конфигурация LVGL (шрифты, функции, демо)
```

| Библиотека | Назначение | Версия |
| --- | --- | --- |
| `Arduino_DriveBus` | I2C-драйвер FT3168 | из пакета примеров |
| `Arduino_GFX` | CO5300, графика | v1.6.0 |
| `lvgl` | LVGL | **v9.3.0** |
| `SensorLib` | PCF85063, QMI8658 | v0.3.1 |
| `XPowersLib` | AXP2101 | v0.2.6 |
| `board_config/pin_config.h` | Пины/параметры | из пакета |
| `lv_conf.h` | Конфиг LVGL | из пакета |

Рекомендуемые шаги:

1. Скачать/клонировать репозиторий.
2. Взять `examples/arduino/libraries`.
3. Скопировать папки библиотек и файлы конфигурации в каталог библиотек Arduino
   (Windows обычно `C:\Users\<имя>\Documents\Arduino\libraries`; точный путь —
   `File > Preferences > Sketchbook location` → подпапка `libraries`).
4. Перезапустить Arduino IDE, открыть и собрать пример.

### Совместимость LVGL

- Примеры используют **LVGL v9.3.0** и API v9: `lv_display_t`, `lv_display_create()`,
  `lv_display_set_buffers()`, `lv_indev_create()`, `lv_tick_set_cb()`.
- **Не используйте LVGL v8.4.0** из примеров 2.16 — API дисплея/ввода/буферов несовместимы.
- Для онлайн-установки LVGL нужно, чтобы подключался заголовок `#include <demos/lv_demos.h>`
  (демо-каталог должен быть доступен). Надёжнее брать `lvgl` и `lv_conf.h` из репозитория.

## Сборка и загрузка

1. Открыть `.ino` внутри папки примера (имя файла = имя папки).
2. Выбрать `ESP32S3 Dev Module` и правильный COM-порт.
3. Проверить USB CDC, Flash Size, OPI PSRAM, Partition Scheme.
4. **Verify/Compile** — убедиться в отсутствии конфликтов библиотек.
5. **Upload** — дождаться загрузки.
6. Открыть монитор на **115200**.

Если плата не входит в download mode автоматически: зажать **BOOT**, подключить USB, отпустить
BOOT и повторить загрузку.

## Примеры

Расположение: `examples/arduino/examples`.

| Пример | Что делает | Зависимости |
| --- | --- | --- |
| `01_HelloWorld` | Случайный текст через Arduino GFX | Arduino_GFX |
| `02_GFX_AsciiTable` | Таблица ASCII-символов на экране | Arduino_GFX |
| `03_LVGL_PCF85063_simpleTime` | RTC PCF85063 + LVGL: дата/время | LVGL, SensorLib, Arduino_DriveBus |
| `04_LVGL_QMI8658_ui` | Графики 3-осевого ускорения QMI8658 | LVGL, SensorLib, Arduino_DriveBus |
| `05_LVGL_AXP2101_ADC_Data` | Телеметрия AXP2101 на экран | LVGL, XPowersLib, Arduino_DriveBus |
| `06_LVGL_Arduino_v9` | LVGL v9 Widgets + проверка тача | LVGL, Arduino_DriveBus |
| `07_LVGL_SD_Test` | Монтирование TF и список файлов | LVGL, Arduino_DriveBus, SD_MMC |
| `08_ES8311` | Встроенное аудио + loopback mic→speaker | ESP_I2S, драйвер ES8311 в примере |

Рекомендуемый порядок первого запуска:

```
01_HelloWorld → 02_GFX_AsciiTable → 03_LVGL_PCF85063_simpleTime → 04_LVGL_QMI8658_ui
→ 05_LVGL_AXP2101_ADC_Data → 06_LVGL_Arduino_v9 → 07_LVGL_SD_Test → 08_ES8311
```

Дополнительные файлы `08_ES8311`: `canon.h` (встроенный PCM), `es8311.c`, `es8311.h`,
`es8311_reg.h`.

### 01_HelloWorld

- Создаёт QSPI-шину `Arduino_ESP32QSPI` и дисплей `Arduino_CO5300` (410×502, col_offset 22).
- Очищает экран, рисует красный `Hello World!`; через 2 с — случайные текст, цвет, размер.
- Ключевые вызовы: `gfx->begin()`, `fillScreen(WHITE)`, `setTextColor()`, `setTextSize()`,
  `println("Hello World!")`.

Если экран не загорается — проверить PSRAM, `pin_config.h`, версию Arduino_GFX; если изображение
смещено — потерян `22`-пиксельный офсет.

### 02_GFX_AsciiTable

- Рисует таблицу ASCII с номерами строк/столбцов: `gfx->width()/height()`, `setCursor()`,
  `print()`, `drawChar()`.
- Проверяет геометрию, ориентацию, отрисовку символов. При выходе за экран — проверить
  `LCD_WIDTH`/`LCD_HEIGHT` в `pin_config.h`.

### 03_LVGL_PCF85063_simpleTime

- Инициализирует CO5300, FT3168, RTC PCF85063 через `SensorLib`.
- LVGL v9: `lv_display_create()`, `lv_indev_create()`, полноэкранный буфер, обновление каждую секунду.
- На экране: `HH:MM:SS` и `DD-MM-YYYY`; в порт ежесекундно выводятся поля даты/времени.

```cpp
SensorPCF85063 rtc;
rtc.begin(Wire, IIC_SDA, IIC_SCL);  // адрес 0x51
rtc.setDateTime(...);
rtc.getDateTime();
```

> **Внимание:** пример вызывает `setDateTime()` на каждом старте с фиксированной датой —
> в проекте замените на NTP/пользовательскую установку/запись только при первом запуске.

Сообщение `Failed to find PCF8563` — текст из драйвера; чип на плате — PCF85063.
Если LVGL-API не найдены — установлена v8; нужна v9.3.0.

### 04_LVGL_QMI8658_ui

- `SensorLib` читает QMI8658 (адрес 0x6B); акселерометр ±4g, 1000 Гц.
- Три серии LVGL Chart (X/Y/Z) + вывод в порт `{ACCEL: x,y,z}` / `{GYRO: x,y,z}`.
- При движении/наклоне кривые меняются. «Failed to find QMI8658» — проблема I2C/адреса/SensorLib;
  нет обновления графика — проверьте `lv_task_handler()` и буферы LVGL.

### 05_LVGL_AXP2101_ADC_Data

- `XPowersLib`: `Wire.begin(IIC_SDA, IIC_SCL)`, `disableIRQ()/enableIRQ()`, `adcOn()/adcOff()`,
  `getBattVoltage()`, `getVbusVoltage()`, `getSystemVoltage()`, `getBatteryPercent()`.
- Показывает температуру PMU, состояние зарядки/разряда/ожидания, VBUS, напряжения и процент.
- «PMU offline» — проверить I2C/адрес 0x34/`pin_config.h`; нет процента — нет батареи
  (проверить подключение/полярность/защиту).

### 06_LVGL_Arduino_v9

- Проверка LVGL v9 + тач + `lv_demo_widgets()` (в коде также закомментированы
  `lv_demo_benchmark()`, `lv_demo_keypad_encoder()`, `lv_demo_music()`, `lv_demo_stress()`).
- `FT3168->begin()`, `lv_tick_set_cb(millis_cb)`, `lv_display_set_buffers(...)`, `lv_indev_create()`.
- При касании в порт идут координаты `Data x …` / `Data y …`.
- Использует полноэкранный буфер RGB565 410×502 — нужен **OPI PSRAM**; без него возможны
  чёрный экран/перезагрузки. Если не находится `lv_demo_widgets` — демо-каталог LVGL не подключён.
- Производительность Arduino GFX может быть ниже, чем у ESP-IDF с двойной буферизацией и анти-тирингом.

### 07_LVGL_SD_Test

- `SD_MMC.setPins(SDMMC_CLK, SDMMC_CMD, SDMMC_DATA)` и `SD_MMC.begin("/sdcard", true)` (1-bit).
- Показывает тип карты (MMC/SDSC/SDHC…), ёмкость и файлы **корневого** каталога (`listDir(..., 0)`
  не рекурсивный). Вывод в экран и порт.
- Рекомендуется FAT32; при `Card Mount Failed` — перевставить карту, проверить формат/pin_config;
  при `No SD_MMC card attached` — перезагрузить с вставленной картой.
- Пример не передаёт `SDMMC_CS` (GPIO17) в `setPins`, т.к. используется 1-битный SDMMC.

### 08_ES8311

- Не использует дисплей; работает со звуком и портом.
- I2S: 16 кГц, 16 бит, stereo; `i2s.setPins(41, 45, 40, 42, 16)`.
- `pinMode(46, OUTPUT); digitalWrite(46, HIGH);` — включает усилитель NS4150B.
- ES8311 по адресу 0x18, громкость 85 (0–100), усиление микрофона 3 (0–7).
- Сначала проигрывает PCM из `canon.h`, затем `[echo] Echo start` и loopback: голос в микрофон
  звучит в динамике. Сообщения `[echo] i2s read failed` / `i2s write failed` — сбой I2S.
- Нет звука — проверить GPIO46, цепь динамика, `EXAMPLE_VOICE_VOLUME`; тихий loopback —
  увеличить `EXAMPLE_MIC_GAIN`.
- Требуется Arduino‑ESP32 **v3.2.0+** (для `ESP_I2S.h`/API I2S).

## Частые проблемы Arduino

| Симптом | Причина / решение |
| --- | --- |
| Масса ошибок о типах/функциях LVGL | Используется LVGL v8 вместо **v9.3.0** |
| Компилятор ругается на дубли библиотек | Удалить/убрать лишние копии LVGL, Arduino_GFX, SensorLib, XPowersLib из libraries |
| LVGL-пример компилируется, но перезагружается | Включить **OPI PSRAM**, проверить сообщения о нехватке буфера |
| Нет вывода в мониторе | Неверный native USB порт / выключен USB CDC / использовать `HWCDC USBSerial` как в примерах |
| Upload fails или порт не найден | Кабель только с питанием, неверный COM, войти в download mode (BOOT) |
| Смещение изображения/тача/пинов | Используется `pin_config.h` от другой модели; взять файл от 2.06 |
| Первая компиляция очень долгая | Нормально: компилируются все зависимости; подождать |
