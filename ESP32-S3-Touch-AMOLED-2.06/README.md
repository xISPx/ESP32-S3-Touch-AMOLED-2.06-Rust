# ESP32-S3-Touch-AMOLED-2.06 — подробная документация

Полное русскоязычное руководство по часам-платформе **Waveshare ESP32-S3-Touch-AMOLED-2.06**
(ESP32-S3R8 + AMOLED 2.06″ 410×502 + тач + IMU + RTC + аудиокодек + PMU + TF-карта).

Документация собрана по официальным материалам Waveshare:

- <https://docs.waveshare.com/ESP32-S3-Touch-AMOLED-2.06>
- <https://github.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06>
- <https://www.waveshare.com/esp32-s3-touch-amoled-2.06.htm>

## Структура

| Файл | Содержание |
| --- | --- |
| [QUICKSTART.md](QUICKSTART.md) | Быстрый старт: распаковка, прошивка, первые проверки |
| [01-hardware/overview.md](01-hardware/overview.md) | Состав платы, характеристики, ключевые особенности |
| [01-hardware/pinout.md](01-hardware/pinout.md) | Полная таблица GPIO, отладочные площадки, ограничения |
| [01-hardware/power.md](01-hardware/power.md) | Питание AXP2101, аккумулятор, зарядка, кнопки BOOT/PWR |
| [01-hardware/peripherals.md](01-hardware/peripherals.md) | Дисплей CO5300, тач FT3168, IMU QMI8658, RTC PCF85063, аудио ES8311/ES7210/NS4150B, TF-карта, вибромотор |
| [01-hardware/display-ui-spec.md](01-hardware/display-ui-spec.md) | **Размеры корпуса/экрана, скругления, безопасные зоны, типографика для UI** |
| [01-hardware/mechanical/](01-hardware/mechanical/) | Чертёж PDF/PNG и STEP-модель устройства |
| [01-hardware/schematic-notes.md](01-hardware/schematic-notes.md) | Адреса I2C, состав обвязки, тепловые и механические заметки |
| [02-software/factory-firmware.md](02-software/factory-firmware.md) | Заводская прошивка и все её приложения |
| [02-software/firmware-flashing.md](02-software/firmware-flashing.md) | Прошивка через WaveHub и офлайн (Flash Download Tool) |
| [02-software/arduino.md](02-software/arduino.md) | Arduino IDE: настройка, библиотеки, примеры 01–08 |
| [02-software/esp-idf.md](02-software/esp-idf.md) | ESP-IDF: BSP, компоненты, примеры 01–06 |
| [02-software/xiaozhi-ai.md](02-software/xiaozhi-ai.md) | Голосовой AI-ассистент XiaoZhi: прошивка, активация, ограничения |
| [03-reference/resources.md](03-reference/resources.md) | Все ссылки: примеры, даташиты, утилиты, сообщество |
| [03-reference/datasheets/README.md](03-reference/datasheets/README.md) | **Скачанные PDF-даташиты** всех компонентов (10 файлов, ~34 МБ) |
| [03-reference/faq.md](03-reference/faq.md) | Официальный FAQ и практические ответы |
| [03-reference/troubleshooting.md](03-reference/troubleshooting.md) | Сводная диагностика типовых проблем |

## Коротко о плате

| Параметр | Значение |
| --- | --- |
| MCU | ESP32-S3R8, 8 МБ PSRAM (OPI), 32 МБ Flash |
| Радио | Wi‑Fi 2.4 ГГц (STA/AP), Bluetooth LE |
| Экран | 2.06″ AMOLED, 410×502, 16.7 млн цветов, CO5300, QSPI |
| Тач | FT3168, ёмкостный, I2C + INT + RESET |
| IMU | QMI8658C, 6 осей (акселерометр + гироскоп), I2C + INT |
| RTC | PCF85063ATL, I2C + INT, резервное питание |
| Питание | AXP2101 (I2C): заряд/разряд, АЦП, LDO; USB Type‑C + Li‑Ion 3.7 В MX1.25 |
| Аудио | ES8311 (ЦАП/АЦП), ES7210 (2 микрофона), NS4150B (усилитель), I2S + I2C |
| Хранилище | TF-карта (SPI/SDMMC 1-bit), разъём на плате |
| Кнопки | BOOT (GPIO0, низкий уровень = нажата), PWR (GPIO10, высокий = нажата) |
| Корпус | Готовый корпус + съёмный ремешок; НЕ водонепроницаем |

## Основные предупреждения

- **Заводская прошивка уже установлена** — можно сразу проверить все функции.
- **Прошивка через USB**: если порт не распознаётся — зажать **BOOT**, подключить USB, отпустить **BOOT** (вход в download mode). После прошивки — передёрнуть питание.
- **PWR**: долгое удержание ~6 сек выключает часы; короткое нажатие включает.
- **Кнопка BOOT / GPIO0** — загрузочная, не занимать под периферию.
- **I2C (GPIO14/15)** — общая шина для 6 устройств; внешние устройства не должны конфликтовать по адресам.
- **USB (GPIO19/20)** и **UART0 (GPIO43/44)** — не занимать без необходимости.
- Аккумулятор: рекомендуемый **4×27×28 мм, 400 мАч**, разъём MX1.25 3.7 В; ~1 ч при полной яркости, 3–4 ч с выключенной подсветкой, до ~6 ч в low‑power.
- Вибромотор: приложение Vibration подаёт вибрацию максимум на **250 мс** за одно нажатие.

> Источник сведений: официальная wiki Waveshare (англ. и кит. версии), репозиторий примеров и заводской прошивки, принципиальная схема V1.0.
