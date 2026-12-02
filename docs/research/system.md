# Системный слой: проверка крейтов (Windows + Linux)

Дата проверки: 2026-12-03. Все утверждения ниже сверены с docs.rs (точные версии), crates.io API,
GitHub-репозиториями и официальной документацией Microsoft/freedesktop на момент проверки.
Всё, что не удалось подтвердить по документации, вынесено в раздел «Открытые вопросы».

Целевая конфигурация: desktop-плеер на **iced 0.14.0** (winit внутри), Windows 10/11 и Linux (X11 + Wayland),
звук через rodio/cpal.

---

## Сводная таблица

| Крейт | Версия | Дата релиза | Лицензия | Windows | Linux | C-компилятор / системные библиотеки | Сигнал поддержки |
|---|---|---|---|---|---|---|---|
| `tray-icon` | **0.27.0** | 2026-11-25 | MIT OR Apache-2.0 | ✔ | ✔ (AppIndicator или KSNI) | Linux: `gtk3` + `libayatana-appindicator3` (только для фичи `libappindicator`); для `ksni` — ничего | 426★, push 2026-12-01, 50 открытых issue |
| `single-instance` | **0.3.3** | 2021-12-16 | MIT | ✔ | ✔ (только Linux/Android) | нет | 45★, последний push 2024-07-14 — фактически заброшен |
| `notify-rust` | **4.19.0** | 2026-11-08 | MIT OR Apache-2.0 | ✔ (winrt-notification) | ✔ (zbus) | нет (по умолчанию) | 1438★, push 2026-11-08, 25 issue |
| `rusqlite` | **0.43.0** | 2026-11-15 | MIT | ✔ | ✔ | **да**, при `bundled` (компилируется `sqlite3.c`) | 4587★, push 2026-12-02, 178 issue |
| `lofty` | **0.25.5** | 2026-10-25 | MIT OR Apache-2.0 | ✔ | ✔ | нет (все зависимости — pure Rust) | 378★, 30 issue |
| `image` | **0.25.10** | 2026-03-10 | MIT OR Apache-2.0 | ✔ | ✔ | нет (asm только если включить `avif`+`nasm`) | 5926★ |
| `cpal` | **0.18.2** | 2026-08-16 | Apache-2.0 | ✔ (WASAPI) | ✔ (PipeWire/Pulse/ALSA) | Linux: `libasound2-dev` и dev-пакеты выбранного backend | 4043★, 118 issue |
| `windows` | **0.101.0** | 2026-11-30 | Apache-2.0 | ✔ | — | нет | 12976★ |
| `sysinfo` | **0.40.5** | 2026-11-30 | MIT | ✔ | ✔ | нет | 2769★, MSRV **1.95** |
| `window-vibrancy` | **0.8.1** | 2026-09-22 | Apache-2.0 | ✔ | ✖ (не поддерживается) | нет | 1043★, 22 issue |
| `auto-launch` | **0.6.0** | 2026-01-10 | MIT | ✔ | ✔ | нет | 137★, push 2026-09-17 |
| `x11rb` | **0.14.0** | 2026-07-16 | Apache-2.0 | — | ✔ | нет (pure Rust; xcb — опционально) | 436★ |
| `interprocess` | **2.4.11** | 2026-11-30 | 0BSD | ✔ | ✔ | нет | 614★, 6 issue |

Для справки: `tray-icon` реэкспортирует `muda` **0.22.0** (2026-11-25, MIT OR Apache-2.0) как `tray_icon::menu`.
`iced` — **0.14.0** (2025-12-07, MIT, 32 190★).

---

## 1. `tray-icon` 0.27.0

### 1.1. Метаданные и фичи

- Версия 0.27.0, опубликована 2026-11-25, лицензия `MIT OR Apache-2.0`, MSRV (поле `rust_version`) — **1.92**.
- Фичи: `default = ["libappindicator"]`, а также `ksni`, `libappindicator`, `muda-gtk3`, `muda-gtk4`,
  `muda-common-controls-v6`, `muda-serde`, `muda-snapshot`, `serde`.
- Важно: начиная с 0.26 дефолт сменился — в 0.25.1 дефолтом были `["muda-libxdo", "libappindicator"]`,
  в 0.26+ — только `["libappindicator"]`.

Документация crate (раздел «Platform-specific notes») прямо говорит:

> On Windows and the Linux/BSD AppIndicator backend, an event loop must be running on the thread.
> The KSNI backend runs its D-Bus service on a worker thread and does not require a GTK event loop.

> When both the `libappindicator` and `ksni` features are enabled on Linux or BSD, tray-icon uses the
> KSNI backend and emits a Cargo warning.

### 1.2. Пакеты для Linux

Из документации crate:

```
# Arch Linux / Manjaro
pacman -S gtk3 libappindicator-gtk3      # или libayatana-appindicator

# Debian / Ubuntu
sudo apt install libgtk-3-dev libappindicator3-dev   # или libayatana-appindicator3-dev
```

Там же: «The `ksni` backend does not require these system libraries unless a GTK backend is also enabled».

**`libappindicator` vs `ksni`** — это два разных бэкенда, а не обёртки одного:

| | `libappindicator` (default) | `ksni` |
|---|---|---|
| Что линкуется | GTK3 + `libayatana-appindicator3` (C-библиотеки) | только чистый Rust D-Bus (StatusNotifierItem) |
| Нужен GTK main loop | **да** (на том же потоке, где создан трей) | нет — D-Bus-сервис на рабочем потоке |
| События `TrayIconEvent` | **не приходят вообще** (меню по правому клику работает) | приходят left/middle click; `rect` пустой, right-click обрабатывает host |
| `with_tooltip` | Unsupported | — |
| Размер иконки в `rect` | нет | нет (`rect` пустой) |

Практический вывод для iced: **на Linux брать `ksni`**, иначе придётся поднимать полноценный GTK-поток
внутри приложения на iced (см. официальный winit-пример ниже). Это тянет GTK3 в процесс и конфликтует
с идеологией «iced без GTK».

```toml
[target.'cfg(target_os = "linux")'.dependencies]
tray-icon = { version = "0.27", default-features = false, features = ["ksni"] }

[target.'cfg(target_os = "windows")'.dependencies]
tray-icon = "0.27"
```

Документация предупреждает, что при одновременном включении обеих фич выбирается KSNI, но Cargo ругается.

### 1.3. Точный API

```rust
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};

pub fn Icon::from_rgba(rgba: Vec<u8>, width: u32, height: u32)
    -> Result<Icon, BadIcon>;
```

`rgba.len()` должен делиться на 4, `width * height == rgba.len() / 4`, иначе `BadIcon`.
Есть также `Icon::from_rgba_with_scale(rgba, w, h, scale_factor: f64)` — `scale_factor` учитывается только на macOS.

`TrayIconBuilder` (все методы возвращают `Self`):

| Метод | Сигнатура / примечание |
|---|---|
| `new()` | — |
| `with_id(id: impl Into<TrayIconId>)` | — |
| `with_menu(menu: Box<dyn ContextMenu>)` | Linux AppIndicator: меню нельзя снять/заменить после установки, но содержимое менять можно |
| `with_icon(icon: Icon)` | Linux AppIndicator: без меню иконка может не отображаться; пустой `Menu` достаточен |
| `with_native_icon(icon: NativeIcon)` | — |
| `with_tooltip(s: impl AsRef<str>)` | Linux AppIndicator: Unsupported |
| `with_title(s)` | Linux: показывается только вместе с иконкой; **Windows: Unsupported** |
| `with_temp_dir_path(p)` | Linux AppIndicator only; путь для PNG-иконки (`$XDG_RUNTIME_DIR/tray-icon` или `$TEMP/tray-icon`) |
| `with_menu_on_left_click(bool)` / `with_menu_on_right_click(bool)` | по умолчанию `true`; на Linux Unsupported |
| `with_guid(u128)` | Windows only — стабильный GUID иконки (сохраняет «всегда показывать» между обновлениями) |
| `build() -> Result<TrayIcon>` | — |

`TrayIcon` — методы: `set_icon`, `set_menu`, `set_tooltip`, `set_title` (Windows — no-op), `set_visible`,
`rect()`, `id()`, `set_show_menu_on_left_click/right_click`, `menu_request()`.

`TrayIconEvent` — `#[non_exhaustive] enum`:

```rust
pub enum TrayIconEvent {
    Click { id: TrayIconId, position: PhysicalPosition<f64>, rect: Rect,
            button: MouseButton, button_state: MouseButtonState },
    DoubleClick { id, position, rect, button },   // Windows only
    Enter  { id, position, rect },
    Move   { id, position, rect },
    Leave  { id, position, rect },
}
```

