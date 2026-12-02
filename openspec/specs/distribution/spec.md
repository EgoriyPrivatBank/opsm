# distribution Specification

## Purpose

Правила выпуска и поставки OPSM: состав сборок для Windows и Linux, работа без интернета, имя приложения и оптимизированная release-сборка.

## Requirements

### Requirement: Application Name OPSM

Имя приложения SHALL быть OPSM (Open Platform Sound Machine). Оно SHALL отображаться в заголовке окна, в системном трее, в меню и в свойствах файла.

#### Scenario: Name on all surfaces
- **WHEN** плеер запущен и пользователь открывает меню трея
- **THEN** заголовок окна, пункты меню, иконка трея и свойства файла используют имя OPSM

### Requirement: Optimized Release Build

Release-сборка SHALL выполняться с межмодульной оптимизацией (LTO) и удалением отладочных символов (strip). Готовый исполняемый файл SHALL не содержать отладочной информации.

#### Scenario: Release artifact is optimized and stripped
- **WHEN** собрана release-версия
- **THEN** исполняемый файл собран с LTO и не содержит отладочных символов

#### Scenario: Debug build is not shipped
- **WHEN** выпускается версия для пользователей
- **THEN** поставляется release-сборка, а не отладочная

### Requirement: Windows Installer

Для Windows SHALL выпускаться установщик OPSM. Установщик SHALL устанавливать плеер в систему.

#### Scenario: Installer installs the player
- **WHEN** пользователь запускает установщик Windows
- **THEN** OPSM устанавливается и запускается из установленного расположения

### Requirement: Portable Folder Build

Для Windows SHALL выпускаться портативная папка с OPSM. Портативная версия SHALL запускаться без установки.

#### Scenario: Portable build starts without installation
- **WHEN** пользователь запускает OPSM из портативной папки
- **THEN** плеер запускается без выполнения установки

#### Scenario: Portable folder is movable
- **WHEN** папка портативной версии перенесена на другой компьютер
- **THEN** OPSM запускается там без установки

### Requirement: Linux Package

Для Linux SHALL выпускаться пакет с OPSM. Пакет SHALL содержать ту же версию плеера, что и сборки для Windows.

#### Scenario: Linux package installs and runs
- **WHEN** пакет установлен в Linux
- **THEN** OPSM запускается из установленного расположения

#### Scenario: Version matches Windows build
- **WHEN** выпущена одна версия OPSM для Windows и Linux
- **THEN** номер версии в Linux-пакете совпадает с номером версии установщика Windows

### Requirement: No Network Access at Runtime

Плеер SHALL работать без доступа в интернет и SHALL не выполнять сетевых запросов. Стриминг и скачивание данных SHALL отсутствовать; доступны только локальные файлы.

#### Scenario: Offline operation
- **WHEN** компьютер не подключён к сети
- **THEN** воспроизведение, библиотека и тексты из локальных файлов работают

#### Scenario: Zero network requests
- **WHEN** плеер работает в течение 10 минут
- **THEN** исходящих сетевых запросов нет

### Requirement: Installer Requires No Internet

Установщик SHALL выполнять установку без подключения к интернету. Все необходимые для установки файлы SHALL входить в состав установщика.

#### Scenario: Installation on offline machine
- **WHEN** установщик запущен на компьютере без сети
- **THEN** установка завершается успешно и OPSM запускается

#### Scenario: No downloaded components
- **WHEN** установщик выполняется без сети
- **THEN** он не пытается скачать компоненты и не завершается ошибкой сети
