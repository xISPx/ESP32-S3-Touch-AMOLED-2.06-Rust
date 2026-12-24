# Разработка в ESP-IDF

## Требования

- Плата ESP32-S3-Touch-AMOLED-2.06, USB-кабель с данными.
- Установленный ESP-IDF **v5.5.5** или **v6.0.2** (текущие примеры; для `04_Immersive_block`
  требуется ESP-IDF ≥ 5.5.0).
- VS Code + расширение **ESP-IDF** (расширение ≥ 2.0 само находит установленный ESP-IDF)
  либо работа из командной строки через `idf.py`.
- Скачанные примеры: `examples/esp-idf` из
  <https://github.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06>.
- Доступ к **ESP Component Registry** (при первой сборке компонент-менеджер скачивает зависимости).
- В примерах используется **LVGL v9.5.0**, BSP и новые API драйверов ESP-IDF.

> При смене версии ESP-IDF, цели или проекта: `idf.py fullclean`, затем заново
> `idf.py set-target esp32s3` и сборка.

## Установка окружения (пример для Windows)

1. Скачать **ESP-IDF Installation Manager (EIM)**: <https://dl.espressif.com/dl/eim/>.
2. Вкладка **Offline Installer** → Windows → нужная версия ESP-IDF; скачаются
   `.zst`-архив и установщик `.exe`.
3. Запустить установщик: он найдёт офлайн-пакет, предложит **Install from archive**.
   Путь установки — без пробелов и китайских символов.
4. По завершении можно установить драйверы (USB-UART/native USB).
5. Установить **Visual Studio Code**: <https://code.visualstudio.com/>.
6. В VS Code → Extensions → найти **ESP-IDF** (`espressif.esp-idf-extension`) → Install.

Официальное руководство Espressif:
<https://docs.espressif.com/projects/esp-idf/en/latest/esp32/get-started/index.html>.
Общие туториалы Waveshare: <https://docs.waveshare.com/ESP32-ESP-IDF-Tutorials>.

## Настройка цели и сборка

### VS Code

| Параметр | Значение |
| --- | --- |
| Target | `esp32s3` |
| Flash method | `UART` |
| Port | COM-порт / `/dev/ttyACM0` платы |
| ESP-IDF | v5.5.5 или v6.0.2 |

Открыть папку конкретного примера (например `examples/esp-idf/02_lvgl_demo_v9`), выбрать
target/порт, затем **Build**, **Flash**, **Monitor** или **Build Flash Monitor**.

### Командная строка

```bash
cd examples/esp-idf/02_lvgl_demo_v9
idf.py set-target esp32s3
idf.py build
idf.py -p PORT flash monitor
```

Примеры портов: `COM8` (Windows), `/dev/ttyACM0` (Linux). Выход из монитора — `Ctrl + ]`.

После смены версии/цели/проекта:

```bash
idf.py fullclean
idf.py set-target esp32s3
idf.py build
idf.py -p PORT flash monitor
```

## Менеджер компонентов

Зависимости объявлены в `idf_component.yml`; при первой сборке Component Manager скачивает
компоненты и создаёт/обновляет `managed_components` и `dependencies.lock`.

| Компонент | Назначение |
| --- | --- |
| `waveshare/esp32_s3_touch_amoled_2_06` | BSP платы |
| `lvgl/lvgl` **9.5.0** | Графическая библиотека |
| `espressif/esp_codec_dev` (~1.5) | Аудиокодеки ES8311/ES7210 |
| `espressif/usb` (^1.4.1) | USB-компонент |
| `waveshare/qmi8658` | Драйвер IMU QMI8658 |
| `espressif/esp-dsp` | FFT и DSP |
| `espressif/avi_player` | Разбор и воспроизведение AVI |
| `espressif/esp_new_jpeg` | Декодирование MJPEG-кадров |

> Не удаляйте бездумно `idf_component.yml`, `dependencies.lock`, `sdkconfig.defaults` —
> в них зафиксированы рабочие версии и конфигурация платы. Если загрузка компонентов
> не идёт — проверьте сеть, прокси и доступ к registry.

## Структура проекта

```
Example Project
├── CMakeLists.txt
├── main
│   ├── CMakeLists.txt
│   ├── idf_component.yml
│   └── main.c / main.cpp
├── components/            # локальные компоненты (XPowersLib, Brookesia, bsp_extra…)
├── dependencies.lock
├── partitions.csv
└── sdkconfig.defaults
```

