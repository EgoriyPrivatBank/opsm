# Spec Delta

## Purpose

Журнал действий интерфейса и артефакты сбоя: по ним можно восстановить, что делал пользователь перед ошибкой, не запуская отладчик и не читая исходники.

## ADDED Requirements

### Requirement: Interface Messages Are Journaled

Плеер SHALL записывать в файл журнала каждое сообщение интерфейса, прошедшее через обработку, со временем в UTC (ISO 8601), размером окна и текущей темой. Запись SHALL вестись в debug-сборке всегда и в release-сборке при флаге `--log`.

#### Scenario: Debug build writes messages

- **WHEN** программа собрана в debug и пользователь нажимает «Следующий трек»
- **THEN** в файле журнала появляется строка с временем, именем сообщения, размером окна и темой

#### Scenario: Release build stays quiet without the flag

- **WHEN** программа собрана в release и запущена без `--log`
- **THEN** файл журнала не создаётся и не дополняется

#### Scenario: Release build writes with the flag

- **WHEN** программа собрана в release и запущена с `--log`
- **THEN** журнал ведётся так же, как в debug-сборке

### Requirement: High-Frequency Messages Are Skipped

Журнал SHALL пропускать сообщения, которые приходят чаще одного раза в секунду и не меняют состояние интерфейса: тики часов, кадры визуализатора, обновления спектра.

#### Scenario: Visualizer frames do not flood the log

- **WHEN** открыт экран «Сейчас играет» с визуализатором и трек играет
- **THEN** в журнале нет строк на каждый кадр визуализатора, а действия пользователя записаны

### Requirement: Panic Writes a Crash Report

При панике плеер SHALL сохранить в отдельный файл текст ошибки, backtrace и последние 200 записей журнала. Файл SHALL создаваться и в release-сборке.

#### Scenario: Panic during update

- **WHEN** обработка сообщения паникует
- **THEN** рядом с журналом появляется файл сбоя с текстом ошибки, backtrace и последними 200 записями

### Requirement: Music Paths Are Shortened

В журнале и файле сбоя путь к музыкальному файлу SHALL быть сокращён до имени файла без папок.

#### Scenario: Log line for a track from another disk

- **WHEN** в журнал попадает трек `D:\Музыка\Альбом\Песня.flac`
- **THEN** в строке видно `Песня.flac`, а не полный путь