Обратите внимание: в 0.27 у `Click` есть поле `button_state` (`MouseButtonState::Down/Up`), то есть
на один клик приходит два события. Плюс `Enter/Move/Leave` — это «hover»-события (на Windows они
реализованы через `SetTimer` каждые 15 мс, см. исходник).

Доставка событий — два взаимоисключающих способа:

```rust
// 1) глобальный канал
pub fn TrayIconEvent::receiver<'a>() -> &'a TrayIconEventReceiver;
pub type TrayIconEventReceiver = Receiver<TrayIconEvent>;   // try_recv()/recv()

// 2) свой обработчик
pub fn TrayIconEvent::set_event_handler<F>(f: Option<F>)
where F: Fn(TrayIconEvent) + Send + Sync + 'static;
```

Документация: «This will not receive any events if `set_event_handler` has been called with a `Some` value»
и наоборот. Для меню — то же самое:

```rust
pub struct MenuEvent { pub id: MenuId }
MenuEvent::receiver();
MenuEvent::set_event_handler(Option<Arc<dyn Fn(MenuEvent) + Send + Sync>>); // muda 0.22!
```

**Ломающее изменение muda 0.22.0** (то, что тянет tray-icon 0.27): `MenuEvent::set_event_handler`
теперь принимает `Option<MenuEventHandler>`, где `MenuEventHandler = Arc<dyn Fn(MenuEvent) + Send + Sync>`.
В старом коде было `Some(move |event| ...)` — теперь нужно `Some(Arc::new(move |event| ...))`.
Об этом прямо сказано в release notes muda 0.22.0.

### 1.4. Windows: создаёт ли tray-icon своё скрытое окно?

**Да.** Проверено по исходнику `src/platform_impl/windows/mod.rs` тега `tray-icon-v0.27.0`:

1. `RegisterClassW` для класса `"tray_icon_app"` c `lpfnWndProc = tray_proc`.
2. `CreateWindowExW` со стилями `WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_TOOLWINDOW`
   (последний — чтобы окно никогда не попало в таскбар) и `WS_OVERLAPPED`, размеры `CW_USEDEFAULT/0`.
3. `Shell_NotifyIconW(NIM_ADD, …)` с `uCallbackMessage = WM_USER_TRAYICON (6002)`.
4. Обработка в `tray_proc`: `WM_USER_*` (обновление меню/иконки/тултипа/видимости), клики мыши,
   `WM_MOUSEMOVE`, таймер `WM_USER_LEAVE_TIMER_ID` для `Leave`.
5. Регистрация сообщения `"TaskbarCreated"` через `RegisterWindowMessageA` — при рестарте explorer.exe
   иконка перерегистрируется (плюс `ChangeWindowMessageFilterEx(..., MSGFLT_ALLOW, ...)` для UIPI).
6. `Drop` → `remove_tray_icon` + `DestroyWindow(self.hwnd)`.

**Чего tray-icon НЕ делает:** он не запускает цикл сообщений. Скрытое окно создаётся на вызывающем
потоке, и цикл сообщений (`GetMessage`/`DispatchMessage`, у winit — его собственный) должен крутиться
на **том же** потоке. Отсюда требование из документации «an event loop must be running on the thread».

Практическое следствие: «просто создать трей в отдельном потоке» на Windows **недостаточно** —
этому потоку придётся написать свой win32 message loop (`GetMessageW`/`TranslateMessage`/`DispatchMessageW`).
Официального примера с таким паттерном в репозитории нет: в `examples/` лежат только `tao.rs`,
`winit.rs`, `egui.rs`.

