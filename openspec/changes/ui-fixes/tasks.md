# Tasks — ui-fixes

## 1. Сломанные функции

- [x] 1.1 Громкость: шаг 1 % (`slider(...).step(0.01)`), падающий тест
  `volume_slider_uses_small_step` (клик по центру ползунка даёт ~50 %, а не 0/100).
- [x] 1.2 Сортировка: кликабельные заголовки колонок и направление (`App.descending`,
  `Message::SortBy`), убрать кнопку «Фильтр»; тест `sort_toggles_direction` и
  `sort_headers_are_clickable`.
- [x] 1.3 Mute: значок и подсветка по `PlaybackState.muted`; тест `mute_button_shows_state`.
- [x] 1.4 Адаптивная раскладка: скрывать правую карточку и док-эквалайзер при узком окне,
  боковая панель — значки, колонки `FillPortion`, убрать пустую колонку 210 px; тесты
  `right_card_visible`/`sidebar_icons_mode` + headless-скриншоты 1100 и 1600 шириной.
- [x] 1.5 Устройство вывода: список в «Настройки → Звук», `Command::SwitchDevice` при выборе,
  сообщение об ошибке, подпись меняется только после подтверждения движком; тесты
  `devices_loaded_populates_list` и `device_selection_waits_for_the_engine`.

## 2. Внешний вид

- [x] 2.1 Набор SVG-иконок Lucide (сетка 24×24, линия 2, монохром) вместо эмодзи/символов:
  окно, плеер, боковая панель, таблица, настройки. Стиль согласован с пользователем (Lucide).
  Значки собираются в `src/icons.rs`, эмодзи в интерфейсе не осталось.
- [x] 2.2 Переключатель рендера по §8: `Settings.renderer` (`wgpu`), `ICED_BACKEND`
  выставляется в `main.rs` до старта iced; на Windows CPU-режим убран из интерфейса и
  игнорируется при загрузке (iced 0.14 замирает после первого кадра), на других платформах
  список `wgpu`/`tiny-skia` с подсказкой о перезапуске; тесты `renderer_defaults_to_gpu` и
  `renderer_changed_keeps_choice`; живая проверка логов обоих бэкендов.

## 3. Завершение

- [x] 3.1 Записи в `docs/bugs.md`, `docs/manual-checks.md`, `docs/status.md`; `openspec
  validate ui-fixes --strict`; `graphify update .`; по одному коммиту на баг; отчёт
  с ручными проверками. Изменение не архивировать без команды пользователя.
