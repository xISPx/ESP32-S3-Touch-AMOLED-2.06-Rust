# Ресурсы и ссылки

## Официальная документация и продукт

- Wiki (EN): <https://docs.waveshare.com/ESP32-S3-Touch-AMOLED-2.06>
- Wiki (CN): <https://docs.waveshare.net/ESP32-S3-Touch-AMOLED-2.06>
- Страница продукта: <https://www.waveshare.com/esp32-s3-touch-amoled-2.06.htm>
- WaveHub (онлайн-прошивка): <https://hub.waveshare.com/devices/ESP32-S3-Touch-AMOLED-2.06>
- Техподдержка (тикеты): <https://service.waveshare.com/>
- Форма обратной связи по документации:
  <https://docs.google.com/forms/d/e/1FAIpQLSfayJEZ5J-dp-3Wq_dkWsVRhNuQ6C79_GNV62mYuFW8Mj6U8Q/viewform>
- Общие туториалы Arduino: <https://docs.waveshare.com/ESP32-Arduino-Tutorials>
- Общие туториалы ESP-IDF: <https://docs.waveshare.com/ESP32-ESP-IDF-Tutorials>

## 1. Примеры и прошивки

- Репозиторий примеров (GitHub): <https://github.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06>
- Исходник заводской прошивки:
  <https://github.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06/tree/main/examples/factory>
- Инструкция по прошивке: <https://docs.waveshare.com/ESP32-S3-Touch-AMOLED-2.06/Firmware-Flashing>
- Архив исходников (zip):
  <https://github.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06/archive/refs/heads/main.zip>
- Релизы прошивок:
  <https://github.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06/releases>
- Заводской образ:
  <https://raw.githubusercontent.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06/main/firmware/ESP32-S3-Touch-AMOLED-2.06_FactoryOnly_20261016.bin>
- Онлайн-проект заводской прошивки на WaveHub:
  <https://hub.waveshare.com/projects/WS-7PPJ39DP?device=ESP32-S3-Touch-AMOLED-2.06>

## 2. Аппаратные ресурсы

- Принципиальная схема V1.0:
  <https://github.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06/raw/main/hardware/schematic/ESP32-S3-Touch-AMOLED-2.06-Schematic-V1.0.pdf>
- Чертежи габаритов (zip):
  <https://www.waveshare.net/w/upload/e/ef/ESP32-S3-Touch-AMOLED-2.06-SIZE.zip>
  - локально распаковано в [`../../01-hardware/mechanical/`](../../01-hardware/mechanical/):
    PDF-чертёж `ESP32-S3-Touch-AMOLED-2.06-dimensions.pdf`, PNG-превью и STEP-модель
    `esp32-s3-touch-amoled-2_06_20260914.stp` (14 МБ).
  - параметры дисплея и гайд по UI см. в
    [`../../01-hardware/display-ui-spec.md`](../../01-hardware/display-ui-spec.md).

## 3. Технические даташиты и руководства

> **Локальные копии:** все перечисленные в этом разделе даташиты скачаны в папку
> [`datasheets/`](datasheets/) вместе с пояснительным
> [README](datasheets/README.md). Принципиальная схема также скопирована в
> [`../01-hardware/ESP32-S3-Touch-AMOLED-2.06-Schematic-V1.0.pdf`](../01-hardware/ESP32-S3-Touch-AMOLED-2.06-Schematic-V1.0.pdf).

### ESP32-S3

- Datasheet: <https://documentation.espressif.com/esp32-s3_datasheet_en.pdf>
- Technical Reference Manual:
  <https://documentation.espressif.com/esp32-s3_technical_reference_manual_en.pdf>

### Микросхемы платы

- QMI8658 (IMU): <https://files.waveshare.com/wiki/common/QMI8658C.pdf>
- PCF85063 (RTC): <https://files.waveshare.com/wiki/common/PCF85063A.pdf>
- AXP2101 (PMU): <https://files.waveshare.com/wiki/common/X-power-AXP2101_SWcharge_V1.0.pdf>
- ES8311 (кодек): <https://files.waveshare.com/wiki/common/ES8311.DS.pdf>
- ES8311 User Guide: <https://files.waveshare.com/wiki/common/ES8311.user.Guide.pdf>
- FT3168 (тач): <https://files.waveshare.com/wiki/common/FT3168.pdf>
- ES7210 (АЦП микрофонов): <https://files.waveshare.com/wiki/common/ES7210-datasheet.pdf>
- CO5300 (дисплей): <https://files.waveshare.com/wiki/common/CO5300_Datasheet_V0.00.pdf>