Ещё одно следствие (issue #358, закрыт): `TrackPopupMenu` вызывается **внутри** `tray_proc`
(функция `show_tray_menu`), то есть на время открытого контекстного меню запускается вложенный
модальный цикл. Репорт: «opening the tray context menu … completely blocks the UI event loop until the menu
is dismissed», пользователь подтвердил более узкий эффект. Ответ мейнтейнера: «The only thing that didn't
fire is `about_to_wait`, other events should work just fine». То есть iced/winit не получает
`about_to_wait`/`RedrawRequested`-планирование, пока меню открыто; отрисовка окна ОС при этом
не «умирает» (вложенный цикл обрабатывает paint-сообщения), но обновления состояния iced копятся
и приходят пачкой после закрытия меню. Для плеера это приемлемое поведение, но его надо знать.

### 1.5. Официальный пример и интеграция с winit/iced

Официальный пример `examples/winit.rs` (ветка `dev`) делает следующее:

```rust
let event_loop = EventLoop::<UserEvent>::with_user_event().build().unwrap();

let proxy = event_loop.create_proxy();
TrayIconEvent::set_event_handler(Some(move |event| {
    proxy.send_event(UserEvent::TrayIconEvent(event));
}));
let proxy = event_loop.create_proxy();
MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event| {
    proxy.send_event(UserEvent::MenuEvent(event));
})));

// иконка создаётся, когда цикл уже запущен:
fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
    if winit::event::StartCause::Init == cause {
        self.tray_icon = Some(Self::new_tray_icon());
    }
}

// Linux: winit не использует GTK, а для трея нужен GTK → отдельный поток
#[cfg(target_os = "linux")]
std::thread::spawn(|| {
    gtk::init().unwrap();
    let _tray_icon = Application::new_tray_icon();
    gtk::main();
});
```

То есть официальный ответ на «событийный цикл не главный GUI-цикл» такой:

- **Linux (AppIndicator)** — да, отдельный поток с `gtk::init()` + `gtk::main()`, и трей живёт там.
  Кроссплатформенно так делать нельзя: `TrayIcon` не `Send` — внутри `Box<dyn ContextMenu>`,
  а у muda `Menu`/`MenuItem` помечены `!Send + !Sync` (это вывод по составу полей; auto traits самого
  `TrayIcon` на docs.rs я не сверял — см. п. 2 «Открытых вопросов»), поэтому иконку нельзя «вернуть»
  в основной поток.
- **Windows** — иконка создаётся на потоке GUI-цикла (в winit — в `StartCause::Init`), события
  форвардятся через `EventLoopProxy`.

Про iced: официального примера нет, запрос висит открытым — issue **#252 «Example of how to use with Iced»**
(open, 2025-05-05), исторически был и #58 «Cant run tray_icon with iced-rs» (closed). В iced нельзя
получить `EventLoopProxy` winit'а, поэтому паттерн такой (это **предложение, не проверено на практике**):

1. Создать трей на главном потоке. В iced 0.14 есть `iced::window::run(id, |window: &dyn Window| …) -> Task<T>`
   — колбэк выполняется в цикле winit, это документированный способ выполнить код на UI-потоке.
2. Хранить `TrayIcon` в `thread_local!` (или в `static` c `Mutex`, если `TrayIcon` окажется `Send`);
   `TrayIcon` обязан жить всё время работы приложения, иначе иконка исчезнет.
3. Читать события: либо в `Subscription`/фоновом потоке опрашивать `TrayIconEvent::receiver().try_recv()`
   (`Receiver` отдаётся как `&'static`, канал глобальный — читать можно из любого потока), либо
   использовать `TrayIconEvent::set_event_handler` и пересылать события в iced через `stream::channel`
   в `Subscription::run`.

Итого: **с winit — работает по официальному примеру; с iced — рабочего примера нет, нужен собственный спайк.**
На Windows архитектурно проще всего: трей на главном потоке + опрос глобального канала из subscription.

### 1.6. Пункт меню с текущим треком и его обновление

`MenuItem` (muda 0.22.0):

```rust
MenuItem::new(text: impl AsRef<str>, enabled: bool, accelerator: Option<Accelerator>) -> Self
MenuItem::with_id(id: impl Into<MenuId>, text, enabled, accelerator) -> Self
fn id(&self) -> &MenuId
fn text(&self) -> String
fn set_text(&self, text: impl AsRef<str>)      // &self! пункт — разделяемый handle
fn is_enabled(&self) -> bool
fn set_enabled(&self, enabled: bool)
```

`Menu`:

```rust
Menu::new()
fn append(&self, item: &dyn IsMenuItem) -> Result<()>
fn append_items(&self, items: &[&dyn IsMenuItem]) -> Result<()>
fn insert(&self, item: &dyn IsMenuItem, position: usize) -> Result<()>
fn insert_items(&self, items: &[&dyn IsMenuItem], position: usize) -> Result<()>
fn remove(&self, item: &dyn IsMenuItem) -> Result<()>       // удаляет ВСЕ вхождения
fn remove_at(&self, position: usize) -> Option<MenuItemKind>
fn items(&self) -> Vec<MenuItemKind>
```

Правильный способ показать текущий трек — **отдельный disabled-пункт + `set_text`**, без
`remove`/`insert`:

```rust
let now_playing = MenuItem::new("—", /*enabled=*/false, None);
let play_pause  = MenuItem::new("Play", true, None);
let quit        = MenuItem::new("Quit", true, None);

let menu = Menu::new();
menu.append_items(&[&now_playing, &play_pause, &quit])?;

let tray = TrayIconBuilder::new()
    .with_tooltip("Music Player")
    .with_icon(icon)
    .with_menu(Box::new(menu))
    .build()?;

// при смене трека — на том же потоке, что владеет меню:
now_playing.set_text(format!("{artist} — {title}"));
```

Почему именно так:

- `set_text` есть и на Windows (нативный `SetMenuItemInfo`-путь muda), и на Linux;
  `Menu::insert/remove` на Linux AppIndicator ограничены («Once a menu is set, it cannot be removed or
  replaced, but its content can be changed»), а `set_text` — это изменение содержимого.
- `MenuItem` — разделяемый handle (в примерах `menu` клонируется в билдер, а `quit_i` используется
  снаружи для сравнения `event.id == quit_i.id()`), поэтому достаточно держать `MenuItem` рядом с треем.
- **Ограничение потока:** `MenuItem` и `Menu` — `!Send + !Sync`. Обновлять текст можно только из того
  потока, где создано меню. Из аудио/сетевого потока — отправлять `String` в канал, а `set_text`
  вызывать на UI-потоке.
- На Windows `set_title` трея не работает, поэтому «название трека» показывать надо именно пунктом
  меню или тултипом (`set_tooltip`, на Linux AppIndicator — Unsupported).
- Дополнительно можно использовать `PredefinedMenuItem::separator()` между «сейчас играет» и командами
  (видно в примере `tao.rs`).

---

## 2. `single-instance` 0.3.3

### 2.1. Метаданные

- Версия **0.3.3**, опубликована **2021-12-16** (больше релизов нет; `max_version = 0.3.3`).
- Лицензия MIT. 45★, последний push в репозиторий — **2024-07-14**, 4 открытых issue, ~156 строк кода.
- Фич нет (`features: {}`).

### 2.2. Реальный API (и почему `SingleInstanceCallback` не существует)

Проверено по исходнику (`src/lib.rs`) и по странице docs.rs: в крейте есть **только**
`struct SingleInstance` и модуль `error`. Никакого `SingleInstanceCallback` в 0.3.3 нет,
**и передачи аргументов первому экземпляру тоже нет** — это нужно реализовывать отдельно.

```rust
pub struct SingleInstance { /* … */ }         // Send + Sync (unsafe impl), но не Clone
impl SingleInstance {
    pub fn new(name: &str) -> Result<Self>
    pub fn is_single(&self) -> bool
}
// Drop закрывает handle/socket
```

Использование:

```rust
let instance = single_instance::SingleInstance::new("com.example.musicplayer")?;
if !instance.is_single() {
    std::process::exit(0);
}
// instance должен жить до конца программы
```

### 2.3. Поведение по платформам

| ОС | Механизм | Что это значит |
|---|---|---|
| Windows | `CreateMutexW(name)` + `GetLastError() == ERROR_ALREADY_EXISTS` | именованный mutex; при `ERROR_ALREADY_EXISTS` handle закрывается и `is_single() == false`. IPC нет. Имя — глобальное в сессии/системе (зависит от префикса `Global\`/`Local\`; крейт префикс не добавляет) |
| Linux/Android | `UnixAddr::new_abstract(name)` + `socket()`/`bind()`; `EADDRINUSE` → не первый | **абстрактный unix-сокет**. Плюс: исчезает вместе с процессом, «протухших» лок-файлов не бывает. Минус: это Linux-only механизм (на macOS/BSD другой код) |
| macOS | `flock(LOCK_EX|LOCK_NB)` на файле по указанному пути | файл-лок; путь передаётся как имя |

Ограничения, которые важны для продукта:

1. Нет доставки argv/файлов/open-url первому экземпляру — только «да/нет».
2. Нет активации окна первого экземпляра (нужно отдельно: named pipe / unix socket + «покажи окно»).
3. Linux-реализация не покрывает macOS-ветку одинаково (разные механизмы и смысл `name`).
4. Крейт не обновлялся 5 лет; `nix 0.23`, `winapi 0.3` — старые зависимости.

### 2.4. Альтернативы

Поиск по crates.io (`q=single-instance`):

| Крейт | Версия / дата | Комментарий |
|---|---|---|
| `interprocess` | **2.4.11** (2026-11-30, 0BSD, 614★, 6 issue) | Не «single instance», а готовый IPC: именованные пайпы на Windows + unix-сокеты. Активно поддерживается. Разумная база, чтобы сделать lock + передачу argv самому |
| `instance-handoff` | 0.1.0-alpha.2 (2026-10-25) | ровно про «первый владеет локом, второй шлёт запрос и выходит», но **alpha** и 389 скачиваний — в прод рано |
| `single-application` | 0.1.1 (2026-09-16) | то же назначение (локальный сокет + сообщения), 66 скачиваний — новый и непроверенный |
| `app-single-instance` | 0.1.0 (2026-02-23) | 621 скачивание, репозитория нет |
| `tauri-plugin-single-instance` | — | только для Tauri, не подходит |
| `wei-single` | 0.3.6 (2024-03-17) | форк `single-instance` того же автора (WLBF), тоже без колбэка |

**Рекомендация:** `single-instance` 0.3.3 годится только как «дешёвая проверка первого экземпляра»
(он крошечный и делает ровно это), но доставку аргументов/активацию окна придётся писать самому
на `interprocess` (2.4.11) или на `std::os::unix::net::UnixListener` + named pipe. Если нужен один
крейт «из коробки» с handoff — сейчас на crates.io нет зрелого варианта; alpha-крейты лучше не брать.
Явно зафиксировать: **`SingleInstanceCallback` из задания в этом крейте не существует** —
ни в 0.3.3, ни в более ранних версиях (0.1.0–0.3.2 тоже).

---

## 3. `notify-rust` 4.19.0

### 3.1. Метаданные

- Версия **4.19.0**, 2026-11-08, лицензия `MIT OR Apache-2.0`, MSRV 1.89. 1438★, 25 issue, активно.
- Фичи: `default = ["z"]`; `z` (= `zbus`, `serde`, `async`), `z-with-tokio`, `d` (`dbus-rs`), `d_vendored`,
  `images`, `images_no_default_features`, `preview-macos-un`, `debug_namespace`, `tokio`, `async`.
- Windows-бэкенд — `tauri-winrt-notification`; Linux/BSD — `zbus` (чистый Rust D-Bus) по умолчанию.

### 3.2. API: заголовок + текст + картинка

```rust
use notify_rust::{Notification, Timeout};

Notification::new()
    .summary("Track title")          // заголовок
    .body("Artist — Album")          // тело, многострочное
    .appname("MyPlayer")
    .image_path("/home/user/.cache/covers/123.jpg")  // картинка!
    .timeout(Timeout::Milliseconds(5000))
    .show()?;                        // -> Result<NotificationHandle>
```

Ключевой факт: **картинку надо задавать через `image_path()`**, а не через `icon()`/`image_data()`.

- `image_path(&mut self, path: &str)` — по документации: «The path is passed to the platform's native
  notification API directly — no additional dependencies or crate features are required». Поведение:
  XDG → hint `image-path`; macOS → `content_image`; Windows → передаётся в `winrt-notification`.
  В таблице «Platform Differences» строка `fn image_path(...)` отмечена ✔︎ для XDG, macOS (оба бэкенда)
  и Windows.
- `icon(&mut self, icon: &str)` — имя из иконочной темы или путь; на не-XDG системах ненадёжно.
- `image_data(...)` (пиксели) требует фичи **`images`** (тянет крейт `image` + `lazy_static`)
  и поддерживается только на XDG — для нашего случая не нужно, если есть файл обложки.
- `hint(...)` — **только XDG**: в таблице `fn hint(...)` для macOS/Windows стоит `-`, что по легенде
  означает «will not compile». То есть `Hint::*` нельзя использовать в общем коде для Windows.

### 3.3. Фичи по платформам

| Платформа | Что нужно в Cargo.toml |
|---|---|
| Windows | `notify-rust = "4.19"` (фичи не нужны, winrt тянется по `cfg(target_os = "windows")`) |
| Linux (по умолчанию) | `notify-rust = "4.19"` → `zbus`, C-библиотек не требуется |
| Linux через libdbus | `features = ["d"]` (или `d_vendored`) — вот тут нужен `libdbus-1-dev` / вендоренная сборка |
| Картинка из файла | ничего дополнительно (`image_path`) |
| Картинка из пикселей | `features = ["images"]` |

### 3.4. Linux без notification daemon

`show()` возвращает `Result<NotificationHandle>`; если на сессии нет владельца
`org.freedesktop.Notifications` (голый X без DE, некоторые WM, контейнер), D-Bus-вызов завершится
ошибкой → вернётся `Err`, паники не будет. Явного абзаца «что если демона нет» в документации
`Notification`/README **нет** — это вывод из архитектуры (клиент D-Bus) и типа возврата; практическую
проверку см. в «Открытых вопросах».

Что делать в коде: игнорировать ошибку и/или проверять доступность заранее —
`notify_rust::get_server_information()` и `get_capabilities()` (обе — XDG-only, см. таблицу функций).
Для плеера: уведомление о смене трека — best-effort, никогда не блокирует воспроизведение и не
показывает ошибку пользователю.

---

## 4. `rusqlite` 0.43.0

### 4.1. Метаданные

- Версия **0.43.0**, 2026-11-15, лицензия MIT, 4587★, 178 открытых issue, активно (push 2026-12-02).
- Базовая поддержка SQLite **3.45.3+**; `bundled` = `libsqlite3-sys` **0.40.0** с SQLite **3.54.1**.
- `bundled` — не дефолт (осознанно: «generic libraries built around rusqlite should probably not enable it»).

### 4.2. `bundled` и C-компилятор

Из README:

> If you use the `bundled` … features, `libsqlite3-sys` will use the **cc** crate to compile SQLite …
> from source and link against that. This source is embedded in the `libsqlite3-sys` crate and is
> currently SQLite 3.54.1 (as of `rusqlite` 0.43.0 / `libsqlite3-sys` 0.40.0).

Значит:

- **C-компилятор обязателен**: MSVC build tools на Windows, gcc/clang на Linux. Это единственный
  крейт в списке, который требует тулчейн.
- `bundled` **компилирует SQLite из исходников** (амальгама `sqlite3.c`) при сборке — это заметная
  добавка к времени сборки (на чистой машине — десятки секунд; конкретные цифры не измерял, см.
  «Открытые вопросы»). Кэшируется в `target/`, при инкрементальной сборке не повторяется.
- Плюс `bundled`: не зависим от системного `libsqlite3` (на Windows его обычно нет), версия SQLite
  фиксирована и одинакова на обеих ОС → WAL и SQL-фичи ведут себя одинаково.
- Настройки сборки: `SQLITE_MAX_VARIABLE_NUMBER`, `SQLITE_MAX_EXPR_DEPTH`, `LIBSQLITE3_FLAGS`.

### 4.3. Основной API

```rust
use rusqlite::{Connection, Result};

let conn = Connection::open("library.db")?;   // pub fn open<P: AsRef<Path>>(path: P) -> Result<Connection>
```

WAL и прочие прагмы:

```rust
// journal_mode ВОЗВРАЩАЕТ строку ("wal"), поэтому pragma_update не подходит:
// в доках прямо сказано «Some pragmas will return the updated value which cannot be
// retrieved with this method».
let mode: String = conn.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;
assert_eq!(mode, "wal");

// либо вариант с чтением результата:
conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get::<_, String>(0))?;

conn.pragma_update(None, "synchronous", "NORMAL")?;  // значение не возвращается — ок
conn.pragma_update(None, "busy_timeout", 5000)?;
```

Чтение и транзакции:

```rust
let mut stmt = conn.prepare("SELECT id, title FROM tracks WHERE album_id = ?1")?;
let rows = stmt.query_map([album_id], |row| {
    Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
})?;
for row in rows { let (id, title) = row?; /* … */ }

let tx = conn.transaction()?;            // DEFERRED; rollback при Drop
tx.execute("INSERT INTO tracks (title) VALUES (?1)", [title])?;
tx.commit()?;
// есть transaction_with_behavior(TransactionBehavior::Immediate) для писателей
```

`Statement` нужно держать `mut` (`query_map(&mut self, …)`, возвращает `MappedRows<'_, F>` —
ленивый итератор, `stmt` занят, пока итератор жив).

