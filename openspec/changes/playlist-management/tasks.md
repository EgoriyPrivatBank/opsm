# Задачи

## 1. База и библиотека

- [x] 1.1 Миграция `playlists`: `position`, `icon_path`; `playlists()` сортирует по позиции. Тесты `playlist_order_survives_restart`, `playlist_columns_migrate_from_an_old_database`.
- [x] 1.2 `Db::set_playlist_order(&[i64])`, `Db::set_playlist_icon(id, Option<&str>)`, `PlaylistSummary { icon_path, covers }` с обложками до четырёх. Тесты `playlist_icon_roundtrip`, `playlist_covers_are_limited_to_four`.
- [x] 1.3 Команды библиотеки `SetPlaylistOrder(Vec<i64>)` и `SetPlaylistIcon { id, path }`; после них публикуются `Playlists`.

## 2. Диалоги

- [x] 2.1 `App.dialog: Option<Dialog>` (`Delete`, `Rename`, `Create`), сообщения открытия/ввода/подтверждения/отмены, Esc и клик по фону.
- [x] 2.2 Слой диалога в `view` через `stack`, поле ввода `dialog-input`, кнопки «Отмена»/подтверждение. Тест `playlist_dialogs_open_and_close`; ввод и подтверждение покрыты тестами создания и переименования на уровне `update`.

## 3. Меню плейлиста и иконки

- [x] 3.1 ПКМ-меню плейлиста (своё `PlaylistMenu`, как у трека): переименовать, удалить, сменить/сбросить иконку; `iced_aw` удалён из зависимостей после ревью.
- [x] 3.2 Отрисовка иконки: мозаика 2×2 с заглушками, своя картинка (`Icon::Image`); «ручки» перетаскивания нет — drag идёт по всей строке. Визуальная проверка — ручная (пункт 6.1).

## 4. Перетаскивание

- [x] 4.1 Состояние `drag: Option<PlaylistDrag>`, сообщения `PlaylistDragStart`, `PlaylistDragOver`, `PlaylistReleased`; подписка на отпускание ЛКМ, пока идёт drag.
- [x] 4.2 Чистая функция `move_playlist` и сохранение порядка при отпускании. Тесты `reorder_moves_item`, `drag_reorders_and_plain_click_opens`.

## 5. Подменю «Добавить в плейлист»

- [x] 5.1 `App.menu_submenu: Option<String>`; пункт «В плейлист» обёрнут `mouse_area.on_move`, подменю с плейлистами и «Создать плейлист…». Тест `right_click_opens_the_track_menu_with_a_submenu`; наведение проверено живой проверкой (подменю открывается справа от пункта).
- [x] 5.2 Создание из подменю: `MenuCreatePlaylist(path)` открывает диалог, подтверждение создаёт плейлист и добавляет трек. Тест `create_playlist_from_menu_queues_the_track`.

## 6. Финал

- [ ] 6.1 `docs/status.md`, `docs/manual-checks.md`, `openspec validate --strict`, `graphify update .`, гейты, `ponytail-review`, коммит, отчёт с ручными проверками.