| Файл/папка | Роль |
| --- | --- |
| `main/main.c` / `main/main.cpp` | Точка входа приложения — читать в первую очередь |
| `components/` | Локальные компоненты (XPowersLib, ESP-Brookesia, аудио-расширения) |
| `idf_component.yml` | Зависимости Component Manager |
| `dependencies.lock` | Зафиксированные версии зависимостей |
| `sdkconfig.defaults` | Конфигурация по умолчанию: PSRAM, LVGL, Flash и т.д. |
| `partitions.csv` | Таблица разделов (графическим/видео примерам нужен большой app-раздел) |
| `CMakeLists.txt` | Сборка проекта/компонентов |

Если рядом лежат `sdkconfig`, `sdkconfig.defaults`, `sdkconfig.old` — для первого запуска
оставляйте конфигурацию из репозитория; при проблемах после смены IDF можно удалить
сгенерированный `sdkconfig` и дать `sdkconfig.defaults` пересоздать его.

## BSP `waveshare/esp32_s3_touch_amoled_2_06`

Возможности (см. `include/bsp/esp32_s3_touch_amoled_2_06.h`): дисплей, тач, аудио
(динамик + микрофон), SD-карта, SPIFFS. IMU в BSP не входит — QMI8658 подключается
компонентом `waveshare/qmi8658` (пример 04).

Ключевые функции:

| Функция | Назначение |
| --- | --- |
| `bsp_display_start()` | Запуск дисплея, тача, LVGL и ресурсов BSP |
| `bsp_display_start_with_config(...)` | Запуск с указанными параметрами LVGL-порта (буферы, double buffer, DMA) |
| `bsp_display_lock(timeout)` / `bsp_display_unlock()` | Вход/выход из критической секции LVGL |
| `bsp_display_backlight_on()` | Включить дисплей (яркость 100 %) после отрисовки первого кадра |
| `bsp_display_brightness_set(percent)` | Установить яркость 0–100 % (команда 0x51) |
| `bsp_display_brightness_get()` | Текущая яркость |
| `bsp_i2c_init()` / `bsp_i2c_get_handle()` | I2C master шина (GPIO14/15) |
| `bsp_audio_init()` | I2S стандартный TX/RX (по умолчанию mono, duplex, 16 бит, 22050 Гц) |
| `bsp_audio_init_tx_std_rx_tdm(...)` | TX — стандартный I2S, RX — TDM 4 слота (общие MCLK/BCLK/LRCK) |
| `bsp_audio_init_voice_24k()` | Голосовой профиль 24 кГц / 16 бит / stereo |
| `bsp_audio_codec_speaker_init()` | ES8311 (DAC, PA GPIO46) |
| `bsp_audio_codec_microphone_init()` | ES7210 (микрофоны) |
| `bsp_audio_deinit()` | Освободить аудиоресурсы |
| `bsp_sdcard_mount()` / `bsp_sdcard_unmount()` | Монтирование/размонтирование microSD (SDMMC) |
| `bsp_spiffs_mount()` / `bsp_spiffs_unmount()` | Монтирование SPIFFS |

Параметры LCD из BSP: 410×502, RGB565, big-endian, `esp_lcd_panel_set_gap(panel, 0x16, 0)`.
BSP собран с LVGL (есть вариант `noglib` при `BSP_CONFIG_NO_GRAPHIC_LIB`).

## Примеры ESP-IDF

Расположение: `examples/esp-idf`. Каждый подкаталог — независимый проект; собирать
`examples/esp-idf` целиком нельзя — заходите в конкретный пример.

| Пример | Описание |
| --- | --- |
| `01_AXP2101` | I2C + портированный XPowersLib, обработка статуса питания |
| `02_lvgl_demo_v9` | BSP-дисплей и тач, демо LVGL v9 Music |
| `03_esp-brookesia` | Телефонный UI на ESP‑Brookesia + SquareLine-приложения |
| `04_Immersive_block` | Цветные фигуры, движимые наклоном по данным QMI8658 |
| `05_Spec_Analyzer` | Захват звука, FFT (ESP‑DSP), спектр на AMOLED |
| `06_videoplayer` | AVI (MJPEG + PCM) с TF-карты в цикле |

Покрытие ресурсов: AMOLED — 02–06; тач — 02, 03; AXP2101 — 01; QMI8658 — 04;
ES8311 — 05, 06; TF — 06.

Рекомендуемый порядок первого запуска:

1. `01_AXP2101` — PMU и I2C.
2. `02_lvgl_demo_v9` — экран, тач, базовый LVGL.
3. `04_Immersive_block` — QMI8658 и динамическая отрисовка.
4. `05_Spec_Analyzer` — захват аудио, ESP‑DSP, спектр.
5. `06_videoplayer` — TF, JPEG-декодер, видео и звук.
6. `03_esp-brookesia` — полный UI-фреймворк.