### 4.4. Потокобезопасность

Проверено по auto traits на docs.rs:

- `impl Send for Connection`, **`impl !Sync for Connection`**.
- `OpenFlags` по умолчанию: «Disables the use of a per-connection mutex. Rusqlite enforces thread-safety
  at compile time, so additional locking is not needed and provides no benefit».

Отсюда правила:

1. `Connection` можно **переместить** в другой поток (`Send`), но нельзя использовать по `&` из двух потоков.
2. Вариант A — **соединение на поток** (лучше для плеера): UI-поток со своим `Connection` (библиотека/плейлисты),
   фоновый поток сканера — со своим; WAL позволяет одному писателю + нескольким читателям одновременно.
3. Вариант B — **`Mutex<Connection>`** в общем состоянии; проще, но сериализует вообще все запросы,
   включая долгие (импорт библиотеки) — UI будет ждать. Для «долгих» операций лучше отдельное соединение.
4. Транзакции (`Transaction`) заимствуют `&mut Connection`, поэтому на время транзакции соединение занято.
5. Включать `SQLITE_OPEN_FULL_MUTEX` не нужно (и крейт предупреждает, что это лишнее).

---

## 5. `lofty` 0.25.5

### 5.1. Метаданные

- Версия **0.25.5**, 2026-10-25, лицензия `MIT OR Apache-2.0`, MSRV 1.89, 378★, 30 issue, активно.
- Зависимости (crates.io): `byteorder`, `data-encoding`, `log`, `ogg_pager`, `paste`, `regex`,
  `lofty_attr`; опционально `flate2`, `serde`. **Ни одного `*-sys` → C-библиотеки не нужны.**
- Поддерживаемые форматы: MP3 (ID3v2/v1, APE, Lyrics3), FLAC, Ogg Vorbis/Opus/Speex, MP4/M4A (ilst),
  WAV (ID3v2/RIFF INFO), AIFF, APE, WavPack, MPC, AAC (ADTS), DSF.

### 5.2. Точный API чтения

Официальный `examples/tag_reader.rs` (ветка main) плюс проверенные страницы docs.rs:

```rust
use lofty::prelude::*;          // AudioFile, TaggedFileExt, Accessor, ItemKey, MergeTag, SplitTag, TagExt
use lofty::probe::Probe;
use lofty::picture::{Picture, PictureType};

let tagged_file = Probe::open(path)?.read()?;   // -> TaggedFile

let tag = match tagged_file.primary_tag() {
    Some(t) => t,
    None => tagged_file.first_tag().expect("no tags"),
};

let title  = tag.title();        // Option<Cow<'_, str>>
let artist = tag.artist();       // Option<Cow<'_, str>>
let album  = tag.album();        // Option<Cow<'_, str>>
let genre  = tag.genre();        // Option<Cow<'_, str>>
let track  = tag.track();        // Option<u32>
let disk   = tag.disk();         // Option<u32>
let comment= tag.comment();      // Option<Cow<'_, str>>
let date   = tag.date();         // Option<Timestamp>

let props    = tagged_file.properties();
let duration = props.duration();          // std::time::Duration
let bitrate  = props.audio_bitrate();     // Option<u32>
let sr       = props.sample_rate();       // Option<u32>
let channels = props.channels();          // Option<u8>
```

`Accessor` (трейт, 30 методов) даёт именно `title/artist/album/genre/track/track_total/disk/disk_total/
date/comment` + `set_*`/`remove_*`. **Метода `year()` в `Accessor` нет.** Год берётся так:

```rust
// 1) из специализированного ключа
let year_key: Option<&str> = tag.get_string(ItemKey::Year);       // Option<&str> (не Cow!)
// 2) из даты
let year: Option<u16> = tag.date().map(|d| d.year);               // Timestamp { pub year: u16, … }
```

`Timestamp` — `pub struct Timestamp { pub year: u16, pub month: Option<u8>, pub day: Option<u8>,
pub hour: Option<u8>, pub minute: Option<u8>, pub second: Option<u8> }`.

Обложка (front cover):

```rust
let tag = tagged_file.primary_tag().unwrap();
// Tag::pictures(&self) -> &[Picture]
if let Some(pic) = tag.pictures().iter().find(|p| p.pic_type() == PictureType::CoverFront)
    .or_else(|| tag.pictures().first())
{
    let bytes: &[u8] = pic.data();               // сырые байты JPEG/PNG
    let mime = pic.mime_type();                  // Option<&MimeType> (определяется по данным, immutable)
    let desc = pic.description();                // Option<&str>
    std::fs::write(cache_path, bytes)?;
}
// точечно по типу:
let front = tag.get_picture_type(PictureType::CoverFront);   // Option<&Picture>
// запись:
tag.set_picture(0, picture);  tag.push_picture(picture);  tag.remove_picture(0); // remove_picture паникует при OOB
```

`Picture::from_reader(&mut R) -> Result<Picture, PictureParseError>` — читает данные картинки
из файла; `Picture::unchecked(Vec<u8>).pic_type(...).mime_type(...).description(...).build()` —
когда байты уже провалидированы.

