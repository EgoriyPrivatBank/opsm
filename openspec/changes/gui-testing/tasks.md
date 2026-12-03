# Tasks

## 1. Журнал действий

- [x] 1.1 Добавить `src/diagnostics.rs`: `Journal`, `utc_timestamp()`, `shorten_paths()`, `is_noise()`; тесты: формат времени, сокращение `D:\Музыка\Альбом\Песня.flac` → `Песня.flac`, фильтр `Pump`/`Spectrum`, кольцевой буфер держит 200 строк (`cargo test diagnostics`).
- [x] 1.2 Подключить журнал в `App::update`: запись сообщения с размером окна и темой; поле `App.window_size` и `Message::WindowResized` из `iced::window::Event::Resized`; тест: сообщение `PlayPause` попадает в файл во временной папке, `Pump` и `Spectrum` — нет (`cargo test journal`).
- [x] 1.3 Разобрать `--log` в `src/main.rs` (флаг не считается файлом), включить журнал в debug всегда; тест `file_args`-разбора флага (`cargo test main`).
- [x] 1.4 Установить panic hook: текст, backtrace, последние 200 строк, файл `crash-*.txt` в каталоге данных; тест записи дампа во временную папку без паники процесса (`cargo test crash`).
- [x] 1.5 Проверить журнал в запущенной debug-сборке: нажать «Следующий трек» и «Очередь», убедиться, что в `actions.log` появились строки с временем, размером и темой (живая проверка).

## 2. Швы для тестов

- [x] 2.1 Добавить `iced_test = "0.14.0"` в `[dev-dependencies]`; `cargo test` собирается, версия совпадает с `iced 0.14.0` (`cargo tree -i iced_test`).
- [x] 2.2 Добавить `App::for_tests()` (без БД, звука и трея) и `program()` без `.run()`; тест: `view` библиотеки, очереди и настроек возвращает элемент без паники (`cargo test for_tests`).
- [x] 2.3 Дать кнопкам-значкам стабильные `Id` (плеер, тема, язык, окно, трей); тест находит их через `Simulator::find` (`cargo test icon_ids`).

## 3. Пробные тесты уровней 2–4

- [x] 3.1 Уровень 2: `Simulator` — клик по «Очередь» в боковой панели даёт сообщение `ScreenSelected(Queue)` и перерисовывает экран (`cargo test simulator_queue`).
- [x] 3.2 Уровень 3: `.ice`/`Emulator` — сценарий `tests/ice/queue_navigation.ice`: клик по «Очередь», ожидание текста «Очередь пуста» (`cargo test ice_queue`). Полный сценарий смены темы — в пункте 4 вместе с остальными сценариями.
- [x] 3.3 Уровень 4: пробный снимок `tiny-skia` — экран очереди, 1100x680, «Фиолетовая ночь», RU; PNG лежит в `target/gui-snapshots/queue-1100x680.png` и показан пользователю (`cargo test headless_screenshot`). Эталон `tests/snapshots/library-ru-violet-1280x720.png` и sha256 — после принятия пользователем.

## 4. Тестовые данные

- [ ] 4.1 Генератор набора: пустая библиотека, 10 000 треков, очень длинные названия, кириллица, трек без тегов, битый файл; тест создаёт набор во временной папке и проверяет количество и имена (`cargo test test_data`).

## 5. Известные баги

- [x] 5.1 «Избранное» при исчезновении файла: delta-спека `playlists-favorites`, падающий тест, исправление; запись в `docs/bugs.md` (`cargo test favorites_kept`).
- [x] 5.2 Кроссфейд: смена устройства вывода не теряет остаток уходящего трека; delta-спека `audio-playback`, тест и исправление (`cargo test crossfade_device`).
- [x] 5.3 Кроссфейд: перемотка во время перехода двигает оба трека; delta-спека `audio-playback`, тест и исправление (`cargo test crossfade_seek`).
- [x] 5.4 Меню трея на языке интерфейса; delta-спека `system-integration`, тест строк меню и исправление (`cargo test tray_language`).
- [x] 5.5 Win+D и «Свернуть» панели задач → трей: исследовать API, при невозможности — объяснение в `docs/bugs.md` и `design.md`, ручной пункт (`cargo test`).
- [x] 5.6 Внешний файл при активном поиске разрешается в запись библиотеки: пути идут в `DbCommand::ResolvePaths`, база ищет по всем трекам; delta-спека `music-library`, тесты `cargo test external_file_search` и `resolve_paths_uses_the_whole_library`, живая проверка.
- [x] 5.7 Память окна: флаг «развёрнуто» при выходе из трея со свёрнутым окном: `remember_window` пишет признак и для свёрнутого снимка, размер и позиция не меняются; delta-спека `settings-storage`, тест `cargo test window_maximized_quit`, живая проверка.
- [x] 5.8 Взвешенный шаффл не повторяет трек подряд при трёх и более треках (при двух веса важнее); решение в `docs/bugs.md`, delta-спека `smart-shuffle`, тест `cargo test shuffle_no_repeat`.
- [x] 5.9 «Избранное» и плейлист учитывают `sidebar = right`; delta-спека `ui-shell`, тест и исправление (`cargo test sidebar_right`).
- [ ] 5.10 Хвосты RU/EN: непереведённые строки; delta-спека `ui-shell`, тест полноты словарей (`cargo test i18n_complete`).
- [ ] 5.11 Linux: `cargo build --release` под Linux (если есть среда) или явная запись «на Linux не проверено» в `docs/status.md`; `docs/manual-checks.md` с шагами для Linux (`cargo build`).

## 6. Случайные действия

- [ ] 6.1 Тест: 2000 случайных сообщений с фиксированным seed через `update`; после каждого шага инварианты (нет паники, индекс очереди в границах, громкость 0–1, трек существует или плеер остановлен) (`cargo test fuzz_actions`).

## 7. Документы и проверка

- [ ] 7.1 Создать `docs/bugs.md` (шаблон: шаги, ожидание, факт, тест, коммит) и `docs/manual-checks.md` (не более 5 пунктов за проход) — проверить, что оба файла заполнены для каждого исправленного бага.
- [ ] 7.2 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release` — все команды завершаются с кодом 0.
- [ ] 7.3 Ревью `ponytail-review`; найденное исправлено или записано в `design.md`/`docs/status.md`.
- [ ] 7.4 Обновить `docs/status.md` и `graphify update .`, проверить `openspec validate gui-testing --strict`.

## Workflow follow-up

- Архивация изменения — только после отдельной просьбы пользователя; сейчас не архивировать.
