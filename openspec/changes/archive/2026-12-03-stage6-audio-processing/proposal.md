# Proposal

## Why

Требования `audio-processing` уже описывают эквалайзер, визуализатор, crossfade и ReplayGain, но в коде есть только математика crossfade и заглушки: эквалайзер — статичные полоски, визуализатор не связан со звуком, ReplayGain не читается и не считается.

## What Changes

- Десятиполосный эквалайзер на биквадратных фильтрах: усиления −12…+12 дБ, встроенные пресеты, свои пресеты, включение/выключение, сохранение в TOML.
- Живой визуализатор: спектр из аудиопотока, 16 полос, обновление не чаще 30 кадров в секунду.
- Crossfade: использовать готовую математику `crossfade.rs` в движке.
- ReplayGain: чтение тегов, фоновый расчёт при отсутствии, сохранение в SQLite.

Спецификации уже существуют (`audio-processing`), поведение не меняется — `skip_specs`.

## Capabilities

### New Capabilities

Нет.

### Modified Capabilities

Нет, требования уже в `audio-processing`.

## Impact

- `src/audio/equalizer.rs` (новый), `src/audio/visualizer.rs` (новый), `src/audio/engine.rs`, `src/audio/source.rs`.
- `src/settings.rs`, `src/app.rs`, `src/i18n.rs`.
- SQLite — поля ReplayGain.
