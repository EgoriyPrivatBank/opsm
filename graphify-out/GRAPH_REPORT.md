# Graph Report - music-player-rust  (2026-12-04)

## Corpus Check
- 157 files · ~133,463 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 11 file(s) not represented in the graph (top: .toml 7, (none) 3, .ice 1)

## Summary
- 3225 nodes · 4891 edges · 279 communities (234 shown, 45 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 109 edges (avg confidence: 0.77)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `db5b7fe0`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- TrayCommand
- ADDED Requirements
- ADDED Requirements
- Requirements
- Requirements
- ADDED Requirements
- Requirements
- ADDED Requirements
- Requirements
- ADDED Requirements
- theme.rs
- ADDED Requirements
- Key
- Источники
- Requirements
- Requirements
- 1. `iced::daemon`
- Системный слой: проверка крейтов (Windows + Linux)
- ADDED Requirements
- Requirements
- Db
- 10. Изменения 0.13 → 0.14, важные для плеера
- 1. `tray-icon` 0.27.0
- Queue
- ADDED Requirements
- Requirements
- Rust audio stack для локального музыкального плеера (Windows + Linux)
- Cargo.toml
- iced 0.14.0 — проверенный API
- ADDED Requirements
- Requirements
- ADDED Requirements
- Requirements
- Design — библиотека
- Command
- Design — архитектура OPSM
- 1. `rodio` 0.23: устройство вывода, перечисление, выбор по имени, смена на ходу
- 3. Два источника одновременно с независимой громкостью (кроссфейд)
- 4. Свой `rodio::Source` в 0.23
- 6. `symphonia` 0.6.1: кодеки и **вопрос про Opus**
- 4. Кастомный фрейм окна
- 6. Контроль перерисовки (redraw)
- 2. `single-instance` 0.3.3
- 3. `notify-rust` 4.19.0
- 4. `rusqlite` 0.43.0
- Icon
- Proposal
- Design — ядро звука
- Proposal
- ADDED Requirements
- 10. Biquad EQ
- 5. `rodio::Decoder` в 0.23: форматы, фичи, seek
- 7. `symphonia` 0.6: минимальный цикл декодирования и отличия от 0.5
- 2. Открыть/закрыть окно в рантайме и потом выйти
- 5. Рендерер: `tiny-skia` vs `wgpu`
- 7. Изображения из памяти
- 9. Клавиатура и фокус
- Cargo.toml, фичи и MSRV
- Источники
- 5. `lofty` 0.25.5
- 6. `image` 0.25.10
- 7. Windows-специфика
- 9. `window-vibrancy` (актуальная версия — 0.8.1, не 0.7)
- Proposal
- Requirements
- Requirement: Background Customization
- ADDED Requirements
- Tasks
- Tasks
- Requirement: Background Customization
- Requirements
- Requirement: Now Playing Card And Equalizer Placement
- 2. `rodio::Player` в 0.23
- 8. ReplayGain / EBU R128
- single_instance.rs
- Requirement: Panel And Window Customization
- opsm
- tray.rs
- Requirement: Player Bar And Typography
- Производительность OPSM
- Безопасность зависимостей (cargo audit)
- Requirement: Sidebar Customization
- Requirement: Table Customization
- Requirement: Keyboard Shortcuts
- Requirement: Main Window Zones
- Requirement: Now Playing Card And Equalizer Placement
- Requirement: Panel And Window Customization
- Requirement: Player Bar And Typography
- Requirement: Sidebar Customization
- Requirement: Table Customization
- Requirement: Keyboard Shortcuts
- Requirement: Main Window Zones
- Requirement: Borderless Window
- Requirement: Equalizer Screen
- Requirement: First Run And Background Scan
- Requirement: Now Playing Screen
- Requirement: Player Bar
- Requirement: Borderless Window
- Requirement: Equalizer Screen
- Requirement: First Run And Background Scan
- Requirement: Now Playing Screen
- Requirement: Player Bar
- Requirement: Default Theme
- Requirement: Shipped Themes
- Requirement: Theme Error Handling
- Requirement: Theme File Model
- Requirement: Theme Reload
- Requirement: Library View
- Requirement: Settings And Localization
- Requirement: Track Table
- Requirement: Window Geometry And Responsive Layout
- Requirement: Default Theme
- Requirement: Shipped Themes
- Requirement: Theme Error Handling
- Requirement: Theme File Model
- Requirement: Theme Reload
- Requirement: Library View
- Requirement: Settings And Localization
- Requirement: Track Table
- Requirement: Window Geometry And Responsive Layout
- 2026-12-03-bootstrap-requirements/README.md
- audio-core/README.md
- Tasks
- library-core/README.md
- Message
- lyrics.rs
- test_data.rs
- App
- Library
- Design — интерфейс
- Proposal
- Tasks
- screenshots.rs
- Tab
- ADDED Requirements
- ui-shell/README.md
- diagnostics.rs
- Design
- Proposal
- LibraryEvent
- scan.rs
- Journal
- crossfade.rs
- Decisions
- i18n.rs
- Tasks
- Задание: разработать плеер OPSM (Open Platform Sound Machine)
- Design
- Proposal
- ADDED Requirements
- Design
- Requirement: Playlist Management Controls
- Requirement: Manual Lyrics Persisted Per Track
- Tasks
- Статус OPSM
- Proposal
- library_scan.rs
- OPSM: продолжай этап 5
- ADDED Requirements
- Requirement: Dislike Modes Setting
- Requirement: Equal and Zero Weights
- Requirement: Skip Detection Window
- Requirement: Time-Based Recovery
- Requirement: Track Weight Storage
- Requirement: Weight Reduction on Skip
- Requirement: Weight Restoration on Completion
- Requirement: Weighted Random Selection
- PendingClose
- Requirement: All Tracks Excluded
- Requirement: Broken File Skips Neutral
- Requirement: Dislike Mark
- Requirement: Weight Update Persisted Before Restart
- engine.rs
- device.rs
- Design
- Tasks
- Requirement: Frameless Window Resizing
- Requirement: Equalizer Toggle State
- Proposal
- equalizer.rs
- Design
- Audio
- Proposal
- Design
- Tasks
- db.rs
- Requirement: Playback Mode Feedback
- Requirement: Search Field Usable
- Requirement: Queue Screen
- Tasks
- OPSM: тестирование GUI и разбор багов
- Proposal
- engine.rs
- Tasks
- settings.rs
- SortKey
- main.rs
- ADDED Requirements
- audio_probe.rs
- game_mode.rs
- Requirement: Tray Menu Follows Interface Language
- Requirement: Search Panel Replaces The Always-Visible Field
- db.rs
- gui-testing/tasks.md
- Proposal
- Design
- app.rs
- tags.rs
- Requirement: Favorite Survives A Disappearing File
- Requirement: Crossfade survives an output device switch
- Баги
- Requirement: Window Memory Keeps A Fresh Maximized Flag
- path
- .for_tests
- Ручные проверки
- Requirement: External Files Resolve Against The Whole Library
- probe.rs
- sort_header
- Requirement: Shuffle Does Not Repeat The Previous Track
- search-and-track-menu/proposal.md
- Dialog
- ADDED Requirements
- Requirement: Removing A Track From The Queue
- Requirement: Sidebar Side Applies To Every Screen
- Requirement: Limited Search For The Search Panel
- Track
- Change: ui-fixes — рабочие элементы управления и адаптивная раскладка
- paths.rs
- ADDED Requirements
- Requirement: Output Device List In Settings
- Design — ui-fixes
- Tasks — ui-fixes
- Requirement: Removing A Track From The Library Keeps The File
- search-and-track-menu/tasks.md
- Requirement: Playlist Order And Icon Are Stored
- Задачи
- Плейлисты под управлением правой кнопкой
- Requirement: Creating A Playlist From The Track Menu
- app.rs
- Дизайн: управление плейлистами правой кнопкой

## God Nodes (most connected - your core abstractions)
1. `Message` - 177 edges
2. `App` - 121 edges
3. `Key` - 104 edges
4. `update()` - 60 edges
5. `Icon` - 43 edges
6. `Статус OPSM` - 42 edges
7. `Library` - 42 edges
8. `Db` - 42 edges
9. `Track` - 41 edges
10. `LibraryEvent` - 38 edges

## Surprising Connections (you probably didn't know these)
- `background_layer()` --references--> `image`  [INFERRED]
  src/app.rs → docs/research/system.md
- `playlist_icon()` --references--> `image`  [INFERRED]
  src/app.rs → docs/research/system.md
- `cover()` --references--> `image`  [INFERRED]
  src/app.rs → docs/research/system.md
- `render()` --calls--> `program()`  [INFERRED]
  tests/screenshots.rs → src/app.rs
- `Изменение `ui-fixes`: громкость, сортировка, mute, раскладка, устройство вывода, иконки и рендер` --references--> `apply_renderer()`  [EXTRACTED]
  docs/status.md → src/main.rs

## Import Cycles
- 1-file cycle: `src/system/mod.rs -> src/system/mod.rs`

## Communities (279 total, 45 thin omitted)

### Community 0 - "TrayCommand"
Cohesion: 0.19
Nodes (11): spawn(), Tray, tray_menu_title(), tray_title_handles_missing_parts(), tray_title_shows_artist_and_title(), TrayCommand, Next, PlayPause (+3 more)

### Community 1 - "ADDED Requirements"
Cohesion: 0.04
Nodes (45): ADDED Requirements, Purpose, Requirement: Background Scanning With Progress, Requirement: Duplicate Detection With Confirmation, Requirement: Instant Startup Without Rescan, Requirement: Library Search, Requirement: Library Views, Requirement: Manual Library Refresh (+37 more)

### Community 2 - "ADDED Requirements"
Cohesion: 0.04
Nodes (45): ADDED Requirements, Purpose, Requirement: Background Tasks Pause During Game Mode, Requirement: Close Button Exits the Program, Requirement: Game Mode Activation, Requirement: Game Mode Disables Interface Load, Requirement: Linux and Wayland Fallbacks, Requirement: Minimize to Tray by Default (+37 more)

### Community 3 - "Requirements"
Cohesion: 0.04
Nodes (45): music-library Specification, Purpose, Requirement: Background Scanning With Progress, Requirement: Duplicate Detection With Confirmation, Requirement: Instant Startup Without Rescan, Requirement: Library Search, Requirement: Library Views, Requirement: Manual Library Refresh (+37 more)

### Community 4 - "Requirements"
Cohesion: 0.04
Nodes (45): Purpose, Requirement: Background Tasks Pause During Game Mode, Requirement: Close Button Exits the Program, Requirement: Game Mode Activation, Requirement: Game Mode Disables Interface Load, Requirement: Linux and Wayland Fallbacks, Requirement: Minimize to Tray by Default, Requirement: Open Files from File Manager and Drag and Drop (+37 more)

### Community 5 - "ADDED Requirements"
Cohesion: 0.05
Nodes (41): ADDED Requirements, Purpose, Requirement: Broken File Skips Neutral, Requirement: Dislike Mark, Requirement: Dislike Modes Setting, Requirement: Equal and Zero Weights, Requirement: Skip Detection Window, Requirement: Time-Based Recovery (+33 more)

### Community 6 - "Requirements"
Cohesion: 0.29
Nodes (6): Purpose, Requirement: Dislike Mark Toggle, Requirements, Scenario: Cleared track returns to shuffle, Scenario: Second press clears the mark, smart-shuffle Specification

### Community 7 - "ADDED Requirements"
Cohesion: 0.05
Nodes (37): ADDED Requirements, Purpose, Requirement: Audio decoding, Requirement: Broken file handling, Requirement: Output device selection, Requirement: Playback controls, Requirement: Playback queue, Requirement: Repeat modes (+29 more)

### Community 8 - "Requirements"
Cohesion: 0.05
Nodes (37): audio-playback Specification, Purpose, Requirement: Audio decoding, Requirement: Broken file handling, Requirement: Output device selection, Requirement: Playback controls, Requirement: Playback queue, Requirement: Repeat modes (+29 more)

### Community 9 - "ADDED Requirements"
Cohesion: 0.06
Nodes (34): ADDED Requirements, Purpose, Requirement: Lrc Timing And Offset, Requirement: Lyrics Source Priority, Requirement: Malformed Lrc Lines, Requirement: Manual Lrc Loading, Requirement: Missing Lyrics State, Requirement: Plain Text Lyrics (+26 more)

### Community 10 - "theme.rs"
Cohesion: 0.07
Nodes (40): Theme, accent_button(), accent_button_radius(), background_kind_and_image_resolve(), BackgroundKind, CoverBlur, CoverColor, Gradient (+32 more)

### Community 11 - "ADDED Requirements"
Cohesion: 0.06
Nodes (34): ADDED Requirements, Purpose, Requirement: Adding Tracks to Playlists, Requirement: Favorites Playlist, Requirement: Missing Tracks in Playlists, Requirement: Playlist Creation, Requirement: Playlist Deletion, Requirement: Playlist Persistence (+26 more)

### Community 12 - "Key"
Cohesion: 0.02
Nodes (93): Key, AddFolder, AddToPlaylist, Album, .ALL, Appearance, Artist, BlackList (+85 more)

### Community 13 - "Источники"
Cohesion: 0.15
Nodes (13): auto-launch, cpal, Linux / EWMH / Wayland, lofty, notify-rust, rusqlite, single-instance / IPC, sysinfo (+5 more)

### Community 14 - "Requirements"
Cohesion: 0.05
Nodes (41): lyrics Specification, Purpose, Requirement: Lrc Timing And Offset, Requirement: Lyrics Panel On Now Playing, Requirement: Lyrics Source Priority, Requirement: Malformed Lrc Lines, Requirement: Manual Lrc Loading, Requirement: Manual Lyrics Persisted Per Track (+33 more)

### Community 15 - "Requirements"
Cohesion: 0.05
Nodes (42): playlists-favorites Specification, Purpose, Requirement: Adding Tracks to Playlists, Requirement: Favorites Playlist, Requirement: Missing Tracks in Playlists, Requirement: Playlist Creation, Requirement: Playlist Deletion, Requirement: Playlist Management Controls (+34 more)

### Community 16 - "1. `iced::daemon`"
Cohesion: 0.25
Nodes (8): 1.1. Сигнатура `iced::daemon::daemon(...)`, 1.2. `TitleFn`, `ViewFn`, `ThemeFn`, 1.3. Как разделяется состояние между окнами, 1.4. `Daemon::run(...)`, 1.5. Важное поведение daemon, 1.6. Официальный пример, 1.7. Минимальный скелет daemon (собран из API, не из примера), 1. `iced::daemon`

### Community 17 - "Системный слой: проверка крейтов (Windows + Linux)"
Cohesion: 0.25
Nodes (7): 10. Autostart (не требуется продуктом — только доступность), 8.1. X11 — реалистично, 8.2. Wayland — «не поддерживается», 8. Linux: детект fullscreen — X11 vs Wayland, Открытые вопросы, Сводная таблица, Системный слой: проверка крейтов (Windows + Linux)

### Community 18 - "ADDED Requirements"
Cohesion: 0.06
Nodes (33): ADDED Requirements, Purpose, Requirement: Audio hot path, Requirement: Interface frame rate cap, Requirement: Lazy cover loading, Requirement: Low priority for background tasks, Requirement: Performance measurement, Requirement: Redraw only on changes (+25 more)

### Community 19 - "Requirements"
Cohesion: 0.06
Nodes (33): Purpose, Requirement: Audio hot path, Requirement: Interface frame rate cap, Requirement: Lazy cover loading, Requirement: Low priority for background tasks, Requirement: Performance measurement, Requirement: Redraw only on changes, Requirement: Release build (+25 more)

### Community 20 - "Db"
Cohesion: 0.15
Nodes (6): checked_name(), Db, favorite_dislike_and_weight_events_persist(), playlists_keep_order_and_surface_missing_files(), run(), GroupSummary

### Community 21 - "10. Изменения 0.13 → 0.14, важные для плеера"
Cohesion: 0.29
Nodes (7): 10.1. `Application` / `Sandbox`, 10.2. `Task` vs `Command`, 10.3. `subscription`, 10.4. `Theme` / `theme::Palette`, 10.5. `container::Style` и `button::Style`, 10.6. Прочие ломающие изменения 0.14, 10. Изменения 0.13 → 0.14, важные для плеера

### Community 22 - "1. `tray-icon` 0.27.0"
Cohesion: 0.29
Nodes (7): 1.1. Метаданные и фичи, 1.2. Пакеты для Linux, 1.3. Точный API, 1.4. Windows: создаёт ли tray-icon своё скрытое окно?, 1.5. Официальный пример и интеграция с winit/iced, 1.6. Пункт меню с текущим треком и его обновление, 1. `tray-icon` 0.27.0

### Community 23 - "Queue"
Cohesion: 0.11
Nodes (31): all_excluded_stops_without_looping(), append_after_the_queue_ended_can_start_the_new_track(), append_keeps_current_and_adds_to_the_end(), append_to_empty_queue_selects_the_first_new_track(), auto_advance_repeats_current_with_repeat_one(), dislike_update_reaches_shuffle(), excluded_tracks_are_never_picked(), next_at_end_stops_when_repeat_off() (+23 more)

### Community 24 - "ADDED Requirements"
Cohesion: 0.06
Nodes (32): ADDED Requirements, Purpose, Requirement: Built-in equalizer presets, Requirement: Crossfade, Requirement: Crossfade on short tracks, Requirement: Equalizer bypass, Requirement: ReplayGain background calculation, Requirement: ReplayGain from tags (+24 more)

### Community 25 - "Requirements"
Cohesion: 0.06
Nodes (32): audio-processing Specification, Purpose, Requirement: Built-in equalizer presets, Requirement: Crossfade, Requirement: Crossfade on short tracks, Requirement: Equalizer bypass, Requirement: ReplayGain background calculation, Requirement: ReplayGain from tags (+24 more)

### Community 26 - "Rust audio stack для локального музыкального плеера (Windows + Linux)"
Cohesion: 0.33
Nodes (5): 0. Главный вывод (сначала про противоречие в постановке задачи), 9. Sample-rate conversion: делает ли это rodio/cpal, Rust audio stack для локального музыкального плеера (Windows + Linux), Источники, Открытые вопросы

### Community 27 - "Cargo.toml"
Cohesion: 0.33
Nodes (6): Cargo.toml, Анализ, метрики, обработка, Вариант A (рекомендуемый): rodio со всеми нужными кодеками, Вариант B: symphonia 0.6.1 напрямую, Вариант C: Opus (Ogg Opus) — рекомендуемый путь, Кто требует C-тулчейн (важно для Windows)

### Community 28 - "iced 0.14.0 — проверенный API"
Cohesion: 0.33
Nodes (5): 3.1. Как задать настройки для каждого окна в daemon, 3. `iced::window::Settings` в 0.14, 8. Tray (иконка в системном трее), iced 0.14.0 — проверенный API, Открытые вопросы

### Community 29 - "ADDED Requirements"
Cohesion: 0.07
Nodes (29): ADDED Requirements, Purpose, Requirement: Export Settings Playlists and Weights to One File, Requirement: Import Settings Playlists and Weights from One File, Requirement: Import Validates Before Applying, Requirement: Installed Version Data Location, Requirement: Portable Version Data Location, Requirement: Restore Playback State (+21 more)

### Community 30 - "Requirements"
Cohesion: 0.07
Nodes (29): Purpose, Requirement: Export Settings Playlists and Weights to One File, Requirement: Import Settings Playlists and Weights from One File, Requirement: Import Validates Before Applying, Requirement: Installed Version Data Location, Requirement: Portable Version Data Location, Requirement: Restore Playback State, Requirement: Restore Window Geometry (+21 more)

### Community 31 - "ADDED Requirements"
Cohesion: 0.09
Nodes (22): ADDED Requirements, Purpose, Requirement: Application Name OPSM, Requirement: Installer Requires No Internet, Requirement: Linux Package, Requirement: No Network Access at Runtime, Requirement: Optimized Release Build, Requirement: Portable Folder Build (+14 more)

### Community 32 - "Requirements"
Cohesion: 0.09
Nodes (22): distribution Specification, Purpose, Requirement: Application Name OPSM, Requirement: Installer Requires No Internet, Requirement: Linux Package, Requirement: No Network Access at Runtime, Requirement: Optimized Release Build, Requirement: Portable Folder Build (+14 more)

### Community 33 - "Design — библиотека"
Cohesion: 0.22
Nodes (8): Design — библиотека, Дубликаты, Потоки, Проверка, Ревью этапа 3 и исправления, Сканирование, Схема, Теги и обложки

### Community 34 - "Command"
Cohesion: 0.08
Nodes (24): Command, Enqueue, Next, Pause, Play, Previous, RemoveFromQueue, Seek (+16 more)

### Community 35 - "Design — архитектура OPSM"
Cohesion: 0.15
Nodes (12): Design — архитектура OPSM, Ключевые технические решения, Модули, Не цели, Потоки и владение, Проверенные версии и решения по зависимостям, Проверка, Ревью этапа 1 и исправления (+4 more)

### Community 36 - "1. `rodio` 0.23: устройство вывода, перечисление, выбор по имени, смена на ходу"
Cohesion: 0.40
Nodes (5): 1.1 Открыть дефолтное устройство, 1.2 `MixerDeviceSink` и `mixer()`, 1.3 Перечисление устройств и выбор по имени, 1.4 Смена устройства на ходу (без перезапуска процесса), 1. `rodio` 0.23: устройство вывода, перечисление, выбор по имени, смена на ходу

### Community 37 - "3. Два источника одновременно с независимой громкостью (кроссфейд)"
Cohesion: 0.40
Nodes (5): 3.1 Что есть в 0.23, а чего нет, 3.2 Рабочий подход для кроссфейда: по `Player` на трек, 3.3 Готовый кроссфейд на уровне `Source`, 3.4 Ловушка миксера (важно для плеера, который добавляет треки по клику), 3. Два источника одновременно с независимой громкостью (кроссфейд)

### Community 38 - "4. Свой `rodio::Source` в 0.23"
Cohesion: 0.40
Nodes (5): 4.1 Точный трейт, 4.2 `current_span_len` — семантика (цитата из доков), 4.3 Минимальная рабочая реализация, 4.4 Семантика `Source::try_seek`, 4. Свой `rodio::Source` в 0.23

### Community 39 - "6. `symphonia` 0.6.1: кодеки и **вопрос про Opus**"
Cohesion: 0.40
Nodes (5): 6.1 Список кодеков (проверено), 6.2 Opus: **нет, не декодирует**, 6.3 Правильный стек для `.opus` (Ogg Opus), 6. `symphonia` 0.6.1: кодеки и **вопрос про Opus**, API декодирования

### Community 40 - "4. Кастомный фрейм окна"
Cohesion: 0.40
Nodes (5): 4.1. Функции `window::*`, 4.2. `iced::mouse::Interaction`, 4.3. Как понять, какое окно прислало событие, 4.4. Пример кастомного фрейма, 4. Кастомный фрейм окна

### Community 41 - "6. Контроль перерисовки (redraw)"
Cohesion: 0.40
Nodes (5): 6.1. Reactive rendering в 0.14, 6.2. Какие API существуют, 6.3. Ограничение анимации ~30 fps, 6.4. Перерисовываться только при изменении состояния, 6. Контроль перерисовки (redraw)

### Community 42 - "2. `single-instance` 0.3.3"
Cohesion: 0.40
Nodes (5): 2.1. Метаданные, 2.2. Реальный API (и почему `SingleInstanceCallback` не существует), 2.3. Поведение по платформам, 2.4. Альтернативы, 2. `single-instance` 0.3.3

### Community 43 - "3. `notify-rust` 4.19.0"
Cohesion: 0.40
Nodes (5): 3.1. Метаданные, 3.2. API: заголовок + текст + картинка, 3.3. Фичи по платформам, 3.4. Linux без notification daemon, 3. `notify-rust` 4.19.0

### Community 44 - "4. `rusqlite` 0.43.0"
Cohesion: 0.40
Nodes (5): 4.1. Метаданные, 4.2. `bundled` и C-компилятор, 4.3. Основной API, 4.4. Потокобезопасность, 4. `rusqlite` 0.43.0

### Community 45 - "Icon"
Cohesion: 0.06
Nodes (34): document(), hex(), Icon, Close, Equalizer, icon(), Favorites, Gamepad (+26 more)

### Community 46 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 47 - "Design — ядро звука"
Cohesion: 0.18
Nodes (10): Design — ядро звука, Границы, Декодирование, Конец трека и переходы, Очередь, Поиск позиции, Поток и владение, Проверка (+2 more)

### Community 48 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 49 - "ADDED Requirements"
Cohesion: 0.25
Nodes (7): ADDED Requirements, Purpose, Requirement: Color Customization, Scenario: Переопределение отдельного цвета, Scenario: Производные цвета от акцента, Scenario: Цвета из палитры по умолчанию, Spec Delta

### Community 50 - "10. Biquad EQ"
Cohesion: 0.50
Nodes (4): 10.1 Крейт `biquad`, 10.2 Реализовать самому — тоже нормально, 10.3 Чего нет в rodio, 10. Biquad EQ

### Community 51 - "5. `rodio::Decoder` в 0.23: форматы, фичи, seek"
Cohesion: 0.50
Nodes (4): 5.1 Тип и конструкторы, 5.2 Поддерживаемые форматы и точные имена фич, 5.3 Поддерживает ли `Decoder` seek?, 5. `rodio::Decoder` в 0.23: форматы, фичи, seek

### Community 52 - "7. `symphonia` 0.6: минимальный цикл декодирования и отличия от 0.5"
Cohesion: 0.50
Nodes (4): 7.1 Точные пути модулей, 7.2 Минимальный цикл (адаптировано из GETTING_STARTED, v0.6), 7.3 Отличия 0.5 → 0.6 (то, что реально меняет код), 7. `symphonia` 0.6: минимальный цикл декодирования и отличия от 0.5

### Community 53 - "2. Открыть/закрыть окно в рантайме и потом выйти"
Cohesion: 0.50
Nodes (4): 2.1. Открыть окно, 2.2. Закрыть одно окно, не завершая процесс, 2.3. Выйти из программы полностью, 2. Открыть/закрыть окно в рантайме и потом выйти

### Community 54 - "5. Рендерер: `tiny-skia` vs `wgpu`"
Cohesion: 0.50
Nodes (4): 5.1. Точные имена фич, 5.2. Что по умолчанию, 5.3. Работает ли прозрачность с `tiny-skia`, 5. Рендерер: `tiny-skia` vs `wgpu`

### Community 55 - "7. Изображения из памяти"
Cohesion: 0.50
Nodes (4): 7.1. `image::Handle`, 7.2. Использование с виджетом `image`, 7.3. SVG, 7. Изображения из памяти

### Community 56 - "9. Клавиатура и фокус"
Cohesion: 0.50
Nodes (4): 9.1. Подписка, 9.2. События и модификаторы, 9.3. Фокус `text_input`, 9. Клавиатура и фокус

### Community 57 - "Cargo.toml, фичи и MSRV"
Cohesion: 0.50
Nodes (4): Cargo.toml, фичи и MSRV, Варианты зависимостей, Все фичи iced 0.14.0, Минимальная версия Rust

### Community 58 - "Источники"
Cohesion: 0.50
Nodes (4): docs.rs (iced 0.14.0), GitHub (тег 0.13.0 и обсуждения), GitHub (тег 0.14.0, commit 3997291), Источники

### Community 59 - "5. `lofty` 0.25.5"
Cohesion: 0.50
Nodes (4): 5.1. Метаданные, 5.2. Точный API чтения, 5.3. Изменения API в 0.25 относительно старых версий, 5. `lofty` 0.25.5

### Community 60 - "6. `image` 0.25.10"
Cohesion: 0.50
Nodes (4): 6.1. Метаданные, 6.2. API, 6.3. Раздувание дефолтных фич, 6. `image` 0.25.10

### Community 61 - "7. Windows-специфика"
Cohesion: 0.50
Nodes (4): 7.1. Перечисление аудиовыходов через cpal 0.18, 7.2. Детект чужого fullscreen-окна на Windows, 7.3. Список процессов: `sysinfo` 0.40.5, 7. Windows-специфика

### Community 62 - "9. `window-vibrancy` (актуальная версия — 0.8.1, не 0.7)"
Cohesion: 0.50
Nodes (4): 9.1. Метаданные, 9.2. Что делает, 9.3. Работает ли с iced, 9. `window-vibrancy` (актуальная версия — 0.8.1, не 0.7)

### Community 63 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 64 - "Requirements"
Cohesion: 0.25
Nodes (7): Purpose, Requirement: Color Customization, Requirements, Scenario: Переопределение отдельного цвета, Scenario: Производные цвета от акцента, Scenario: Цвета из палитры по умолчанию, theme-system Specification

### Community 65 - "Requirement: Background Customization"
Cohesion: 0.29
Nodes (7): Requirement: Background Customization, Scenario: Градиент, Scenario: Заполнение и растяжение, Scenario: Изображение с затемнением, Scenario: Однотонный фон, Scenario: Размытая обложка, Scenario: Цвет под обложку

### Community 66 - "ADDED Requirements"
Cohesion: 0.29
Nodes (6): ADDED Requirements, Purpose, Requirement: Queue Screen, Scenario: Смена порядка перетаскиванием, Scenario: Удаление трека из очереди, Spec Delta

### Community 67 - "Tasks"
Cohesion: 0.29
Nodes (6): 1. Спецификации и архитектура, 2. Каркас проекта, 3. Пробы этапа 1, 4. Карта и проверки, Tasks, Workflow follow-up

### Community 68 - "Tasks"
Cohesion: 0.29
Nodes (6): 1. Очередь, 2. Декодирование, 3. Движок, 4. Проверка, Tasks, Workflow follow-up

### Community 69 - "Requirement: Background Customization"
Cohesion: 0.29
Nodes (7): Requirement: Background Customization, Scenario: Градиент, Scenario: Заполнение и растяжение, Scenario: Изображение с затемнением, Scenario: Однотонный фон, Scenario: Размытая обложка, Scenario: Цвет под обложку

### Community 70 - "Requirements"
Cohesion: 0.20
Nodes (9): Purpose, Requirement: Dislike Mark Visibility, Requirement: Now Playing Navigation, Requirements, Scenario: Leave the visualizer, Scenario: Mark a track, Scenario: Open settings, Scenario: State after restart (+1 more)

### Community 71 - "Requirement: Now Playing Card And Equalizer Placement"
Cohesion: 0.33
Nodes (6): Requirement: Now Playing Card And Equalizer Placement, Scenario: Всплывающий эквалайзер по умолчанию, Scenario: Закреплённый эквалайзер, Scenario: Скрытие карточки, Scenario: Текст или визуализатор вместо обложки, Scenario: Форма обложки

### Community 72 - "2. `rodio::Player` в 0.23"
Cohesion: 0.67
Nodes (3): 2.1 Очерёдность, 2.2 Может ли `Player` делать seek?, 2. `rodio::Player` в 0.23

### Community 73 - "8. ReplayGain / EBU R128"
Cohesion: 0.67
Nodes (3): 8.1 `ebur128` — рекомендую, 8.2 Прочие крейты, 8. ReplayGain / EBU R128

### Community 74 - "single_instance.rs"
Cohesion: 0.14
Nodes (15): can_connect(), claim(), dead_channel(), empty_message_keeps_no_paths(), format_paths(), forward(), forwarding_reaches_the_listener(), name_is_taken() (+7 more)

### Community 75 - "Requirement: Panel And Window Customization"
Cohesion: 0.33
Nodes (6): Requirement: Panel And Window Customization, Scenario: Панели вплотную, Scenario: Плавающие панели, Scenario: Полупрозрачность и рамка, Scenario: Прозрачность окна, Scenario: Тень панелей

### Community 79 - "tray.rs"
Cohesion: 0.15
Nodes (15): Lang, En, Ru, icon_rgba(), Items, labels(), pump_messages(), run() (+7 more)

### Community 80 - "Requirement: Player Bar And Typography"
Cohesion: 0.33
Nodes (6): Requirement: Player Bar And Typography, Scenario: Вид кнопки play/pause, Scenario: Высота нижней панели, Scenario: Значки и логотип из темы, Scenario: Порядок кнопок, толщина ползунков и форма бегунка, Scenario: Шрифты интерфейса и текстов песен

### Community 81 - "Производительность OPSM"
Cohesion: 0.25
Nodes (7): Замеры этапа 1 (каркас, 2026-12-03), Замеры этапа 2 (ядро звука, 2026-12-03), Замеры этапа 3 (библиотека, 2026-12-03), Замеры этапа 4 (интерфейс, 2026-12-03), Правила, которые нельзя нарушать при оптимизации, Производительность OPSM, Сборка

### Community 82 - "Безопасность зависимостей (cargo audit)"
Cohesion: 0.50
Nodes (3): Безопасность зависимостей (cargo audit), Итог, Правила на будущее

### Community 85 - "Requirement: Sidebar Customization"
Cohesion: 0.33
Nodes (6): Requirement: Sidebar Customization, Scenario: Логотип, картинка и счётчик, Scenario: Панель справа, Scenario: Порядок пунктов, Scenario: Режим только значков, Scenario: Скрытие пункта

### Community 86 - "Requirement: Table Customization"
Cohesion: 0.33
Nodes (6): Requirement: Table Customization, Scenario: Отключение превью и чередование строк, Scenario: Плотность таблицы, Scenario: Порядок колонок, Scenario: Стиль играющего трека, Scenario: Ширина колонки

### Community 87 - "Requirement: Keyboard Shortcuts"
Cohesion: 0.33
Nodes (6): Requirement: Keyboard Shortcuts, Scenario: Mute, Scenario: Отключение горячих клавиш, Scenario: Переключение треков, Scenario: Пробел, Scenario: Стрелки перемотки и громкости

### Community 88 - "Requirement: Main Window Zones"
Cohesion: 0.33
Nodes (6): Requirement: Main Window Zones, Scenario: Выделение активного пункта, Scenario: Подсказка поля поиска, Scenario: Состав боковой панели, Scenario: Стартовый раздел, Scenario: Счётчик треков

### Community 89 - "Requirement: Now Playing Card And Equalizer Placement"
Cohesion: 0.33
Nodes (6): Requirement: Now Playing Card And Equalizer Placement, Scenario: Всплывающий эквалайзер по умолчанию, Scenario: Закреплённый эквалайзер, Scenario: Скрытие карточки, Scenario: Текст или визуализатор вместо обложки, Scenario: Форма обложки

### Community 90 - "Requirement: Panel And Window Customization"
Cohesion: 0.33
Nodes (6): Requirement: Panel And Window Customization, Scenario: Панели вплотную, Scenario: Плавающие панели, Scenario: Полупрозрачность и рамка, Scenario: Прозрачность окна, Scenario: Тень панелей

### Community 91 - "Requirement: Player Bar And Typography"
Cohesion: 0.33
Nodes (6): Requirement: Player Bar And Typography, Scenario: Вид кнопки play/pause, Scenario: Высота нижней панели, Scenario: Значки и логотип из темы, Scenario: Порядок кнопок, толщина ползунков и форма бегунка, Scenario: Шрифты интерфейса и текстов песен

### Community 92 - "Requirement: Sidebar Customization"
Cohesion: 0.33
Nodes (6): Requirement: Sidebar Customization, Scenario: Логотип, картинка и счётчик, Scenario: Панель справа, Scenario: Порядок пунктов, Scenario: Режим только значков, Scenario: Скрытие пункта

### Community 93 - "Requirement: Table Customization"
Cohesion: 0.33
Nodes (6): Requirement: Table Customization, Scenario: Отключение превью и чередование строк, Scenario: Плотность таблицы, Scenario: Порядок колонок, Scenario: Стиль играющего трека, Scenario: Ширина колонки

### Community 94 - "Requirement: Keyboard Shortcuts"
Cohesion: 0.33
Nodes (6): Requirement: Keyboard Shortcuts, Scenario: Mute, Scenario: Отключение горячих клавиш, Scenario: Переключение треков, Scenario: Пробел, Scenario: Стрелки перемотки и громкости

### Community 95 - "Requirement: Main Window Zones"
Cohesion: 0.33
Nodes (6): Requirement: Main Window Zones, Scenario: Выделение активного пункта, Scenario: Подсказка поля поиска, Scenario: Состав боковой панели, Scenario: Стартовый раздел, Scenario: Счётчик треков

### Community 96 - "Requirement: Borderless Window"
Cohesion: 0.40
Nodes (5): Requirement: Borderless Window, Scenario: Закрытие собственной кнопкой, Scenario: Изменение размера за угол, Scenario: Перемещение за верхнюю зону, Scenario: Разворот на весь экран

### Community 97 - "Requirement: Equalizer Screen"
Cohesion: 0.40
Nodes (5): Requirement: Equalizer Screen, Scenario: Выбор пресета, Scenario: Закрытие эквалайзера, Scenario: Открытие эквалайзера, Scenario: Сохранение своего пресета

### Community 98 - "Requirement: First Run And Background Scan"
Cohesion: 0.40
Nodes (5): Requirement: First Run And Background Scan, Scenario: Интерфейс во время сканирования, Scenario: Окончание сканирования, Scenario: Первый запуск с пустой библиотекой, Scenario: Старт сканирования

### Community 99 - "Requirement: Now Playing Screen"
Cohesion: 0.40
Nodes (5): Requirement: Now Playing Screen, Scenario: Выбор правой колонки, Scenario: Открытие экрана «Сейчас играет», Scenario: Трек без текста, Scenario: Фон из обложки

### Community 100 - "Requirement: Player Bar"
Cohesion: 0.40
Nodes (5): Requirement: Player Bar, Scenario: Переключение play и pause, Scenario: Перемотка полосой прогресса, Scenario: Прогресс при скрытой правой карточке, Scenario: Состав нижней панели

### Community 101 - "Requirement: Borderless Window"
Cohesion: 0.40
Nodes (5): Requirement: Borderless Window, Scenario: Закрытие собственной кнопкой, Scenario: Изменение размера за угол, Scenario: Перемещение за верхнюю зону, Scenario: Разворот на весь экран

### Community 102 - "Requirement: Equalizer Screen"
Cohesion: 0.40
Nodes (5): Requirement: Equalizer Screen, Scenario: Выбор пресета, Scenario: Закрытие эквалайзера, Scenario: Открытие эквалайзера, Scenario: Сохранение своего пресета

### Community 103 - "Requirement: First Run And Background Scan"
Cohesion: 0.40
Nodes (5): Requirement: First Run And Background Scan, Scenario: Интерфейс во время сканирования, Scenario: Окончание сканирования, Scenario: Первый запуск с пустой библиотекой, Scenario: Старт сканирования

### Community 104 - "Requirement: Now Playing Screen"
Cohesion: 0.40
Nodes (5): Requirement: Now Playing Screen, Scenario: Выбор правой колонки, Scenario: Открытие экрана «Сейчас играет», Scenario: Трек без текста, Scenario: Фон из обложки

### Community 105 - "Requirement: Player Bar"
Cohesion: 0.40
Nodes (5): Requirement: Player Bar, Scenario: Переключение play и pause, Scenario: Перемотка полосой прогресса, Scenario: Прогресс при скрытой правой карточке, Scenario: Состав нижней панели

### Community 106 - "Requirement: Default Theme"
Cohesion: 0.50
Nodes (4): Requirement: Default Theme, Scenario: Возврат к теме по умолчанию, Scenario: Первый запуск, Scenario: Удалённый файл темы по умолчанию

### Community 107 - "Requirement: Shipped Themes"
Cohesion: 0.50
Nodes (4): Requirement: Shipped Themes, Scenario: AMOLED-чёрная тема, Scenario: Полный список тем после установки, Scenario: Светлая тема

### Community 108 - "Requirement: Theme Error Handling"
Cohesion: 0.50
Nodes (4): Requirement: Theme Error Handling, Scenario: Недопустимое значение параметра, Scenario: Работа после ошибки, Scenario: Синтаксическая ошибка

### Community 109 - "Requirement: Theme File Model"
Cohesion: 0.50
Nodes (4): Requirement: Theme File Model, Scenario: Один файл — одна тема, Scenario: Отсутствие встроенного редактора, Scenario: Редактирование вне программы

### Community 110 - "Requirement: Theme Reload"
Cohesion: 0.50
Nodes (4): Requirement: Theme Reload, Scenario: Воспроизведение при перезагрузке, Scenario: Отсутствие автоматического слежения, Scenario: Перезагрузка изменённого акцента

### Community 111 - "Requirement: Library View"
Cohesion: 0.50
Nodes (4): Requirement: Library View, Scenario: Обновление библиотеки, Scenario: Переход на вкладку жанров, Scenario: Четыре вкладки библиотеки

### Community 112 - "Requirement: Settings And Localization"
Cohesion: 0.50
Nodes (4): Requirement: Settings And Localization, Scenario: Возврат на русский, Scenario: Переключение на английский, Scenario: Разделы настроек

### Community 113 - "Requirement: Track Table"
Cohesion: 0.50
Nodes (4): Requirement: Track Table, Scenario: Подсветка играющего трека, Scenario: Превью обложки в строке, Scenario: Сортировка по названию

### Community 114 - "Requirement: Window Geometry And Responsive Layout"
Cohesion: 0.50
Nodes (4): Requirement: Window Geometry And Responsive Layout, Scenario: Возврат широкого окна, Scenario: Восстановление размера и положения, Scenario: Узкое окно

### Community 115 - "Requirement: Default Theme"
Cohesion: 0.50
Nodes (4): Requirement: Default Theme, Scenario: Возврат к теме по умолчанию, Scenario: Первый запуск, Scenario: Удалённый файл темы по умолчанию

### Community 116 - "Requirement: Shipped Themes"
Cohesion: 0.50
Nodes (4): Requirement: Shipped Themes, Scenario: AMOLED-чёрная тема, Scenario: Полный список тем после установки, Scenario: Светлая тема

### Community 117 - "Requirement: Theme Error Handling"
Cohesion: 0.50
Nodes (4): Requirement: Theme Error Handling, Scenario: Недопустимое значение параметра, Scenario: Работа после ошибки, Scenario: Синтаксическая ошибка

### Community 118 - "Requirement: Theme File Model"
Cohesion: 0.50
Nodes (4): Requirement: Theme File Model, Scenario: Один файл — одна тема, Scenario: Отсутствие встроенного редактора, Scenario: Редактирование вне программы

### Community 119 - "Requirement: Theme Reload"
Cohesion: 0.50
Nodes (4): Requirement: Theme Reload, Scenario: Воспроизведение при перезагрузке, Scenario: Отсутствие автоматического слежения, Scenario: Перезагрузка изменённого акцента

### Community 120 - "Requirement: Library View"
Cohesion: 0.50
Nodes (4): Requirement: Library View, Scenario: Обновление библиотеки, Scenario: Переход на вкладку жанров, Scenario: Четыре вкладки библиотеки

### Community 121 - "Requirement: Settings And Localization"
Cohesion: 0.50
Nodes (4): Requirement: Settings And Localization, Scenario: Возврат на русский, Scenario: Переключение на английский, Scenario: Разделы настроек

### Community 122 - "Requirement: Track Table"
Cohesion: 0.50
Nodes (4): Requirement: Track Table, Scenario: Подсветка играющего трека, Scenario: Превью обложки в строке, Scenario: Сортировка по названию

### Community 123 - "Requirement: Window Geometry And Responsive Layout"
Cohesion: 0.50
Nodes (4): Requirement: Window Geometry And Responsive Layout, Scenario: Возврат широкого окна, Scenario: Восстановление размера и положения, Scenario: Узкое окно

### Community 130 - "Tasks"
Cohesion: 0.33
Nodes (5): 1. База, 2. Сканирование и теги, 3. Проверка, Tasks, Workflow follow-up

### Community 133 - "Message"
Cohesion: 0.03
Nodes (88): a_content_action_closes_the_search(), fuzz_actions(), Message, AddToPlaylist, BlackListChanged, CloseApp, Closed, CloseMenus (+80 more)

### Community 134 - "lyrics.rs"
Cohesion: 0.14
Nodes (25): applies_offset_to_every_line(), expands_multiple_timestamps_per_line(), finds_current_line(), from_lrc(), from_tag(), ignores_byte_order_mark_before_first_timestamp(), line_at(), load() (+17 more)

### Community 135 - "test_data.rs"
Cohesion: 0.25
Nodes (6): generate(), MANY_TRACKS, test_data(), TestLibrary, unique_root(), write_tiny_wav()

### Community 136 - "App"
Cohesion: 0.11
Nodes (12): App, background_for(), blurred_cover(), boot(), external_file_search(), focus_existing_window(), Playlist, minimal_track() (+4 more)

### Community 137 - "Library"
Cohesion: 0.04
Nodes (34): DbCommand, AddToPlaylist, Albums, ApplyPlayEvent, Artists, Batch, BeginScan, CreatePlaylist (+26 more)

### Community 138 - "Design — интерфейс"
Cohesion: 0.22
Nodes (8): Design — интерфейс, Действия, Ограничения этапа, Проверка, Ревью этапа 4, Состояние, Тема, Форма

### Community 139 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 140 - "Tasks"
Cohesion: 0.25
Nodes (7): 1. Каркас окна, 2. Библиотека, 3. Плеер, 4. Тема и язык, 5. Проверка, Tasks, Workflow follow-up

### Community 141 - "screenshots.rs"
Cohesion: 0.13
Nodes (16): Screen, Favorites, Library, NowPlaying, Playlist, Queue, Settings, baseline_path() (+8 more)

### Community 142 - "Tab"
Cohesion: 0.40
Nodes (5): Tab, Albums, All, Artists, Genres

### Community 143 - "ADDED Requirements"
Cohesion: 0.15
Nodes (12): ADDED Requirements, Requirement: Dislike Mark Visibility, Requirement: Equalizer Toggle State, Requirement: Frameless Window Resizing, Scenario: Bottom-right corner, Scenario: Hide the card, Scenario: Mark a track, Scenario: Minimum size (+4 more)

### Community 145 - "diagnostics.rs"
Cohesion: 0.13
Nodes (18): civil_from_days(), clip_detail(), crash_report_holds_backtrace_and_tail(), detail_is_clipped(), DETAIL_LIMIT, drive_path_start(), install_panic_hook(), is_noise() (+10 more)

### Community 146 - "Design"
Cohesion: 0.25
Nodes (7): Context, Decisions, Design, Goals / Non-Goals, Migration Plan, Open Questions, Risks / Trade-offs

### Community 147 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 148 - "LibraryEvent"
Cohesion: 0.15
Nodes (24): main(), wait_albums(), wait_artists(), wait_duplicates(), wait_for(), wait_genres(), wait_scan(), wait_tracks() (+16 more)

### Community 149 - "scan.rs"
Cohesion: 0.29
Nodes (8): TrackInput, BATCH_SIZE, metadata(), scan(), send_batch(), spawn(), supported(), walk()

### Community 150 - "Journal"
Cohesion: 0.31
Nodes (3): Journal, recent_buffer_keeps_two_hundred(), record_message_formats_window_and_theme()

### Community 151 - "crossfade.rs"
Cohesion: 0.11
Nodes (28): both_sides_limit_the_fade(), fade_duration(), fade_progress(), fade_progress_ends_immediately_without_a_fade(), fade_progress_runs_from_start_to_end(), fade_progress_stays_zero_before_the_fade_window(), gains(), gains_clamp_out_of_range_progress() (+20 more)

### Community 152 - "Decisions"
Cohesion: 0.15
Nodes (12): 1. Поиск — состояние в `App`, отдельная команда БД, 2. Запрос на каждый ввод, без задержки, 3. Результаты поиска — панель в потоке под шапкой, 4. Контекстное меню — `iced_aw::ContextMenu` на каждой строке, 5. Состав меню зависит от источника, 6. Удаление из библиотеки — запись БД, не файл, 7. Удаление из очереди — чистый помощник и команда движка, 8. Иконки и локализация (+4 more)

### Community 153 - "i18n.rs"
Cohesion: 0.70
Nodes (4): en(), i18n_complete(), ru(), text()

### Community 154 - "Tasks"
Cohesion: 0.25
Nodes (7): 1. Файлы тем и применение цветов, 2. Кастомизация интерфейса, 3. Настройки, окно и язык, 4. Резервная копия, 5. Проверка, Tasks, Workflow follow-up

### Community 155 - "Задание: разработать плеер OPSM (Open Platform Sound Machine)"
Cohesion: 0.15
Nodes (12): 10. Проверка и ревью, 11. Правила, 1. Кто ты и что делаешь, 2. Где работать и что читать, 3. Обязательные скиллы и инструменты, 4. OpenSpec: все изменения, 5. Graphify: карта проекта, 6. Продукт (+4 more)

### Community 156 - "Design"
Cohesion: 0.15
Nodes (12): Context, Decisions, Design, Goals / Non-Goals, Migration Plan, Open Questions, Risks / Trade-offs, Веса (+4 more)

### Community 157 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 158 - "ADDED Requirements"
Cohesion: 0.17
Nodes (11): ADDED Requirements, Requirement: All Tracks Excluded, Requirement: Dislike Mark Toggle, Requirement: Weight Update Persisted Before Restart, Scenario: Broken file does not write weight, Scenario: Cleared track returns to shuffle, Scenario: Every track is excluded, Scenario: Manual choice still plays (+3 more)

### Community 159 - "Design"
Cohesion: 0.33
Nodes (5): Context, Decisions, Design, Goals / Non-Goals, Risks / Trade-offs

### Community 160 - "Requirement: Playlist Management Controls"
Cohesion: 0.18
Nodes (10): ADDED Requirements, Requirement: Playlist Management Controls, Requirement: Schema Upgrade Preserves Data, Scenario: Add and remove from interface, Scenario: Buttons show saved state, Scenario: Create and rename from interface, Scenario: Interrupted upgrade keeps library, Scenario: Old database opens after upgrade (+2 more)

### Community 161 - "Requirement: Manual Lyrics Persisted Per Track"
Cohesion: 0.20
Nodes (9): ADDED Requirements, Requirement: Lyrics Panel On Now Playing, Requirement: Manual Lyrics Persisted Per Track, Scenario: Manual file deleted, Scenario: Manual file overrides automatic, Scenario: Manual file survives restart, Scenario: Missing lyrics offers load button, Scenario: Synced lyrics follow playback (+1 more)

### Community 162 - "Tasks"
Cohesion: 0.22
Nodes (8): 1. Уже написано до изменения, 2. Схема и миграция SQLite, 3. Веса в воспроизведении, 4. Плейлисты, избранное, нелюбимые в интерфейсе, 5. Тексты в интерфейсе, 6. Проверка этапа, Tasks, Workflow follow-up

### Community 163 - "Статус OPSM"
Cohesion: 0.05
Nodes (41): Баг 5.10: «on/off» и секунды в настройках обходили словарь, Баг 5.11: сборка под Linux не проверена (запись вместо проверки), Баг 5.1: «Избранное» при исчезновении файла, Баг 5.2: кроссфейд и смена устройства вывода, Баг 5.3: перемотка во время кроссфейда, Баг 5.4: меню трея на языке интерфейса, Баг 5.5: Win+D и меню панели задач не уводят окно в трей, Баг 5.6: внешний файл при активном поиске (+33 more)

### Community 164 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 165 - "library_scan.rs"
Cohesion: 0.56
Nodes (7): collect_tracks(), picks_sidecar_cover_from_track_folder(), scan_pauses_and_resumes_after_game_mode(), scans_nested_folders_skips_broken_and_removes_deleted(), temp_dir(), wait_finished(), write_wav()

### Community 166 - "OPSM: продолжай этап 5"
Cohesion: 0.29
Nodes (6): OPSM: продолжай этап 5, Контекст сессии, Отчёт прошлой сессии (проверь по коду), Порядок работы, Сначала, Этап закрыт, только если

### Community 167 - "ADDED Requirements"
Cohesion: 0.14
Nodes (13): ADDED Requirements, Requirement: Now Playing Navigation, Requirement: Playback Mode Feedback, Requirement: Search Field Usable, Scenario: Clear the query, Scenario: Drag by grip, Scenario: Leave the visualizer, Scenario: Open settings (+5 more)

### Community 168 - "Requirement: Dislike Modes Setting"
Cohesion: 0.50
Nodes (4): Requirement: Dislike Modes Setting, Scenario: Exclude from random mode, Scenario: Mode survives restart, Scenario: Play less often mode

### Community 169 - "Requirement: Equal and Zero Weights"
Cohesion: 0.50
Nodes (4): Requirement: Equal and Zero Weights, Scenario: All weights equal, Scenario: All weights zero, Scenario: Zero weight track remains available

### Community 170 - "Requirement: Skip Detection Window"
Cohesion: 0.50
Nodes (4): Requirement: Skip Detection Window, Scenario: Skip at 29 seconds, Scenario: Skip at 31 seconds, Scenario: Switch at 30 seconds

### Community 171 - "Requirement: Time-Based Recovery"
Cohesion: 0.50
Nodes (4): Requirement: Time-Based Recovery, Scenario: Recovery stops at neutral level, Scenario: Track never disappears forever, Scenario: Weight grows over time

### Community 172 - "Requirement: Track Weight Storage"
Cohesion: 0.50
Nodes (4): Requirement: Track Weight Storage, Scenario: New track gets neutral weight, Scenario: Refresh keeps weights, Scenario: Weight survives restart

### Community 173 - "Requirement: Weight Reduction on Skip"
Cohesion: 0.50
Nodes (4): Requirement: Weight Reduction on Skip, Scenario: Repeated skips lower further, Scenario: Single skip lowers weight, Scenario: Weight never negative

### Community 174 - "Requirement: Weight Restoration on Completion"
Cohesion: 0.50
Nodes (4): Requirement: Weight Restoration on Completion, Scenario: Accumulated listens, Scenario: Early skip does not restore, Scenario: Full listen raises weight

### Community 175 - "Requirement: Weighted Random Selection"
Cohesion: 0.50
Nodes (4): Requirement: Weighted Random Selection, Scenario: Equal weights give equal chances, Scenario: Probability follows weights, Scenario: Selection is not list order

### Community 176 - "PendingClose"
Cohesion: 0.15
Nodes (14): CloseRequest, Quit, ToTray, collapsing_to_tray_does_not_cancel_a_quit(), menu_origin(), menu_origin_stays_inside_the_window(), menu_stack(), pending() (+6 more)

### Community 177 - "Requirement: All Tracks Excluded"
Cohesion: 0.67
Nodes (3): Requirement: All Tracks Excluded, Scenario: Every track is excluded, Scenario: Manual choice still plays

### Community 178 - "Requirement: Broken File Skips Neutral"
Cohesion: 0.67
Nodes (3): Requirement: Broken File Skips Neutral, Scenario: Broken file does not lower weight, Scenario: Several broken files in a row

### Community 179 - "Requirement: Dislike Mark"
Cohesion: 0.67
Nodes (3): Requirement: Dislike Mark, Scenario: Dislike keeps metadata, Scenario: Dislike lowers weight sharply

### Community 180 - "Requirement: Weight Update Persisted Before Restart"
Cohesion: 0.67
Nodes (3): Requirement: Weight Update Persisted Before Restart, Scenario: Broken file does not write weight, Scenario: Skip then restart

### Community 181 - "engine.rs"
Cohesion: 0.16
Nodes (9): Engine, Event, Error, Played, ReplayGain, State, TrackChanged, removing_a_queue_path_does_not_restart_playback() (+1 more)

### Community 184 - "device.rs"
Cohesion: 0.32
Nodes (3): list(), open_default(), OutputDevice

### Community 185 - "Design"
Cohesion: 0.25
Nodes (7): Context, Decisions, Design, Goals / Non-Goals, Migration Plan, Open Questions, Risks / Trade-offs

### Community 188 - "Tasks"
Cohesion: 0.33
Nodes (5): 1. Изменение размера окна, 2. Состояние кнопок, 3. Проверка, Tasks, Workflow follow-up

### Community 189 - "Requirement: Frameless Window Resizing"
Cohesion: 0.50
Nodes (4): Requirement: Frameless Window Resizing, Scenario: Bottom-right corner, Scenario: Minimum size, Scenario: Right edge

### Community 190 - "Requirement: Equalizer Toggle State"
Cohesion: 0.67
Nodes (3): Requirement: Equalizer Toggle State, Scenario: Hide the card, Scenario: Show the card again

### Community 191 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 192 - "equalizer.rs"
Cohesion: 0.07
Nodes (24): BANDS, Biquad, boost_raises_level_at_band_frequency(), bypass_keeps_signal_unchanged(), EqSettings, EqShared, Equalizer, EqualizerSource (+16 more)

### Community 193 - "Design"
Cohesion: 0.25
Nodes (7): Context, Decisions, Design, Goals / Non-Goals, Migration Plan, Open Questions, Risks / Trade-offs

### Community 195 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 196 - "Design"
Cohesion: 0.33
Nodes (5): Context, Decisions, Design, Goals / Non-Goals, Risks / Trade-offs

### Community 197 - "Tasks"
Cohesion: 0.33
Nodes (5): 1. Поиск и перетаскивание, 2. Навигация и режимы, 3. Проверка, Tasks, Workflow follow-up

### Community 198 - "db.rs"
Cohesion: 0.20
Nodes (18): aggregates_albums_and_artists(), delete_track_removes_row_and_links_but_keeps_file(), favorites_kept_when_file_disappears(), finds_duplicates_without_deleting_anything(), input(), manual_lyrics_path_is_stored(), playlist_covers_are_limited_to_four(), playlist_icon_roundtrip() (+10 more)

### Community 199 - "Requirement: Playback Mode Feedback"
Cohesion: 0.50
Nodes (4): Requirement: Playback Mode Feedback, Scenario: Repeat off, Scenario: Repeat one, Scenario: Shuffle on

### Community 200 - "Requirement: Search Field Usable"
Cohesion: 0.50
Nodes (4): Requirement: Search Field Usable, Scenario: Clear the query, Scenario: Drag by grip, Scenario: Type a query

### Community 201 - "Requirement: Queue Screen"
Cohesion: 0.67
Nodes (3): Requirement: Queue Screen, Scenario: Смена порядка перетаскиванием, Scenario: Удаление трека из очереди

### Community 202 - "Tasks"
Cohesion: 0.29
Nodes (6): 1. Эквалайзер, 2. Визуализатор, 3. Crossfade и ReplayGain, 4. Проверка, Tasks, Workflow follow-up

### Community 203 - "OPSM: тестирование GUI и разбор багов"
Cohesion: 0.25
Nodes (7): 0. Проверка основы, 1. Журнал действий (сделать первым), 2. Уровни тестов, 3. Правило для каждого бага, 4. Что проверяю я вручную, 5. Порядок, OPSM: тестирование GUI и разбор багов

### Community 206 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 207 - "engine.rs"
Cohesion: 0.13
Nodes (18): analyze_replay_gain(), crossfade_device(), crossfade_seek_targets_both_players(), DEFAULT_CROSSFADE, FadeResume, file_name(), gain_from_rms(), negative_gain_lowers_volume() (+10 more)

### Community 208 - "Tasks"
Cohesion: 0.25
Nodes (7): 1. Трей, 2. Игровой режим, 3. Один экземпляр и открытие файлов, 4. Уведомления и горячие клавиши, 5. Проверка, Tasks, Workflow follow-up

### Community 209 - "settings.rs"
Cohesion: 0.09
Nodes (29): corrupt_size_falls_back_to_default(), DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH, file(), half_position_is_ignored(), load(), MAX_CROSSFADE_SECS, MAX_WINDOW_SIZE (+21 more)

### Community 210 - "SortKey"
Cohesion: 0.25
Nodes (8): SortKey, AddedAt, Album, Artist, Duration, Genre, Title, Year

### Community 211 - "main.rs"
Cohesion: 0.23
Nodes (8): B1.7 Рендер нельзя переключить настройкой, Изменение `ui-fixes`: громкость, сортировка, mute, раскладка, устройство вывода, иконки и рендер, apply_renderer(), file_args(), file_argument(), log_flag_is_not_a_file_argument(), main(), run_primary()

### Community 212 - "ADDED Requirements"
Cohesion: 0.14
Nodes (13): ADDED Requirements, Purpose, Requirement: High-Frequency Messages Are Skipped, Requirement: Interface Messages Are Journaled, Requirement: Music Paths Are Shortened, Requirement: Panic Writes a Crash Report, Scenario: Debug build writes messages, Scenario: Log line for a track from another disk (+5 more)

### Community 214 - "audio_probe.rs"
Cohesion: 0.25
Nodes (5): find(), collect(), file_name(), main(), print_event()

### Community 215 - "game_mode.rs"
Cohesion: 0.24
Nodes (12): blacklist_wins_over_fullscreen(), desktop_shell_is_never_a_game(), empty_process_is_not_a_game(), Foreground, foreground(), fullscreen_unknown_app_is_a_game(), is_game(), names_ignore_case_and_path() (+4 more)

### Community 220 - "Requirement: Tray Menu Follows Interface Language"
Cohesion: 0.18
Nodes (10): ADDED Requirements, Requirement: System Minimize Follows the Tray Setting, Requirement: Tray Menu Follows Interface Language, Scenario: English interface, Scenario: Language changed at runtime, Scenario: Russian interface, Scenario: Настройка выключена, Scenario: Свёрнутое из меню панели задач окно уходит в трей (+2 more)

### Community 221 - "Requirement: Search Panel Replaces The Always-Visible Field"
Cohesion: 0.20
Nodes (9): ADDED Requirements, Requirement: Search Panel Replaces The Always-Visible Field, Requirement: Track Context Menu, Scenario: Действие из меню, Scenario: Клик по результату запускает трек, Scenario: Поиск закрывается, Scenario: Поиск раскрывается по лупе, Scenario: Правый клик по треку (+1 more)

### Community 222 - "db.rs"
Cohesion: 0.12
Nodes (16): escape_like(), now(), playlist_columns_migrate_from_an_old_database(), playlist_name_cannot_be_empty(), playlist_order_survives_restart(), refresh_playlist(), refresh_playlists(), remove_database() (+8 more)

### Community 223 - "gui-testing/tasks.md"
Cohesion: 0.22
Nodes (8): 1. Журнал действий, 2. Швы для тестов, 3. Пробные тесты уровней 2–4, 4. Тестовые данные, 5. Известные баги, 6. Случайные действия, 7. Документы и проверка, Workflow follow-up

### Community 224 - "Proposal"
Cohesion: 0.25
Nodes (7): Capabilities, Impact, Modified Capabilities, New Capabilities, Proposal, What Changes, Why

### Community 225 - "Design"
Cohesion: 0.29
Nodes (6): Context, Decisions, Design, Goals / Non-Goals, Open Questions, Risks / Trade-offs

### Community 226 - "app.rs"
Cohesion: 0.13
Nodes (30): image, background_layer(), cover(), dialog_layer(), eq_button(), equalizer_card(), error_banner(), favorites_view() (+22 more)

### Community 227 - "tags.rs"
Cohesion: 0.27
Nodes (7): file_title(), lyrics(), read(), replay_value(), TagInfo, text(), year()

### Community 232 - "Requirement: Favorite Survives A Disappearing File"
Cohesion: 0.17
Nodes (11): ADDED Requirements, Purpose, Requirement: Favorite Survives A Disappearing File, Requirement: Playlist Items Keep The Missing Mark After A Scan, Requirement: Restored File Keeps Its Mark, Scenario: Missing favorite is skipped, Scenario: Missing file stays in favorites, Scenario: Playlist item survives a scan (+3 more)

### Community 233 - "Requirement: Crossfade survives an output device switch"
Cohesion: 0.22
Nodes (8): ADDED Requirements, Purpose, Requirement: Crossfade survives an output device switch, Requirement: Seeking during a crossfade, Scenario: Перемотка во время кроссфейда, Scenario: Смена устройства во время кроссфейда, Scenario: Уходящий трек не открылся на новом устройстве, Spec Delta

### Community 234 - "Баги"
Cohesion: 0.09
Nodes (22): B1.1 Громкость меняется только между 0 % и 100 %, B1.2 Сортировка не меняет порядок и не имеет направления, B1.3 Кнопка mute не показывает, включён ли звук, B1.4 Названия треков исчезают, правая колонка не прячется, значки панели не включаются, B1.5 Нет выбора устройства вывода звука, B1.6 Эмодзи и текстовые символы вместо иконок, B1.8 ПКМ по треку закрывает приложение, B1.9 Контекстное меню не прокручивается (+14 more)

### Community 236 - "Requirement: Window Memory Keeps A Fresh Maximized Flag"
Cohesion: 0.40
Nodes (4): ADDED Requirements, Requirement: Window Memory Keeps A Fresh Maximized Flag, Scenario: Minimized snapshot does not move the window, Scenario: Quit while minimized

### Community 237 - "path"
Cohesion: 0.21
Nodes (3): CoverStore, fingerprint(), SIDECAR_NAMES

### Community 238 - ".for_tests"
Cohesion: 0.09
Nodes (35): cancelled_create_does_not_reuse_the_track(), clicking_content_closes_the_search(), create_playlist_from_menu_queues_the_track(), device_selection_waits_for_the_engine(), devices_loaded_populates_list(), escape_closes_the_search(), for_tests_renders_main_screens(), library_request() (+27 more)

### Community 239 - "Ручные проверки"
Cohesion: 0.25
Nodes (7): Проход 1 (надёжность, после `stage8-themes-settings`), Проход 2 (после `gui-testing`), Проход 3 (изменение `ui-fixes`), Проход 4 (иконки и рендер), Проход 5 (поиск и меню трека, изменение `search-and-track-menu`), Проход 6 (плейлисты, изменение `playlist-management`), Ручные проверки

### Community 240 - "Requirement: External Files Resolve Against The Whole Library"
Cohesion: 0.40
Nodes (4): ADDED Requirements, Requirement: External Files Resolve Against The Whole Library, Scenario: Known file during an active search, Scenario: Unknown file

### Community 244 - "probe.rs"
Cohesion: 0.05
Nodes (31): MAX_FRAME, new_decoder(), not_supported(), open_reader(), OPUS_CHANNELS, OPUS_RATE, OpusSource, scan_stream() (+23 more)

### Community 245 - "sort_header"
Cohesion: 0.50
Nodes (3): SortBy, sort_header(), sort_toggles_direction()

### Community 251 - "Requirement: Shuffle Does Not Repeat The Previous Track"
Cohesion: 0.40
Nodes (4): ADDED Requirements, Requirement: Shuffle Does Not Repeat The Previous Track, Scenario: No repeat with many tracks, Scenario: Two tracks keep their weights

### Community 254 - "search-and-track-menu/proposal.md"
Cohesion: 0.29
Nodes (6): Capabilities, Impact, Modified Capabilities, New Capabilities, What Changes, Why

### Community 255 - "Dialog"
Cohesion: 0.50
Nodes (4): Dialog, Create, Delete, Rename

### Community 256 - "ADDED Requirements"
Cohesion: 0.13
Nodes (14): ADDED Requirements, Requirement: Add To Playlist Submenu, Requirement: Playlist Context Menu, Requirement: Playlist Icon, Requirement: Playlist Reordering By Dragging, Scenario: Добавление в существующий плейлист, Scenario: Клик не считается перетаскиванием, Scenario: Мозаика из четырёх обложек (+6 more)

### Community 257 - "Requirement: Removing A Track From The Queue"
Cohesion: 0.33
Nodes (5): ADDED Requirements, Requirement: Removing A Track From The Queue, Scenario: Индекс в границах, Scenario: Удаление другого трека, Scenario: Удаление играющего трека

### Community 258 - "Requirement: Sidebar Side Applies To Every Screen"
Cohesion: 0.22
Nodes (8): ADDED Requirements, Requirement: Every Interface Label Is Translated, Requirement: Sidebar Side Applies To Every Screen, Scenario: Dictionary completeness, Scenario: Right sidebar on a playlist, Scenario: Right sidebar on favorites, Scenario: Toggle state in English, Scenario: Toggle state in Russian

### Community 259 - "Requirement: Limited Search For The Search Panel"
Cohesion: 0.33
Nodes (5): ADDED Requirements, Requirement: Limited Search For The Search Panel, Scenario: Поиск с лимитом, Scenario: Пропавший файл, Scenario: Пустой запрос

### Community 260 - "Track"
Cohesion: 0.08
Nodes (36): format_duration(), has_column(), ListKind, Favorites, Library, Queue, menu_actions_depend_on_source(), menu_height() (+28 more)

### Community 261 - "Change: ui-fixes — рабочие элементы управления и адаптивная раскладка"
Cohesion: 0.25
Nodes (7): Capabilities, Change: ui-fixes — рабочие элементы управления и адаптивная раскладка, Impact, Modified Capabilities, New Capabilities, What Changes, Why

### Community 263 - "paths.rs"
Cohesion: 0.48
Nodes (5): covers_dir(), data_dir(), database_path(), portable_dir(), themes_dir()

### Community 264 - "ADDED Requirements"
Cohesion: 0.25
Nodes (7): ADDED Requirements, Requirement: Interface Icons Are Drawn, Requirement: Mute Button Reflects State, Scenario: Звук включён, Scenario: Звук выключен, Scenario: Кнопки плеера, Scenario: Масштаб 150 процентов

### Community 265 - "Requirement: Output Device List In Settings"
Cohesion: 0.33
Nodes (5): ADDED Requirements, Requirement: Output Device List In Settings, Scenario: Выбор другого устройства, Scenario: Список устройств, Scenario: Устройство исчезло

### Community 266 - "Design — ui-fixes"
Cohesion: 0.40
Nodes (4): Design — ui-fixes, Открытые вопросы, Решения, Риски

### Community 267 - "Tasks — ui-fixes"
Cohesion: 0.40
Nodes (4): 1. Сломанные функции, 2. Внешний вид, 3. Завершение, Tasks — ui-fixes

### Community 268 - "Requirement: Removing A Track From The Library Keeps The File"
Cohesion: 0.33
Nodes (5): ADDED Requirements, Requirement: Removing A Track From The Library Keeps The File, Scenario: Возврат после сканирования, Scenario: Удаление из библиотеки, Scenario: Файл не тронут

### Community 269 - "search-and-track-menu/tasks.md"
Cohesion: 0.40
Nodes (4): 1. Поиск, 2. Контекстное меню трека, 3. Удаление, 4. Финал

### Community 270 - "Requirement: Playlist Order And Icon Are Stored"
Cohesion: 0.25
Nodes (7): ADDED Requirements, music-library, Requirement: Playlist Order And Icon Are Stored, Scenario: Порядок одной транзакцией, Scenario: Порядок после перезапуска, Scenario: Своя иконка в базе, Scenario: Старая база получает новые колонки

### Community 271 - "Задачи"
Cohesion: 0.25
Nodes (7): 1. База и библиотека, 2. Диалоги, 3. Меню плейлиста и иконки, 4. Перетаскивание, 5. Подменю «Добавить в плейлист», 6. Финал, Задачи

### Community 272 - "Плейлисты под управлением правой кнопкой"
Cohesion: 0.33
Nodes (5): Влияние, Возможности, Зачем, Плейлисты под управлением правой кнопкой, Что меняется

### Community 273 - "Requirement: Creating A Playlist From The Track Menu"
Cohesion: 0.33
Nodes (5): ADDED Requirements, playlists-favorites, Requirement: Creating A Playlist From The Track Menu, Scenario: Пустое имя, Scenario: Создание с треком

### Community 275 - "app.rs"
Cohesion: 0.05
Nodes (41): action_log_skips_ticks_and_names_messages(), action_of(), average_cover_color(), dismisses_search(), drag_reorders_and_plain_click_opens(), headless_screenshot_of_queue(), headless_screenshot_of_search(), headless_screenshots_of_library() (+33 more)

### Community 276 - "Дизайн: управление плейлистами правой кнопкой"
Cohesion: 0.40
Nodes (4): Дизайн: управление плейлистами правой кнопкой, Открытые вопросы, Решения, Риски

## Knowledge Gaps
- **302 isolated node(s):** `opsm`, `All`, `Albums`, `Artists`, `Genres` (+297 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1852 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **45 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Message` connect `Message` to `app.rs`, `Track`, `lyrics.rs`, `App`, `theme.rs`, `screenshots.rs`, `.for_tests`, `Tab`, `PendingClose`, `SortKey`, `app.rs`, `sort_header`, `engine.rs`, `device.rs`?**
  _High betweenness centrality (0.027) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Message` (e.g. with `Event` and `ThemeChoice`) actually correct?**
  _`Message` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `opsm`, `All`, `Albums` to the rest of the system?**
  _302 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `ADDED Requirements` be split into smaller, more focused modules?**
  _Cohesion score 0.043478260869565216 - nodes in this community are weakly interconnected._
- **Why does `Источники` connect `Источники` to `Системный слой: проверка крейтов (Windows + Linux)`, `app.rs`?**
  _High betweenness centrality (0.019) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `App` (e.g. with `BackgroundSpec` and `ThemeChoice`) actually correct?**
  _`App` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Should `ADDED Requirements` be split into smaller, more focused modules?**
  _Cohesion score 0.043478260869565216 - nodes in this community are weakly interconnected._