Текст песни (USLT / unsynchronized lyrics):

```rust
// ItemKey::Lyrics      — (возможно синхронизированные) lyrics
// ItemKey::UnsyncLyrics — гарантированно несинхронизированные
let lyrics: Option<&str> = tag.get_string(ItemKey::Lyrics)
    .or_else(|| tag.get_string(ItemKey::UnsyncLyrics));
```

**Важный нюанс из документации `ItemKey`:** для ID3v2 `ItemKey::Lyrics` **не поддерживается**
(«`Lyrics` is not supported in ID3v2, you must use `ItemKey::UnsyncLyrics`»), потому что ID3v2 —
единственный формат со стандартизованным способом хранения *синхронизированных* текстов.
То есть для MP3 USLT-тег читается как `ItemKey::UnsyncLyrics`. Для Vorbis Comments `LYRICS`
может содержать и синхронизированный текст — читать оба ключа и брать первый непустой.

### 5.3. Изменения API в 0.25 относительно старых версий

Что реально видно в 0.25.5:

- Модульная раскладка: `lofty::probe::Probe`, `lofty::prelude::*`, `lofty::picture::{Picture, PictureType}`,
  `lofty::tag::{Tag, ItemKey, Accessor, TagExt}`, `lofty::config::ParsingMode`, `lofty::file::{AudioFile, TaggedFileExt}`.
  Старый код с `lofty::Tag` в корне или `lofty::Picture` в корне нужно править на новые пути.
- `Probe::open(...).read()` возвращает `TaggedFile`; доступ к тегам — через трейт `TaggedFileExt`
  (`primary_tag()`, `first_tag()`, `tags()`), а к свойствам — `properties().duration()`.
- `ItemKey::Lyrics` vs `ItemKey::UnsyncLyrics` — разделение (см. выше); для ID3v2 нужен второй.
- MSRV 1.89.

Полный список ломающих изменений 0.24 → 0.25 я **не** сверял по CHANGELOG (см. «Открытые вопросы»);
выше перечислено только то, что подтверждается текущими доками и примером.

---

## 6. `image` 0.25.10

### 6.1. Метаданные

- Версия **0.25.10**, 2026-03-10, лицензия `MIT OR Apache-2.0`, MSRV 1.88, 5926★.
- `default = ["rayon", "default-formats"]`, где `default-formats = ["avif", "bmp", "dds", "exr", "ff",
  "gif", "hdr", "ico", "jpeg", "png", "pnm", "qoi", "tga", "tiff", "webp"]`.

### 6.2. API

```rust
// декодирование с автоопределением формата по содержимому
let img: image::DynamicImage = image::load_from_memory(&bytes)?;   // TGA не поддерживается

// ресайз
let a = img.resize(512, 512, image::imageops::FilterType::Lanczos3); // аспект сохраняется, вписать в рамку
let b = img.thumbnail(64, 64);          // быстрое уменьшение «вписать», целочисленный алгоритм
let c = img.thumbnail_exact(64, 64);    // без сохранения аспекта

// в RGBA (например, для tray_icon::Icon::from_rgba)
let rgba: Vec<u8> = img.to_rgba8().into_raw();
let (w, h) = (img.width(), img.height());

// кодирование в PNG
let mut out = std::io::Cursor::new(Vec::new());
img.write_to(&mut out, image::ImageFormat::Png)?;   // W: Write + Seek
let png_bytes = out.into_inner();
```

Точные сигнатуры (docs.rs): `load_from_memory(buffer: &[u8]) -> ImageResult<DynamicImage>`;
`resize(&self, nwidth: u32, nheight: u32, filter: FilterType) -> DynamicImage`;
`thumbnail(&self, nwidth: u32, nheight: u32) -> DynamicImage`;
`thumbnail_exact(&self, …) -> DynamicImage`;
`write_to<W: Write + Seek>(&self, w: W, format: ImageFormat) -> ImageResult<()>`.

Для обложек в UI обычно: `load_from_memory` → `thumbnail(512, 512)` → отдать байты в iced `image::Handle`
(или перекодировать в PNG, если нужен кэш на диске).

### 6.3. Раздувание дефолтных фич

Дефолт тянет **14 форматов + avif**. Для плеера (обложки: JPEG/PNG, максимум WebP) это лишние
`ravif`/`exr`/`tiff`/`image-webp`/`gif` и заметное время сборки. Правильно:

```toml
image = { version = "0.25.10", default-features = false, features = ["jpeg", "png"] }
# при желании: features = ["jpeg", "png", "webp", "rayon"]
```

- `rayon` — многопоточный ресайз; для UI-потока полезнее вынести декодирование в отдельный поток,
  чем включать rayon.
- `avif` через `ravif` — самый тяжёлый; фича `nasm` в нём требует NASM (ассемблер) в системе.
  Дефолт `nasm` не включает, но если он включён — это уже не «чистый Rust».
- C-библиотеки для jpeg/png не нужны: в 0.25 jpeg — чистый Rust (`zune-jpeg`), png — `png` crate.

---

## 7. Windows-специфика

### 7.1. Перечисление аудиовыходов через cpal 0.18

**Главное: `Device::name()` в cpal 0.18 больше нет.** В CHANGELOG 0.18.0 в разделе Removed:
«Removed deprecated `DeviceTrait::name()`». Трейт `DeviceTrait` теперь:

```rust
pub trait DeviceTrait: PartialEq + Eq + Hash + Debug + Display + Send + Sync {
    type SupportedInputConfigs;
    type SupportedOutputConfigs;
    type Stream: StreamTrait;

    fn description(&self) -> Result<DeviceDescription, Error>;
    fn id(&self) -> Result<DeviceId, Error>;
    fn supports_input(&self) -> bool;
    fn supports_output(&self) -> bool;
    fn supported_input_configs(&self) -> Result<…, Error>;
    fn supported_output_configs(&self) -> Result<…, Error>;
    fn default_input_config(&self) -> Result<SupportedStreamConfig, Error>;
    fn default_output_config(&self) -> Result<SupportedStreamConfig, Error>;
    fn build_output_stream<T, D, E>(&self, config: StreamConfig, data_callback: D,
                                    error_callback: E, timeout: Option<Duration>) -> Result<Self::Stream, Error>;
    // + raw-варианты, duplex
}
```

Человекочитаемое имя:

```rust
use cpal::traits::{DeviceTrait, HostTrait};

let host = cpal::default_host();
for device in host.output_devices()? {          // Result<OutputDevices<..>, Error>
    let name: String = device.description()?.name().to_string();  // DeviceDescription::name() -> &str
    // либо просто: device.to_string()  (Device: Display)
    let id = device.id()?;                      // DeviceId — стабильный идентификатор
}
```

- `HostTrait::output_devices(&self) -> Result<OutputDevices<Self::Devices>, Error>` — это
  `devices()?.filter(DeviceTrait::supports_output)`. Есть также `devices()`, `input_devices()`,
  `default_output_device() -> Option<Device>`, `device_by_id(&DeviceId) -> Option<Device>`.
- Как выглядят имена на Windows: WASAPI-бэкенд в 0.18 перешёл на **`FriendlyName`**:
  «WASAPI: `FriendlyName` is now preferred as device name over `DeviceDesc`». На практике это
  локализованные строки вида `Speakers (Realtek(R) Audio)`, `Headphones (2- USB Audio Device)`.
  Вывод: имя — только для UI, **для сохранения выбора устройства использовать `DeviceId`**, а не имя
  (имена локализованы и меняются при переподключении).
- `DeviceDescription` даёт ещё `manufacturer()`, `driver()`, `device_type()`, `interface_type()`,
  `direction()`, `address()`, `extended()` — можно строить красивые подписи.
- Linux: приоритет хостов по умолчанию — PipeWire > PulseAudio > ALSA; имена приходят от соответствующего
  сервера; для сборки нужны dev-пакеты (`libasound2-dev` для ALSA и т.п.).

### 7.2. Детект чужого fullscreen-окна на Windows

Крейт: `windows = "0.101.0"` (2026-11-30, Apache-2.0). Нужные фичи (имена сверены с зависимостями
`window-vibrancy` 0.8.1, которые используют те же модули):

```toml
[target.'cfg(windows)'.dependencies]
windows = { version = "0.101", features = [
  "Win32_Foundation",
  "Win32_UI_WindowsAndMessaging",
  "Win32_UI_Shell",
  "Win32_Graphics_Dwm",
  "Win32_Graphics_Gdi",
] }
```

Проверенные сигнатуры (windows-docs-rs):