### 01_AXP2101

- Инициализация I2C новым API `i2c_master`; устройство AXP2101 по адресу **0x34**.
- `i2c_init()`, `pmu_register_read()` (через `i2c_master_transmit_receive()`),
  `pmu_register_write_byte()` (`i2c_master_transmit()`), `pmu_init()`, задача
  `pmu_hander_task()` вызывает `pmu_isr_handler()` раз в секунду.
- Локальный компонент `components/XPowersLib`.
- Ожидаемый лог: `I2C initialized successfully`, затем инициализация/статус AXP2101.
  При сбое: `PMU READ FAILED!` / `PMU WRITE FAILED!`.
- Проверить `CONFIG_PMU_I2C_SDA` / `CONFIG_PMU_I2C_SCL` (из Kconfig проекта), адрес 0x34,
  целостность `components/XPowersLib`; нет логов — порт/монитор.

### 02_lvgl_demo_v9

```c
#include "bsp/esp-bsp.h"
#include "lvgl.h"
#include "lv_demos.h"

void app_main(void) {
    bsp_display_start();
    bsp_display_lock(0);
    lv_demo_music();
    // lv_demo_benchmark();
    // lv_demo_widgets();
    bsp_display_unlock();
}
```

- Зависимости (`idf_component.yml`): `waveshare/esp32_s3_touch_amoled_2_06 ^2.0.0`,
  `lvgl/lvgl 9.5.0`, `espressif/esp_codec_dev ~1.5`, `espressif/usb ^1.4.1`.
- На экране LVGL Music; тач работает. Переключение демо — раскомментировать нужную строку,
  пересобрать и прошить.
- Если экран не загорается — сначала запустить `01_AXP2101`; цвет/смещение — проверьте, что
  зависимость именно `esp32_s3_touch_amoled_2_06`, и выполните `idf.py fullclean`.
- API не совпадают — используется другая версия LVGL (нужна 9.5.0).

### 03_esp-brookesia

- Телефонный UI: тёмный стиль, статус-бар, навигация, недавние задачи, лаунчер,
  SquareLine-приложение (часы, погода, музыка, звонок, чат, будильник).
- Локальные компоненты: `components/brookesia_core`, `components/brookesia_app_squareline_demo`.
- Ключевые вызовы: `bsp_display_start_with_config()`, `bsp_display_backlight_on()`,
  `LvLock::registerCallbacks()`, `Phone`, `phone->begin()`, `phone->initAppFromRegistry()`,
  `phone->installAppFromRegistry()`, `lv_timer_create()` (обновление часов раз в секунду).
- Статус-бар использует `time()`/`localtime_r()`: без установленного времени/NTP часы могут
  показывать не реальное время.
- Первая сборка долгая (много C++/ресурсов) — это нормально. Ошибки «app too large» —
  использовать `partitions.csv` и `sdkconfig.defaults` примера. `Start display failed` —
  сначала проверить `02_lvgl_demo_v9`.

### 04_Immersive_block

- BSP-дисплей + AMOLED, QMI8658 (адрес `QMI8658_ADDRESS_HIGH` — 0x6B), акселерометр
  **±8g, 500 Гц**. `qmi8658_write_register(dev, QMI8658_CTRL5, 0x03)` включает вывод данных.
- 200 сэмплов калибровки уровня, bias + deadzone, 15 случайных фигур (круги, квадраты,
  треугольники, шестиугольники), физика движения по наклону, ограничение скруглённым экраном,
  обработка столкновений. Кнопка **BOOT** (GPIO0, прерывание) — перекалибровка.
- На экране подсказка `Press BOOT to recalibrate`; в порту:
  `Starting level calibration...`, `Calibration complete...`,
  `Device is now level. Shapes should be stationary.`
- Зависимости: `idf >= 5.5.0`, `waveshare/qmi8658`, `waveshare/esp32_s3_touch_amoled_2_06`,
  `lvgl/lvgl 9.5.0`.
- Калибровать на неподвижной ровной поверхности; если фигуры дрейфуют — нажать BOOT ещё раз;
  если калибровка повторяется — убрать вибрации/проверить I2C QMI8658.

### 05_Spec_Analyzer

- Захват стерео 16-бит 16 кГц через ES8311/ES7210, микширование в mono float, окно Ханна,
  1024-точечное FFT (ESP‑DSP), 64 цветных полосы на LVGL Canvas 410×200.
