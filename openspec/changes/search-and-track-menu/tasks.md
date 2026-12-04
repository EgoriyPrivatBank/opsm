## 1. Поиск

- [x] 1.1 БД: `Db::search(query, limit)` — тест `search_returns_limited_rows_and_skips_missing`: лимит, регистронезависимость, `missing` не попадает, пустой запрос → пусто.
- [x] 1.2 Библиотека: команда `DbCommand::Search` + событие `LibraryEvent::SearchResults { generation, rows }`, `Library::search`.
- [x] 1.3 `App`: поля `search_open`, `search_results`, `search_generation`; сообщения `SearchToggled`, `SearchClosed`, `SearchChanged`, `SearchResults`; устаревшие поколения отбрасываются. Запрос отправляется сразу на ввод (без `SearchDue` — решение 2 в `design.md`). Тест `stale_search_results_are_ignored`.
- [x] 1.4 Шапка: иконка лупы (`search-toggle`), раскрытое поле с автофокусом, крестик (`search-close`), Esc. Тесты `search_panel_shows_results_and_closes`, `escape_closes_the_search`.
- [x] 1.5 Панель результатов: строки с обложкой, названием, исполнителем и длительностью, пустое состояние; клик → трек играет и очередь = результаты. Таблица библиотеки не фильтруется. Тесты `search_result_pressed_plays_track`, `search_does_not_filter_the_library`.
- [x] 1.6 Headless-снимок открытого поиска `target/gui-snapshots/search-1100x680.png`.

## 2. Контекстное меню трека

- [x] 2.1 `iced_aw` 0.14.1 с `context_menu` добавлен в `Cargo.toml`; `cargo check` проходит (предупреждение `unused dependency` снято интеграцией).
- [x] 2.2 Строка трека: убраны сердечко, дизлайк и выбор плейлиста; снимок `library-1100x680.png` обновлён.
- [x] 2.3 Чистая модель `track_menu(kind, track, playlists) -> Vec<MenuEntry>` + тест `menu_actions_depend_on_source` (библиотека/избранное, плейлист, очередь; пустой список плейлистов).
- [x] 2.4 Строка обёрнута в `iced_aw::ContextMenu`; меню — кнопки с иконками Lucide и подписями i18n, пункт плейлиста «В плейлист: <имя>».
- [x] 2.5 Действия `ToggleFavorite`/`ToggleDislike`/`AddToPlaylist` переиспользованы; тест `menu_messages_target_the_row` проверяет, что меню адресует нужный трек.
- [x] 2.6 Удаление: `RemoveFromPlaylist`, `QueueRemove` (чистая `remove_from_queue`), `DeleteFromLibrary` с перезапросом `tracks`, `favorites` и активного плейлиста.

## 3. Удаление

- [x] 3.1 БД: `delete_track_removes_row_and_links_but_keeps_file` — строка и связи плейлистов удалены, файл на месте. `DeleteTrack` в очереди команд.
- [x] 3.2 `remove_from_queue` — чистая функция + тест `queue_removes_entry_without_losing_position`: удаление другого трека сохраняет позицию, удаление текущего останавливает, индекс в границах.
- [x] 3.3 Обработчик `QueueRemove`/`DeleteFromLibrary` для очереди/плейлиста/библиотеки; перезапрос списков.

## 4. Финал

- [x] 4.1 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, полный `cargo test`, `cargo build --release`.
- [x] 4.2 `docs/status.md` (раздел изменения), `docs/manual-checks.md` (≤5 пунктов), при необходимости `docs/bugs.md`.
- [x] 4.3 `openspec validate search-and-track-menu --strict`, `graphify update .`, удалить `graphify-out/cache/last_query_stamp`.
- [x] 4.4 `ponytail-review` по изменению, исправить блокеры, отчитаться с ручными проверками. Не архивировать без команды пользователя.
- [x] 4.5 Исправлен вылет по ПКМ: убрана периодическая операция `is_focused` (iced_aw падал в `ContextMenu::operate`), фокус поиска ставится сообщениями открытия/закрытия; тест `search_tracks_focus_for_hotkeys`, живые проверки меню.
- [x] 4.6 Длинное контекстное меню прокручивается: высота ограничена 420 px, `menu_height` + тест `menu_height_caps_long_lists`; живая проверка с 20 плейлистами (колесо и щелчок по пункту).