```rust
pub unsafe fn GetForegroundWindow() -> HWND;
pub unsafe fn GetWindowRect(hwnd: HWND, lprect: *mut RECT) -> Result<()>;
pub unsafe fn GetWindowLongW(hwnd: HWND, nindex: WINDOW_LONG_PTR_INDEX) -> i32;
pub unsafe fn MonitorFromWindow(hwnd: HWND, dwflags: MONITOR_FROM_FLAGS) -> HMONITOR;
pub unsafe fn GetMonitorInfoW(hmonitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
pub unsafe fn DwmGetWindowAttribute(hwnd: HWND, dwattribute: DWMWINDOWATTRIBUTE,
                                    pvattribute: *mut c_void, cbattribute: u32) -> Result<()>;
pub const GWL_STYLE: WINDOW_LONG_PTR_INDEX;
pub const WS_POPUP: WINDOW_STYLE;
pub const WS_CAPTION: WINDOW_STYLE;
pub const DWMWA_EXTENDED_FRAME_BOUNDS: DWMWINDOWATTRIBUTE;
```

Последовательность вызовов:

```rust
use std::mem::size_of;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowLongW, GetWindowRect, GWL_STYLE, WS_CAPTION, WS_POPUP,
};

unsafe fn foreground_is_fullscreen(our_hwnd: HWND) -> bool {
    let hwnd = GetForegroundWindow();
    if hwnd.is_invalid() || hwnd == our_hwnd {
        return false;
    }

    // 1) реальные границы окна: DWM-рамка, а не «невидимые» бордеры GetWindowRect
    let mut rect = RECT::default();
    let dwm_ok = DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS,
        &mut rect as *mut _ as *mut _,
        size_of::<RECT>() as u32,
    ).is_ok();
    if !dwm_ok && GetWindowRect(hwnd, &mut rect).is_err() {
        return false;
    }

    // 2) монитор, на котором окно
    let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
    let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if !GetMonitorInfoW(hmon, &mut mi).as_bool() {
        return false;
    }

    // 3) покрывает ли окно монитор целиком
    let m = mi.rcMonitor;
    let covers = rect.left <= m.left && rect.top <= m.top
              && rect.right >= m.right && rect.bottom >= m.bottom;

    // 4) «безрамочность»: нет WS_CAPTION (у fullscreen-игр обычно WS_POPUP, без заголовка)
    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    let borderless = (style & WS_CAPTION.0) == 0;

    covers && borderless
}
```

Замечания:

- `WS_CAPTION.0` — потому что в `windows` это newtype; в `windows-sys` это просто `u32`.
- Сравнивать с `rcMonitor` (весь экран), а не с `rcWork` (рабочая область) — иначе окно,
  развёрнутое на весь экран поверх таскбара, не будет считаться fullscreen.
- Мультимонитор/DPI: приложение должно быть per-monitor DPI aware (в iced это уже так), иначе
  координаты придут в «виртуальных» пикселях и сравнение «покрывает монитор» сломается.
- Полезно проверять `DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, …)` — «призрачные» UWP-окна
  остаются в списке, но не видны.

**Более простой и надёжный путь — системный API вместо эвристик:**

```rust
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY,
    QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE,
};

pub unsafe fn os_reports_fullscreen() -> bool {
    match SHQueryUserNotificationState() {
        Ok(state) => state == QUNS_BUSY
                 || state == QUNS_RUNNING_D3D_FULL_SCREEN
                 || state == QUNS_PRESENTATION_MODE,
        Err(_) => false,
    }
}
```

`pub unsafe fn SHQueryUserNotificationState() -> Result<QUERY_USER_NOTIFICATION_STATE>` — официальный
Windows-способ узнать «занят ли пользователь» (игры/D3D-fullscreen/режим презентации/полноэкранное видео).
Это ровно то, что обычно нужно меню «не показывать уведомления поверх fullscreen». Рекомендую
комбинировать: `SHQueryUserNotificationState` как быстрый сигнал + пооконная проверка из 7.2 для
точности («какое именно окно» и «какой процесс» — для whitelist/blacklist).

### 7.3. Список процессов: `sysinfo` 0.40.5

- Версия **0.40.5**, 2026-11-30, MIT, 2769★, MSRV **1.95** (высокий — проверить CI-тулчейн!).
  Фича `multithread` (не по умолчанию) ускоряет опрос за счёт потоков.

**API изменился в 0.4x: многие функции теперь возвращают `Result`.**

```rust
use sysinfo::System;

let mut sys = System::new_all()?;                 // Result<System, Error> в 0.40!
// одноразовый список процессов сразу после new_all() уже заполнен

for (pid, proc_) in sys.processes() {             // &HashMap<Pid, Process>
    let name: String = proc_.name().to_string_lossy().into_owned();  // name() -> &OsStr
}

// поиск по имени (есть готовый итератор):
let needle = std::ffi::OsStr::new("cs2.exe");
for p in sys.processes_by_name(needle) { /* … */ }
```

Периодическое обновление (проверенный по примеру `examples/simple.rs` вызов):

```rust
sys.refresh_processes_specifics(
    sysinfo::ProcessesToUpdate::All,
    true,                                  // remove_dead_processes
    sysinfo::ProcessRefreshKind::everything(),
);                                         // -> usize (сколько обновлено)
// либо полностью: sys.refresh_all();
```

Стоимость: README прямо говорит, что `new_all()` выделяет память под все `Process` и что для узкой
задачи лучше `refresh_specifics(...)`, а также что `System` надо создавать **один раз** и переиспользовать
(часть метрик считается как diff). Никаких «мс на 100 процессов» в документации нет — нужен замер.

Практика для плеера: держать один `System` в фоновом потоке, опрашивать раз в 2–5 с (а не 60 раз в секунду),
сверять имена с whitelist/blacklist (`.exe` в нижнем регистре), и только по изменению «fullscreen-приложение
сменилось» будить UI. Проверка списка процессов не должна идти на UI-потоке.

---

## 8. Linux: детект fullscreen — X11 vs Wayland

### 8.1. X11 — реалистично

X11 даёт клиенту глобальное состояние окон. Канонический путь — EWMH-свойства на root-окне:

1. Прочитать `_NET_ACTIVE_WINDOW` (`WINDOW/32`) с root-окна — «The window ID of the currently active
   window or None if no window has the focus. This is a read-only property set by the Window Manager».
2. Для этого окна прочитать `_NET_WM_STATE` и проверить наличие атома `_NET_WM_STATE_FULLSCREEN`.
3. Fallback/уточнение: геометрия окна против геометрии монитора (RandR) или `_NET_WORKAREA`.

Крейт: **`x11rb` 0.14.0** (2026-07-16, Apache-2.0, 436★). Это низкоуровневые биндинги X11
(«X11 rust bindings… most code is automatically generated from an XML description of the protocol»),
EWMH-хелперов в нём нет — `_NET_*` читаются вручную через `intern_atom`/`get_property` из
`x11rb::protocol::xproto` (модуль `x11rb::properties` даёт утилиты для свойств). Чистый Rust,
системные библиотеки не нужны (xcb — только если включить соответствующий feature).

```rust
// иллюстративно; имена функций xproto стабильны, но код нужно собрать и прогнать
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, Window};

fn active_window(conn: &impl Connection, root: Window) -> Option<Window> {
    let atom = conn.intern_atom(false, b"_NET_ACTIVE_WINDOW").ok()?.reply().ok()?.atom;
    let prop = conn
        .get_property(false, root, atom, AtomEnum::WINDOW, 0, 1)
        .ok()?.reply().ok()?;
    prop.value32()?.next()
}
```

Практические условия: `XDG_SESSION_TYPE=x11` (или наличие `$DISPLAY` и работающий XWayland — но под
XWayland видно только X-клиентов, Wayland-окна не видны). Отдельное подключение к `$DISPLAY`
через x11rb из фонового потока — нормальная практика, оно не конфликтует с winit.

### 8.2. Wayland — «не поддерживается»

В core Wayland **нет** способа узнать состояние чужих окон: клиент видит только свои поверхности,
глобального списка окон и активного окна нет.

Единственный релевантный протокол — `wlr-foreign-toplevel-management` (внешний, не входит в Wayland
core). В его XML есть состояние `fullscreen` (`entry name="fullscreen" value="3" summary="the toplevel
is fullscreen" since="2"`), то есть теоретически получить это можно. Но:

- протокол реализуют не все композиторы (wlroots-семейство, KDE — да; GNOME/Mutter — нет, а GNOME —
  самый популярный DE);
- winit/iced его не используют и не выставляют;
- значит из iced получить его нельзя без прямой работы с `wayland-client` + `wl_display` winit'а.

**Что писать в UI:** на Wayland — «определение полноэкранного режима недоступно, укажите вручную»
(тумблер «не показывать уведомления в fullscreen»), а не молчаливый отказ. На X11 — работает.

---

## 9. `window-vibrancy` (актуальная версия — 0.8.1, не 0.7)

### 9.1. Метаданные