## 4. Программные инструменты

- Конвертация китайских символов (Zimo221):
  <https://files.waveshare.com/wiki/common/Zimo221.7z>
- Image2Lcd (конвертация изображений в битмапы):
  <https://files.waveshare.com/wiki/common/Image2Lcd2.9.zip>
- Espressif Flash Download Tool:
  <https://dl.espressif.com/public/flash_download_tool.zip>
- Руководство Flash Download Tool:
  <https://docs.espressif.com/projects/esp-test-tools/en/latest/esp32/production_stage/tools/flash_download_tool.html>

## 5. Прочие ресурсы

- Tutorial по конвертации изображений:
  <https://www.waveshare.com/wiki/Image_extraction>
- Tutorial по конвертации шрифтов:
  <https://www.waveshare.com/wiki/Ink_Screen_Font_Library_Tutorial>
- Документация MicroPython: <https://docs.micropython.org/en/latest/>
- Документация ESP32 Arduino Core:
  <https://docs.espressif.com/projects/arduino-esp32/en/latest/index.html>
- arduino-esp32: <https://github.com/espressif/arduino-esp32>
- ESP-IDF: <https://github.com/espressif/esp-idf>
- XiaoZhi AI: <https://github.com/78/xiaozhi-esp32>
- Прошивки Waveshare для AI-плат:
  <https://github.com/waveshareteam/ESP32-AIChats/tree/master/xiaozhi-esp32>
- Репозиторий поддержки библиотек Waveshare:
  <https://github.com/waveshareteam/ESP32-display-support/tree/master>
- SquareLine Studio tutorial:
  <https://www.waveshare.com/wiki/Waveshare_SquareLine_Studio>

## 6. Проекты сообщества

> Проекты независимые, поддерживаются авторами; ссылки даны Waveshare как примеры.

| Автор / проект | Ссылки |
| --- | --- |
| **HermannBjorgvin** — Clawdmeter | <https://github.com/HermannBjorgvin/Clawdmeter> |
| **Volos Projects** — ESP32 + Smartwatch = Smart Home Control | YouTube: <https://www.youtube.com/watch?v=pLcABak9Scc> · GitHub: <https://github.com/VolosR/waveshareControl> |
| **Tsixom0** — Waveshare ESP32-S3 2.06 AMOLED AI Assistant (Watch Buddy) | <https://github.com/Tsixom0/Waveshare-esp32-s3-2.06-amoled-AI-Assistant> |
| **fbiego** — Chronos Navio firmware (навигация) | GitHub: <https://github.com/fbiego/chronos-navio> · Reddit: <https://www.reddit.com/r/esp32/comments/1tzllb4/chronos_navio_firmware/> |
| **HillPhantom** — собственная smartwatch OS с локальным AI-чатботом | YouTube: <https://www.youtube.com/watch?v=8E_TNjW6jl0> |
| **Armagan Amcalar** — CoyoPedal (ESP32-S3 A2-Full NAM pedalboard) | Гайд: <https://coyopedal.playtaurus.com/> · GitHub: <https://github.com/dashersw/coyopedal> |
| **Chris Speer** — Rust Watch (прошивка на Rust) | <https://github.com/cspeer1978/waveshare-watch-rs> |
| **Floyd Steinberg** — BLE MIDI на часах Waveshare | YouTube: <https://www.youtube.com/watch?v=xMbKWZInKWU> |

## 7. Локальная копия репозитория

В процессе подготовки этой документации репозиторий примеров скачивался в
`/tmp/opencode/amoled206` (временная папка, может отсутствовать после перезагрузки).
Основные материалы: `examples/arduino`, `examples/esp-idf`, `examples/factory`, `firmware`,
`hardware/schematic`.
