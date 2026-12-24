# Прошивка (заводская прошивка и общие инструкции)

Заводская прошивка восстанавливает демо-режим «из коробки» и позволяет проверить встроенные
функции. **Прошивка стирает всю flash-память** — сначала сохраните нужные данные (настройки,
NVS, свои прошивки).

## Онлайн-прошивка через WaveHub

Требуется **Chrome или Edge** (WebUSB/WebSerial).

- Прошить заводскую прошивку сейчас:
  <https://hub.waveshare.com/projects/WS-7PPJ39DP?device=ESP32-S3-Touch-AMOLED-2.06>
- Все прошивки для платы на WaveHub:
  <https://hub.waveshare.com/devices/ESP32-S3-Touch-AMOLED-2.06>
- Обзор WaveHub: <https://hub.waveshare.com/>

## Офлайн-прошивка заводской прошивки

- Файл: `ESP32-S3-Touch-AMOLED-2.06_FactoryOnly_20261016.bin`
  (ссылка: <https://raw.githubusercontent.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06/main/firmware/ESP32-S3-Touch-AMOLED-2.06_FactoryOnly_20261016.bin>).
- Адрес прошивки: **`0x00`**.
- Дата в имени файла — версия сборки. Это объединённый (merged) образ: он прошивается
  целиком с `0x0`.

### Вариант 1: Espressif Flash Download Tool

1. Скачать **Flash_download_tool**: <https://dl.espressif.com/public/flash_download_tool.zip>.
2. Инструкция: <https://docs.espressif.com/projects/esp-test-tools/en/latest/esp32/production_stage/tools/flash_download_tool.html>.
3. Выбрать чип ESP32‑S3, загрузить `.bin` по адресу `0x00`, указать COM-порт, прошить.

### Вариант 2: esptool (из README репозитория)

```bash
python -m pip install esptool
esptool.py --chip esp32s3 --port <PORT> erase_flash
esptool.py --chip esp32s3 --port <PORT> write_flash 0x0 ESP32-S3-Touch-AMOLED-2.06_FactoryOnly_20261016.bin
```

### Вариант 3: готовые combined-пакеты примеров из Releases

1. Скачать `*-combined.zip` для нужного примера и версии фреймворка со страницы
   [Releases](https://github.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06/releases/latest).
2. Распаковать, установить esptool (`python -m pip install esptool`).
3. Подключить плату по USB.
4. Windows: `flash_combined.bat COMx`; Linux: `./flash_combined.sh /dev/ttyACM0`.
5. Если плата не перезапустилась сама — сбросить/передёрнуть питание.

## Вход в download mode

Если порт не распознаётся или прошивка не стартует:

1. Зажать **BOOT**.
2. Подключить USB-кабель к ПК.
3. Отпустить **BOOT**.
4. Прошить.
5. **Перезагрузить плату по питанию** — после прошивки устройство само из download mode не выходит.

## Почему прошивка может не проходить

- **Порт занят** (открыт монитор последовательного порта) — закрыть монитор и повторить.
- **Программа ESP32-S3 упала/циклически перезагружается** — полностью обесточить, зажать
  BOOT и подать питание (форсированный download mode), затем прошить; после прошивки
  передёрнуть питание.
- **Кабель без линий данных** — заменить кабель.
- **Не тот COM-порт** — проверить в диспетчере устройств (Windows) или `dmesg`/`ls /dev/ttyACM*`
  (Linux).

## После прошивки

- Заводская прошивка стартует с экрана загрузки (`WAVESHARE` / `Loading...`) и переходит
  в оболочку ESP‑Brookesia.
- Если установлена прошивка XiaoZhi — см. [xiaozhi-ai.md](xiaozhi-ai.md): примеры и XiaoZhi
  несовместимы одновременно, для возврата к демо нужно снова прошить заводской образ.