- Версия **0.8.1**, 2026-09-22, Apache-2.0, 1043★, 22 issue, активно (push 2026-11-28).
- Репозиторий: `tauri-apps/window-vibrancy` (crates.io `repository` = `tauri-apps/tauri-plugin-vibrancy`).
- Зависимости: `raw-window-handle ^0.6`, `winit ^0.30`, `tao ^0.34` (оба — **не** опциональные!),
  на Windows `windows-sys 0.60–0.61` с фичами `Win32_Graphics_Dwm`, `Win32_UI_WindowsAndMessaging`,
  `Win32_Graphics_Gdi`, `Win32_Foundation`, `Win32_System_*`.

### 9.2. Что делает

| Функция | Платформы | Примечание |
|---|---|---|
| `apply_blur(window, Some((18,18,18,125)))` / `clear_blur` | Windows 7 / 10 / 11 (22H1) | «Bad performance when resizing/dragging the window on Windows 11 build 22621+» |
| `apply_acrylic` / `clear_acrylic` | Windows 10/11 | «Bad performance … on Windows 10 v1903+ and Windows 11 build 22000» |
| `apply_mica(window, dark: Option<bool>)` / `clear_mica` | Windows 11 | — |
| `apply_vibrancy` / `clear_vibrancy` | macOS 10.10+ | — |
| `apply_liquid_glass` | macOS 26+ | — |
| Linux | **Unsupported** | «Blur and any vibrancy effects are controlled by the compositor» |

Сигнатуры: `pub fn apply_blur(window: impl HasWindowHandle, color: Option<Color>) -> Result<(), Error>`;
`pub fn apply_mica(window: impl HasWindowHandle, dark: Option<bool>) -> Result<(), Error>`.

### 9.3. Работает ли с iced

**Да, но с оговорками — вопреки распространённому мнению.** В iced 0.14 есть всё нужное:

- `pub trait iced::window::Window: HasWindowHandle + HasDisplayHandle {}` — маркерный трейт,
  реализован для всего, что даёт handle;
- `pub fn iced::window::run<T>(id: Id, f: impl FnOnce(&dyn Window) -> T + Send + 'static) -> Task<T>` —
  «Runs the given callback with a reference to the Window with the given Id»;
- `&dyn Window` реализует `HasWindowHandle` (blanket impl для `&T`), так что передаётся в `apply_*`.

```rust
// внутри iced::Application::update / Task
let _ = iced::window::run(window_id, |window| {
    #[cfg(target_os = "windows")]
    let _ = window_vibrancy::apply_mica(window, None);
});
```

Что обязательно: окно должно быть прозрачным (`iced::window::Settings { transparent: true, .. }`)
и фон в UI — прозрачным, иначе эффекта не видно (то же требование, что у Tauri-примера:
`html, body { background: transparent }`).

Оговорки, из-за которых я не советую делать это обязательным:

1. Зависимости крейта включают `winit 0.30` и `tao 0.34` **безусловно** — это лишние десяти-мегабайты
   и время сборки, плюс риск второй версии winit рядом с `iced_winit`.
2. Официально предупреждение о просадках производительности при ресайзе/перетаскивании на Windows 11
   22621+ (blur) и Windows 10 1903+/Win11 22000 (acrylic).
3. Linux не поддерживается вообще — значит нужен запасной вариант оформления, а значит два визуальных пути.
4. Нужен `raw-window-handle 0.6` в той же версии, что у iced; при мажорном апдейте iced это ломается.

**Вывод:** для v1 проще и стабильнее — **предварительно размытый фон-картинка** (готовый PNG,
сгенерированный из обложки: `image::thumbnail` → blur → сохранить/кэшировать) и обычное непрозрачное
окно. Это одинаково работает на Windows и Linux, без C-зависимостей, без просадок при ресайзе и без
привязки к версии winit. `window-vibrancy` — опциональный «premium»-режим для Windows, включаемый
флагом, с fallback на картинку.

---

## 10. Autostart (не требуется продуктом — только доступность)

`auto-launch` **0.6.0**, 2026-01-10, MIT, 137★, последний push 2026-09-17 — поддерживается.
Windows: записи в `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` (или `HKLM\…`, `WindowsEnableMode::Dynamic`
по умолчанию — система, при отказе доступа текущий пользователь) + чтение/сброс статуса из
`…\Explorer\StartupApproved\Run` (учёт «отключено в Task Manager»). Linux: `.desktop`-файл в
`~/.config/autostart/` (`LinuxLaunchMode::XdgAutostart`, дефолт) либо systemd user unit
(`LinuxLaunchMode::Systemd`, требует `systemctl`). API: `AutoLaunch::new(...)` / `AutoLaunchBuilder`,
`enable()`, `disable()`, `is_enabled()`.

---

## Открытые вопросы

1. **tray-icon + iced на Windows — нет официального примера.** Issue #252 «Example of how to use with
   Iced» открыт. Нужен спайк: создание через `iced::window::run`, хранение в `thread_local!`,
   опрос `TrayIconEvent::receiver()`/`MenuEvent::receiver()` из subscription. Проверить:
   (а) реально ли `TrayIcon` приходит в `Drop` на главном потоке; (б) не теряются ли события,
   пока iced не опрашивает канал; (в) не мешает ли `Enter/Move/Leave`-поток событий (на Windows это
   таймер каждые 15 мс) производительности.
2. **`TrayIcon`: `Send`/`Sync`?** Я не сверял auto traits для `TrayIcon` на docs.rs. Косвенно он
   `!Send` (содержит `Box<dyn ContextMenu>`, а `Menu`/`MenuItem` — `!Send + !Sync`). От этого зависит
   выбор `thread_local!` vs `static Mutex<Option<TrayIcon>>` — проверить компиляцией.
3. **KSNI-бэкенд и обновление меню.** Для `ksni` включён `muda-snapshot` (thread-safe snapshot меню).
   Не проверено, доезжает ли `MenuItem::set_text` до DBusMenu автоматически (нужен ли явный
   «refresh snapshot»). Если нет — придётся пересобирать меню, что на Linux дороже.
4. **GNOME и трей.** Оба бэкенда (AppIndicator и KSNI) на GNOME требуют расширения
   «AppIndicator and KStatusNotifierItem Support». Нужно проверить вживую на GNOME 45+/Ubuntu 24.04:
   видна ли иконка без расширения и что показывает `ksni` (в доке crate про GNOME ничего нет).
5. **notify-rust без notification daemon.** Явного утверждения в доках нет; что именно вернёт
   `show()` в сессии без `org.freedesktop.Notifications` (Err какого варианта) — проверить
   в голом X/WM и в WSL.
6. **sysinfo: точная стоимость.** Нужен замер `new_all()` и `refresh_processes_specifics(All, …)`
   на реальной машине с ~300 процессами (README даёт только качественные советы). Плюс MSRV **1.95**
   — проверить, что CI и разработчики на нём.
7. **rusqlite `bundled`: время сборки.** Не измерял; нужен замер с холодным `target/` на Windows (MSVC)
   и Linux, чтобы понять вклад в общий build time.
8. **`windows` crate: две версии.** cpal 0.18.2 фиксирует `windows`/`windows-core` на **0.62**,
   а предлагаемый `windows` — **0.101.0**. Значит в дереве будут две копии (или стоит взять
   `windows-sys 0.61` как у `window-vibrancy`). Проверить `cargo tree -d` и выбрать один путь.
9. **`GetWindowLongW`/стили.** Проверено, что функции/константы существуют с указанными сигнатурами;
   сама эвристика «`covers && borderless`» требует тестов на: multi-monitor, окно на весь экран
   с таскбаром, игры в borderless-windowed, видео в браузере (F11), UWP-приложения.
10. **cpal: имя устройства.** `FriendlyName` как имя подтверждено CHANGELOG'ом, но конкретный вид
    строк на Win10/Win11 (локализация, суффиксы) не проверял — снять дамп `description()` на живой машине.
11. **`DeviceId` как стабильный ключ.** В 0.18 обещано «stable across program runs, device disconnections,
    and system reboots where possible» — проверить на USB-наушниках (переподключение, смена порта).
12. **Wayland.** Какие композиторы реально отдают `wlr-foreign-toplevel-management` (KDE? wlroots-базированные?)
    и как это получить из iced без форка `iced_winit` — не проверялось. Пока считаем «не поддерживается».
13. **lofty 0.25 breaking changes.** Полный CHANGELOG 0.25 я не сверял; перечислены только изменения,
    видимые в текущих доках/примерах (`lofty::probe`, `lofty::prelude`, `ItemKey::Lyrics` vs `UnsyncLyrics`).
    Перед миграцией с 0.21/0.22 — прочитать CHANGELOG репозитория.
