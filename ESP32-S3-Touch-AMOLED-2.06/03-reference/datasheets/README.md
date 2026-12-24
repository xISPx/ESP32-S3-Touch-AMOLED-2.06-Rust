# Даташиты компонентов

Локальные копии PDF-документации на все микросхемы платы
ESP32-S3-Touch-AMOLED-2.06. Скачаны по официальным ссылкам Waveshare/Espressif.

| Файл | Компонент | Страниц | Назначение | Источник |
| --- | --- | ---: | --- | --- |
| [ESP32-S3_Datasheet_EN.pdf](ESP32-S3_Datasheet_EN.pdf) | ESP32-S3 | 87 | Основные характеристики, распиновка, электрические параметры MCU | <https://documentation.espressif.com/esp32-s3_datasheet_en.pdf> |
| [ESP32-S3_Technical_Reference_Manual_EN.pdf](ESP32-S3_Technical_Reference_Manual_EN.pdf) | ESP32-S3 | 1531 | Подробное описание периферии, регистров, системы памяти MCU | <https://documentation.espressif.com/esp32-s3_technical_reference_manual_en.pdf> |
| [QMI8658C_Datasheet.pdf](QMI8658C_Datasheet.pdf) | QMI8658C | 63 | 6-осевой IMU (акселерометр + гироскоп): регистры, I2C, прерывания | <https://files.waveshare.com/wiki/common/QMI8658C.pdf> |
| [PCF85063A_Datasheet.pdf](PCF85063A_Datasheet.pdf) | PCF85063ATL / PCF85063A | 65 | RTC: регистры времени/будильника, I2C-адрес 0x51 | <https://files.waveshare.com/wiki/common/PCF85063A.pdf> |
| [AXP2101_Datasheet.pdf](AXP2101_Datasheet.pdf) | AXP2101 | 51 | PMU: питание, зарядка, АЦП, выходы LDO/DCDC, I2C 0x34 | <https://files.waveshare.com/wiki/common/X-power-AXP2101_SWcharge_V1.0.pdf> |
| [ES8311_Datasheet.pdf](ES8311_Datasheet.pdf) | ES8311 | 31 | Аудиокодек: I2C/I2S, ЦАП/АЦП, регистры | <https://files.waveshare.com/wiki/common/ES8311.DS.pdf> |
| [ES8311_User_Guide.pdf](ES8311_User_Guide.pdf) | ES8311 | 31 | Руководство пользователя ES8311: настройка, клоки, примеры | <https://files.waveshare.com/wiki/common/ES8311.user.Guide.pdf> |
| [FT3168_Datasheet.pdf](FT3168_Datasheet.pdf) | FT3168 | 17 | Ёмкостный тач-контроллер: I2C-адрес 0x38, регистры координат | <https://files.waveshare.com/wiki/common/FT3168.pdf> |
| [ES7210_Datasheet.pdf](ES7210_Datasheet.pdf) | ES7210 | 11 | Аудио-АЦП для микрофонов: I2C/TDM, регистры | <https://files.waveshare.com/wiki/common/ES7210-datasheet.pdf> |
| [CO5300_Datasheet.pdf](CO5300_Datasheet.pdf) | CO5300 | 226 | Драйвер AMOLED-дисплея: QSPI, команды, регистры, тайминги | <https://files.waveshare.com/wiki/common/CO5300_Datasheet_V0.00.pdf> |

## Связанные файлы в документации

- Принципиальная схема V1.0:
  [`../01-hardware/ESP32-S3-Touch-AMOLED-2.06-Schematic-V1.0.pdf`](../01-hardware/ESP32-S3-Touch-AMOLED-2.06-Schematic-V1.0.pdf)
  (источник:
  <https://github.com/waveshareteam/ESP32-S3-Touch-AMOLED-2.06/raw/main/hardware/schematic/ESP32-S3-Touch-AMOLED-2.06-Schematic-V1.0.pdf>)
- Размеры/чертёж:
  <https://www.waveshare.net/w/upload/e/ef/ESP32-S3-Touch-AMOLED-2.06-SIZE.zip>

## Компоненты без официального даташита в списке Waveshare

| Компонент | Роль | Примечание |
| --- | --- | --- |
| **NS4150B** | Усилитель динамика | Waveshare не публикует PDF в разделе ресурсов. Известно из схемы: управление `PA_CTRL` = GPIO46, высокий уровень включает усилитель. Для подбора/поиска используйте название «NS4150B audio amplifier datasheet». |
| Вибромотор | Вибрация | Управление GPIO18 (схема V1.0), отдельный даташит не требуется — транзисторный ключ. |
| Аккумулятор | Питание | Рекомендация Waveshare: Li‑Ion 4×27×28 мм, 400 мАч, разъём MX1.25. |

> Примечание к CO5300: даташит очень объёмный (226 страниц) и на английском/китайском;
> для практической работы часто достаточно команд инициализации из BSP и разделов
> [peripherals.md](../01-hardware/peripherals.md).