- Параметры: `N_SAMPLES=1024`, `SAMPLE_RATE=16000`, `CHANNELS=2`, `STRIPE_COUNT=64`,
  `CANVAS_WIDTH=410`, `CANVAS_HEIGHT=200`, `DISPLAY_REFRESH_MS=200`.
- Функции: `app_main()`, `audio_fft_task()` (кодек/захват/FFT), `lv_example_canvas_10()`,
  `timer_cb()` (отрисовка), `bsp_extra_i2s_read()`. Локальное расширение: `components/bsp_extra`.
- В порту: `Starting Audio Spectrum Analyzer`, `FFT and window initialized`.
- Спектр в центре экрана; меняется от звука/голоса рядом с микрофоном.
- Нет изменений — проверить `Audio codec init failed`; полосы внизу — слишком тихо/проблема
  микрофонного тракта; ошибки I2S — `components/bsp_extra`; не найден ESP‑DSP — проверить сеть
  и пересобрать; перезагрузка/ошибка Canvas — проверьте PSRAM/`sdkconfig.defaults`.

### 06_videoplayer

- Инициализирует ES8311 (громкость **80**), BSP-дисплей и LVGL, монтирует TF (с повторами),
  ищет `.avi` в `/sdcard/avi`, играет по кругу.
- Два Canvas-буфера **320×200 RGB565**, декодирование MJPEG через `esp_new_jpeg`,
  динамическая настройка частоты I2S по параметрам AVI, вывод звука `bsp_extra_i2s_write()`.
- Компоненты: `lvgl/lvgl 9.5.0`, `espressif/avi_player`, `espressif/esp_new_jpeg`,
  `waveshare/esp32_s3_touch_amoled_2_06`; локальный `components/bsp_extra`.
- Ключевые функции: `app_main()`, `get_avi_file_list()`, `init_canvas()`,
  `init_jpeg_decoder()`, `video_cb()`, `audio_cb()`, `audio_set_clock_callback()`,
  `avi_play_task()`.

**Подготовка TF-карты:**

1. FAT32.
2. В корне — папка `avi`.
3. Скопировать туда файлы из `examples/esp-idf/06_videoplayer/sdcard/avi` или свои
   совместимые AVI (`/avi/video1.avi`, `video2.avi`).
4. Выключить плату, вставить карту, запустить пример.

Конвертация своего видео (MJPEG + PCM):

```bash
ffmpeg -i input.mp4 -vf scale=320:200 -c:v mjpeg -r 30 -q:v 2 -c:a pcm_s16le -ar 44100 -ac 2 output.avi
```

Ожидаемое поведение: сначала `Mounting SD card...` / `Attempt: N`, после монтирования —
видео 320×200 по центру + звук, файлы по очереди, затем цикл. Логи вида
`Found 2 AVI files in directory /sdcard/avi`, `Playing: /sdcard/avi/video1.avi (1/2)`,
`AVI playback finished`.

Ограничения и диагностика:

- Сканируется только `/avi` (не корень и не подпапки); расширение `.avi` без учёта регистра.
- Кадр не должен превышать 320×200 (иначе `Output buffer too small`); только MJPEG.
- Звук: PCM S16LE; иначе видео без звука.
- `No AVI files found in /sdcard/avi` — проверить путь/формат; `Mounting SD card` бесконечно —
  карта не вставлена/не FAT32/неисправна.
- Рывки — снизить частоту кадров/битрейт/размер, проверить скорость карты.
- Ошибка выделения памяти — использовать `sdkconfig.defaults` примера (PSRAM).

## Частые проблемы ESP-IDF

| Симптом | Решение |
| --- | --- |
| Сборка требует более новый ESP-IDF | Использовать v5.5.5 / v6.0.2 (ветка 5.5+ для всех примеров) |
| Не находятся API LVGL v9.5.0 | Убрать локальные подмены LVGL, дать компонент-менеджеру скачать по манифесту |
| Не скачиваются компоненты при первой сборке | Проверить сеть/прокси/ESP Component Registry |
| Используются старые конфигурации | `idf.py fullclean`, пересобрать |
| Графические примеры перезагружаются | Оставить `sdkconfig.defaults`, `partitions.csv`, PSRAM |
| Смещение/тач/периферия | Убедиться, что BSP — `waveshare/esp32_s3_touch_amoled_2_06`; не смешивать с 2.16 |
| Устройство не найдено при прошивке | Другой USB-кабель, проверить порт, при необходимости BOOT перед подключением |
| В мониторе нет логов | Проверить порт и `idf.py -p PORT monitor` |