14. **iced 0.14 + `window-vibrancy` 0.8.1.** Собранная цепочка `iced::window::run` → `apply_mica`
    не проверялась; возможен конфликт версий `raw-window-handle`/`winit` (у vibrancy — winit 0.30 и tao 0.34).
    Нужен спайк на 30 минут.

---

## Источники

Все URL ниже были фактически загружены при подготовке этого документа.

### tray-icon / muda
- https://docs.rs/tray-icon/0.27.0/tray_icon/
- https://docs.rs/tray-icon/0.27.0/tray_icon/struct.TrayIconBuilder.html
- https://docs.rs/tray-icon/0.27.0/tray_icon/enum.TrayIconEvent.html
- https://docs.rs/tray-icon/0.27.0/tray_icon/struct.Icon.html
- https://docs.rs/tray-icon/0.27.0/tray_icon/type.TrayIconEventReceiver.html
- https://docs.rs/tray-icon/0.27.0/tray_icon/menu/struct.MenuEvent.html
- https://crates.io/api/v1/crates/tray-icon
- https://crates.io/api/v1/crates?q=tray-icon&per_page=1
- https://api.github.com/repos/tauri-apps/tray-icon
- https://api.github.com/repos/tauri-apps/tray-icon/tags
- https://api.github.com/repos/tauri-apps/tray-icon/contents/examples
- https://raw.githubusercontent.com/tauri-apps/tray-icon/dev/examples/winit.rs
- https://raw.githubusercontent.com/tauri-apps/tray-icon/dev/examples/tao.rs
- https://raw.githubusercontent.com/tauri-apps/tray-icon/tray-icon-v0.27.0/src/platform_impl/windows/mod.rs
- https://api.github.com/repos/tauri-apps/tray-icon/issues/252
- https://api.github.com/repos/tauri-apps/tray-icon/issues/358
- https://api.github.com/repos/tauri-apps/tray-icon/issues/358/comments
- https://docs.rs/muda/0.22.0/muda/struct.MenuItem.html
- https://docs.rs/muda/0.22.0/muda/struct.Menu.html
- https://api.github.com/repos/tauri-apps/muda/releases/latest

### single-instance / IPC
- https://crates.io/api/v1/crates/single-instance/0.3.3
- https://index.crates.io/si/ng/single-instance
- https://raw.githubusercontent.com/WLBF/single-instance/master/src/lib.rs
- https://docs.rs/single-instance/0.3.3/single_instance/
- https://crates.io/api/v1/crates?q=single-instance&per_page=20
- https://crates.io/api/v1/crates?q=interprocess&per_page=1

### notify-rust
- https://crates.io/api/v1/crates/notify-rust/4.19.0
- https://crates.io/api/v1/crates?q=notify-rust&per_page=1
- https://raw.githubusercontent.com/hoodie/notify-rust/main/README.md
- https://docs.rs/notify-rust/4.19.0/notify_rust/index.html
- https://docs.rs/notify-rust/4.19.0/notify_rust/struct.Notification.html

### rusqlite
- https://crates.io/api/v1/crates?q=rusqlite&per_page=1
- https://raw.githubusercontent.com/rusqlite/rusqlite/master/README.md
- https://docs.rs/rusqlite/0.43.0/rusqlite/struct.Connection.html
- https://docs.rs/rusqlite/0.43.0/rusqlite/struct.Statement.html

### lofty
- https://crates.io/api/v1/crates?q=lofty&per_page=1
- https://crates.io/api/v1/crates/lofty/0.25.5/dependencies
- https://raw.githubusercontent.com/Serial-ATA/lofty-rs/main/README.md
- https://raw.githubusercontent.com/Serial-ATA/lofty-rs/main/examples/tag_reader.rs
- https://docs.rs/lofty/0.25.5/lofty/prelude/index.html
- https://docs.rs/lofty/0.25.5/lofty/tag/trait.Accessor.html
- https://docs.rs/lofty/0.25.5/lofty/tag/struct.Tag.html
- https://docs.rs/lofty/0.25.5/lofty/tag/enum.ItemKey.html
- https://docs.rs/lofty/0.25.5/lofty/tag/items/timestamp/struct.Timestamp.html
- https://docs.rs/lofty/0.25.5/lofty/picture/struct.Picture.html

### image
- https://crates.io/api/v1/crates/image/0.25.10
- https://crates.io/api/v1/crates?q=image&per_page=1
- https://docs.rs/image/0.25.10/image/fn.load_from_memory.html
- https://docs.rs/image/0.25.10/image/enum.DynamicImage.html

### cpal
- https://crates.io/api/v1/crates?q=cpal&per_page=1
- https://raw.githubusercontent.com/RustAudio/cpal/master/CHANGELOG.md
- https://raw.githubusercontent.com/RustAudio/cpal/master/src/traits.rs
- https://docs.rs/cpal/0.18.2/cpal/traits/trait.DeviceTrait.html
- https://docs.rs/cpal/0.18.2/cpal/device_description/struct.DeviceDescription.html

### windows / Win32
- https://crates.io/api/v1/crates?q=windows&per_page=1
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/WindowsAndMessaging/fn.GetForegroundWindow.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/WindowsAndMessaging/fn.GetWindowRect.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/WindowsAndMessaging/fn.GetWindowLongW.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/WindowsAndMessaging/constant.GWL_STYLE.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/WindowsAndMessaging/constant.WS_POPUP.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/WindowsAndMessaging/constant.WS_CAPTION.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/Graphics/Gdi/fn.MonitorFromWindow.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/Graphics/Gdi/fn.GetMonitorInfoW.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/Graphics/Dwm/fn.DwmGetWindowAttribute.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/Graphics/Dwm/constant.DWMWA_EXTENDED_FRAME_BOUNDS.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/Graphics/Dwm/constant.DWMWA_CLOAKED.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/Shell/fn.SHQueryUserNotificationState.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/Shell/constant.QUNS_BUSY.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/Shell/constant.QUNS_RUNNING_D3D_FULL_SCREEN.html
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/Shell/constant.QUNS_PRESENTATION_MODE.html

### sysinfo
- https://crates.io/api/v1/crates?q=sysinfo&per_page=1
- https://raw.githubusercontent.com/GuillaumeGomez/sysinfo/master/README.md
- https://raw.githubusercontent.com/GuillaumeGomez/sysinfo/master/examples/simple.rs

### Linux / EWMH / Wayland
- https://specifications.freedesktop.org/wm-spec/latest/ar01s03.html
- https://specifications.freedesktop.org/wm-spec/latest/ar01s05.html
- https://specifications.freedesktop.org/wm-spec/latest/ar01s09.html
- https://crates.io/api/v1/crates?q=x11rb&per_page=1
- https://docs.rs/x11rb/0.14.0/x11rb/index.html
- https://raw.githubusercontent.com/swaywm/wlr-protocols/master/unstable/wlr-foreign-toplevel-management-unstable-v1.xml

### window-vibrancy / iced
- https://crates.io/api/v1/crates?q=window-vibrancy&per_page=1
- https://crates.io/api/v1/crates/window-vibrancy/0.8.1/dependencies
- https://raw.githubusercontent.com/tauri-apps/tauri-plugin-vibrancy/dev/README.md
- https://docs.rs/window-vibrancy/0.8.1/window_vibrancy/fn.apply_blur.html
- https://docs.rs/window-vibrancy/0.8.1/window_vibrancy/fn.apply_mica.html
- https://crates.io/api/v1/crates?q=iced&per_page=1
- https://crates.io/api/v1/crates/iced/0.14.0/dependencies
- https://docs.rs/iced/0.14.0/iced/window/index.html
- https://docs.rs/iced/0.14.0/iced/window/trait.Window.html
- https://docs.rs/iced/0.14.0/iced/window/fn.run.html
- https://docs.rs/iced/0.14.0/iced/all.html

### auto-launch
- https://crates.io/api/v1/crates?q=auto-launch&per_page=1
- https://raw.githubusercontent.com/zzzgydi/auto-launch/main/README.md

### Метаданные репозиториев (звёзды/последний push/лицензия)
- https://api.github.com/repos/tauri-apps/tray-icon
- https://api.github.com/repos/rusqlite/rusqlite
- https://api.github.com/repos/Serial-ATA/lofty-rs
- https://api.github.com/repos/image-rs/image
- https://api.github.com/repos/RustAudio/cpal
- https://api.github.com/repos/GuillaumeGomez/sysinfo
- https://api.github.com/repos/hoodie/notify-rust
- https://api.github.com/repos/tauri-apps/tauri-plugin-vibrancy
- https://api.github.com/repos/zzzgydi/auto-launch
- https://api.github.com/repos/WLBF/single-instance
- https://api.github.com/repos/psychon/x11rb
- https://api.github.com/repos/kotauskas/interprocess
- https://api.github.com/repos/microsoft/windows-rs
- https://api.github.com/repos/iced-rs/iced
