# iced 0.14.0 — проверенный API

Речь идёт именно о **iced 0.14.0** (релиз 2025-12-07). Всё ниже сверено с docs.rs для 0.14.0 и с исходниками git-тега `0.14.0` (commit `3997291f318a8bc06fa522f5579836fb3feb94df`), склонированного с GitHub. Если API в документации отсутствует, это отдельно отмечено.

Главный практический вывод для музыкального плеера: **для прозрачного окна и кастомного фрейма берите `wgpu`**. Связка `tiny-skia` + прозрачность в 0.14.0 не работает из-за `softbuffer` (подробности в §5).

---

## 1. `iced::daemon`

### 1.1. Сигнатура `iced::daemon::daemon(...)`

Источник: [docs.rs/iced/0.14.0/iced/daemon/fn.daemon.html](https://docs.rs/iced/0.14.0/iced/daemon/fn.daemon.html), исходник: [src/daemon.rs#L27-L114](https://github.com/iced-rs/iced/blob/0.14.0/src/daemon.rs#L27-L114).

```rust
pub fn daemon<State, Message, Theme, Renderer>(
    boot: impl BootFn<State, Message>,
    update: impl UpdateFn<State, Message>,
    view: impl for<'a> ViewFn<'a, State, Message, Theme, Renderer>,
) -> Daemon<impl Program<State = State, Message = Message, Theme = Theme>>
where
    State: 'static,
    Message: Send + 'static,
    Theme: Base,
    Renderer: Renderer,
```

`BootFn` и `UpdateFn` определены в `iced::application` (переиспользуются daemon-ом), [src/application.rs#L535-L601](https://github.com/iced-rs/iced/blob/0.14.0/src/application.rs#L535-L601):

```rust
pub trait BootFn<State, Message> {
    fn boot(&self) -> (State, Task<Message>);
}

pub trait UpdateFn<State, Message> {
    fn update(&self, state: &mut State, message: Message) -> Task<Message>;
}
```

На практике `boot` — это `Fn() -> (State, Task<Message>)` (либо `Fn() -> State`, потому что `State: IntoBoot`).

### 1.2. `TitleFn`, `ViewFn`, `ThemeFn`

Источники: [TitleFn](https://docs.rs/iced/0.14.0/iced/daemon/trait.TitleFn.html), [ViewFn](https://docs.rs/iced/0.14.0/iced/daemon/trait.ViewFn.html), [ThemeFn](https://docs.rs/iced/0.14.0/iced/daemon/trait.ThemeFn.html); исходник [src/daemon.rs#L369-L448](https://github.com/iced-rs/iced/blob/0.14.0/src/daemon.rs#L369-L448).

```rust
pub trait TitleFn<State> {
    fn title(&self, state: &State, window: Id) -> String;
}

pub trait ViewFn<'a, State, Message, Theme, Renderer> {
    fn view(
        &self,
        state: &'a State,
        window: Id,
    ) -> Element<'a, Message, Theme, Renderer>;
}

pub trait ThemeFn<State, Theme> {
    fn theme(&self, state: &State, window: Id) -> Option<Theme>;
}
```

Ключевое: **во все три функции передаётся `window::Id`**. Реализации:

- `TitleFn` реализован для `&'static str` и для любого `Fn(&State, Id) -> String`;
- `ViewFn` реализован для любого `Fn(&State, Id) -> Widget`, где `Widget: Into<Element<...>>`;
- `ThemeFn` реализован для самого `Theme` и для `Fn(&State, Id) -> impl Into<Option<Theme>>`. `None` означает «взять тему, подходящую системной цветовой схеме».

### 1.3. Как разделяется состояние между окнами

Состояние (`State`) у daemon **одно на весь процесс**. Окна не получают по своему состоянию: `view`, `title`, `theme` и `scale_factor` получают `&State` плюс `window::Id`, и уже внутри вы решаете, что показать для конкретного окна.

Это видно из сигнатур выше и из официального примера `multi_window`: там `struct Example { windows: BTreeMap<window::Id, Window> }` — одно общее состояние, внутри которого лежит отображение `Id -> Window`. `window::Id` — `Copy + Eq + Hash + Ord` ([core/src/window/id.rs#L8](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/id.rs#L8)), поэтому его можно класть в `BTreeMap`/`HashMap` и передавать в сообщениях.

У `Daemon` есть также `.scale_factor(|state, id| f32)`, `.title(...)`, `.theme(...)`, `.style(...)`, `.subscription(...)` — всё это методы builder-а ([docs.rs/iced/0.14.0/iced/daemon/struct.Daemon.html](https://docs.rs/iced/0.14.0/iced/daemon/struct.Daemon.html)).

### 1.4. `Daemon::run(...)`

```rust
pub fn run(self) -> Result
where
    Self: 'static,
    P::Message: message::MaybeDebug + message::MaybeClone,
```

Возвращает `iced::Result`, то есть `std::result::Result<(), iced::Error>` ([type.Result.html](https://docs.rs/iced/0.14.0/iced/type.Result.html), [struct.Daemon.html#method.run](https://docs.rs/iced/0.14.0/iced/daemon/struct.Daemon.html#method.run)).

### 1.5. Важное поведение daemon

Из документации `daemon` ([fn.daemon.html](https://docs.rs/iced/0.14.0/iced/daemon/fn.daemon.html)):

- daemon **не открывает окно сам** — он запускается «молча» и ждёт, пока `update` вернёт `Task` из `window::open`;
- daemon **не завершается**, когда закрыты все окна. Чтобы завершить процесс, нужно вернуть `iced::exit()` или прервать процесс извне.

Это подтверждается и исходником: `impl Program for Daemon` возвращает `fn window(&self) -> Option<window::Settings> { None }` ([src/daemon.rs#L310](https://github.com/iced-rs/iced/blob/0.14.0/src/daemon.rs#L310)).

### 1.6. Официальный пример

**Каталога `examples/daemon` в теге 0.14.0 нет.** В [списке examples](https://github.com/iced-rs/iced/tree/0.14.0/examples) есть `multi_window`, `exit`, `events` и т.д., но не `daemon`. Единственный официальный пример, построенный на `iced::daemon`, — **`examples/multi_window`** ([examples/multi_window/src/main.rs](https://github.com/iced-rs/iced/blob/0.14.0/examples/multi_window/src/main.rs)). Он же является самым близким к «минимальному рабочему daemon» из официальных примеров, хотя и не маленький.

Ниже — полный код этого примера, скопированный без изменений:

```rust
use iced::widget::{
    button, center, center_x, column, container, operation, scrollable, space,
    text, text_input,
};
use iced::window;
use iced::{
    Center, Element, Fill, Function, Subscription, Task, Theme, Vector,
};

use std::collections::BTreeMap;

fn main() -> iced::Result {
    iced::daemon(Example::new, Example::update, Example::view)
        .subscription(Example::subscription)
        .title(Example::title)
        .theme(Example::theme)
        .scale_factor(Example::scale_factor)
        .run()
}

struct Example {
    windows: BTreeMap<window::Id, Window>,
}

#[derive(Debug)]
struct Window {
    title: String,
    scale_input: String,
    current_scale: f32,
    theme: Theme,
}

#[derive(Debug, Clone)]
enum Message {
    OpenWindow,
    WindowOpened(window::Id),
    WindowClosed(window::Id),
    ScaleInputChanged(window::Id, String),
    ScaleChanged(window::Id, String),
    TitleChanged(window::Id, String),
}

impl Example {
    fn new() -> (Self, Task<Message>) {
        let (_, open) = window::open(window::Settings::default());

        (
            Self {
                windows: BTreeMap::new(),
            },
            open.map(Message::WindowOpened),
        )
    }

    fn title(&self, window: window::Id) -> String {
        self.windows
            .get(&window)
            .map(|window| window.title.clone())
            .unwrap_or_default()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenWindow => {
                let Some(last_window) = self.windows.keys().last() else {
                    return Task::none();
                };

                window::position(*last_window)
                    .then(|last_position| {
                        let position = last_position.map_or(
                            window::Position::Default,
                            |last_position| {
                                window::Position::Specific(
                                    last_position + Vector::new(20.0, 20.0),
                                )
                            },
                        );

                        let (_, open) = window::open(window::Settings {
                            position,
                            ..window::Settings::default()
                        });

                        open
                    })
                    .map(Message::WindowOpened)
            }
            Message::WindowOpened(id) => {
                let window = Window::new(self.windows.len() + 1);
                let focus_input = operation::focus(format!("input-{id}"));

                self.windows.insert(id, window);

                focus_input
            }
            Message::WindowClosed(id) => {
                self.windows.remove(&id);

                if self.windows.is_empty() {
                    iced::exit()
                } else {
                    Task::none()
                }
            }
            Message::ScaleInputChanged(id, scale) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.scale_input = scale;
                }

                Task::none()
            }
            Message::ScaleChanged(id, scale) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.current_scale = scale
                        .parse()
                        .unwrap_or(window.current_scale)
                        .clamp(0.5, 5.0);
                }

                Task::none()
            }
            Message::TitleChanged(id, title) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.title = title;
                }

                Task::none()
            }
        }
    }

    fn view(&self, window_id: window::Id) -> Element<'_, Message> {
        if let Some(window) = self.windows.get(&window_id) {
            center(window.view(window_id)).into()
        } else {
            space().into()
        }
    }

    fn theme(&self, window: window::Id) -> Option<Theme> {
        Some(self.windows.get(&window)?.theme.clone())
    }

    fn scale_factor(&self, window: window::Id) -> f32 {
        self.windows
            .get(&window)
            .map(|window| window.current_scale)
            .unwrap_or(1.0)
    }

    fn subscription(&self) -> Subscription<Message> {
        window::close_events().map(Message::WindowClosed)
    }
}

impl Window {
    fn new(count: usize) -> Self {
        Self {
            title: format!("Window_{count}"),
            scale_input: "1.0".to_string(),
            current_scale: 1.0,
            theme: Theme::ALL[count % Theme::ALL.len()].clone(),
        }
    }

    fn view(&self, id: window::Id) -> Element<'_, Message> {
        let scale_input = column![
            text("Window scale factor:"),
            text_input("Window Scale", &self.scale_input)
                .on_input(Message::ScaleInputChanged.with(id))
                .on_submit(Message::ScaleChanged(
                    id,
                    self.scale_input.to_string()
                ))
        ];

        let title_input = column![
            text("Window title:"),
            text_input("Window Title", &self.title)
                .on_input(Message::TitleChanged.with(id))
                .id(format!("input-{id}"))
        ];

        let new_window_button =
            button(text("New Window")).on_press(Message::OpenWindow);

        let content = column![scale_input, title_input, new_window_button]
            .spacing(50)
            .width(Fill)
            .align_x(Center)
            .width(200);

        container(scrollable(center_x(content))).padding(10).into()
    }
}
```

### 1.7. Минимальный скелет daemon (собран из API, не из примера)

В официальных примерах 0.14.0 такого файла нет; это минимальный вариант, который открывает одно окно при старте:

```rust
use iced::widget::text;
use iced::window;
use iced::{Element, Task};

fn main() -> iced::Result {
    iced::daemon(boot, update, view)
        .title("Music Player")
        .theme(|_, _| iced::Theme::Dark)
        .run()
}

#[derive(Default)]
struct State;

#[derive(Debug, Clone)]
enum Message {
    Opened(window::Id),
}

fn boot() -> (State, Task<Message>) {
    let (_, open) = window::open(window::Settings::default());
    (State, open.map(Message::Opened))
}

fn update(_state: &mut State, _message: Message) -> Task<Message> {
    Task::none()
}

fn view(_state: &State, _window: window::Id) -> Element<'_, Message> {
    text("Hello, daemon!").into()
}
```

---

## 2. Открыть/закрыть окно в рантайме и потом выйти

### 2.1. Открыть окно

```rust
pub fn open(settings: Settings) -> (Id, Task<Id>)
```

Источник: [runtime/src/window.rs#L272-L281](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/window.rs#L272-L281), docs: [window/fn.open.html](https://docs.rs/iced/0.14.0/iced/window/fn.open.html).

`Id` известен сразу (создаётся через `Id::unique()`), а `Task<Id>` завершается, когда окно фактически открыто. Типичное использование:

```rust
let (_, open) = window::open(window::Settings::default());
open.map(Message::WindowOpened)
```

Если нужно открыть несколько окон за один `update`:

```rust
let (_, a) = window::open(settings_a);
let (_, b) = window::open(settings_b);

Task::batch([
    a.map(Message::WindowOpened),
    b.map(Message::WindowOpened),
])
```

`Task::batch(tasks: impl IntoIterator<Item = Self>) -> Self` ([runtime/src/task.rs#L90](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/task.rs#L90)).

### 2.2. Закрыть одно окно, не завершая процесс

```rust
pub fn close<T>(id: Id) -> Task<T>
```

Источник: [runtime/src/window.rs#L283-L286](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/window.rs#L283-L286), docs: [window/fn.close.html](https://docs.rs/iced/0.14.0/iced/window/fn.close.html).

Это и есть «уничтожить окно»: `Task` можно вернуть из `update`. Для daemon закрытие последнего окна **не** завершает процесс (см. §1.5), поэтому после `window::close(id)` процесс продолжает жить.

Если окно закрывается пользователем (крестик), по умолчанию оно закрывается само (`Settings::exit_on_close_request == true`). Чтобы выполнить свою логику до закрытия, поставьте `exit_on_close_request: false` и сами вызовите `window::close(id)`; при этом подписка `window::close_events()` придёт с `Id` ([docs Settings](https://docs.rs/iced/0.14.0/iced/window/struct.Settings.html#structfield.exit_on_close_request), [window/fn.close_events.html](https://docs.rs/iced/0.14.0/iced/window/fn.close_events.html)).

### 2.3. Выйти из программы полностью

```rust
pub fn exit<T>() -> Task<T>
```

`iced::exit()` создаёт `Task`, который закрывает окна и завершает runtime ([fn.exit.html](https://docs.rs/iced/0.14.0/iced/fn.exit.html), исходник [runtime/src/lib.rs#L124](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/lib.rs#L124)).

Именно так делает официальный `multi_window`: когда `windows` опустел, `update` возвращает `iced::exit()`.

Итого по вопросу: **`window::open`**, **`window::close`**, **`iced::exit`**, а `Task::batch` — только для объединения нескольких `Task` в один. Отдельного `iced::window::open`-сообщения нет; `iced::window::open(...)` — это функция, возвращающая `(Id, Task<Id>)`.

---

## 3. `iced::window::Settings` в 0.14

Определение: [docs.rs/iced/0.14.0/iced/window/struct.Settings.html](https://docs.rs/iced/0.14.0/iced/window/struct.Settings.html), исходник [core/src/window/settings.rs#L34-L100](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/settings.rs#L34-L100).

Поля (17 штук):

| Поле | Тип | Default | Смысл |
|---|---|---|---|
| `size` | `Size` | `1024x768` | начальный логический размер |
| `maximized` | `bool` | `false` | стартовать развёрнутым (добавлено в 0.14) |
| `fullscreen` | `bool` | `false` | стартовать в полноэкранном режиме (добавлено в 0.14) |
| `position` | `window::Position` | `Position::Default` | `Default` / `Centered` / `Specific(Point)` / `SpecificWith(fn(Size, Size) -> Point)` |
| `min_size` | `Option<Size>` | `None` | минимальный размер |
| `max_size` | `Option<Size>` | `None` | максимальный размер |
| `visible` | `bool` | `true` | показывать ли окно |
| `resizable` | `bool` | `true` | можно ли менять размер |
| `closeable` | `bool` | `true` | показывать ли кнопку закрытия в заголовке (0.14) |
| `minimizable` | `bool` | `true` | показывать ли кнопку минимизации в заголовке (0.14) |
| `decorations` | `bool` | `true` | рамка/титлбар ОС |
| `transparent` | `bool` | `false` | прозрачное окно |
| `blur` | `bool` | `false` | размытый фон (только macOS/Linux; требует `transparent`) |
| `level` | `window::Level` | `Normal` | `Normal` / `AlwaysOnTop` / `AlwaysOnBottom` |
| `icon` | `Option<Icon>` | `None` | иконка |
| `platform_specific` | `PlatformSpecific` | default | Windows: `drag_and_drop`, `skip_taskbar`, `undecorated_shadow`, `corner_preference` |
| `exit_on_close_request` | `bool` | `true` | закрывать окно по запросу ОС автоматически |

`window::Settings` **не содержит** `vsync`. В 0.14.0 `vsync` находится в глобальном `iced::Settings` ([core/src/settings.rs#L42](https://github.com/iced-rs/iced/blob/0.14.0/core/src/settings.rs#L42)), хотя в CHANGELOG 0.14.0 строка «`vsync` field to `window::Settings`» присутствует. Это расхождение CHANGELOG и финального API; в коде `window::Settings` поля нет.

### 3.1. Как задать настройки для каждого окна в daemon

У `Daemon` нет метода «настройки окна по умолчанию»: `Program::window()` для daemon возвращает `None`. Каждое окно настраивается в момент открытия:

```rust
use iced::{window, Size};

fn update(&mut self, message: Message) -> Task<Message> {
    match message {
        Message::NewPlayerWindow => {
            let (id, open) = window::open(window::Settings {
                size: Size::new(420.0, 160.0),
                position: window::Position::Centered,
                min_size: Some(Size::new(360.0, 120.0)),
                maximized: false,
                resizable: true,
                decorations: false,
                transparent: true,
                level: window::Level::AlwaysOnTop,
                ..window::Settings::default()
            });

            self.windows.insert(id, Window::default());

            open.map(Message::WindowOpened)
        }
        // ...
        _ => Task::none(),
    }
}
```

Для прозрачности одного `transparent: true` мало: нужно ещё вернуть прозрачный цвет фона через `.style(...)` у `Daemon`/`Application`:

```rust
.style(|_, _| iced::theme::Style {
    background_color: iced::Color::TRANSPARENT,
    text_color: iced::Color::WHITE,
})
```

Это прямо описано в документации поля `blur` ([Settings.html](https://docs.rs/iced/0.14.0/iced/window/struct.Settings.html)) и подтверждено примером из issue #2917.

---

## 4. Кастомный фрейм окна

### 4.1. Функции `window::*`

Все они возвращают `Task<T>` и вызываются из `update` (это не «сообщения», а конструкторы задач). Источник: [runtime/src/window.rs#L298-L407](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/window.rs#L298-L407); docs: [модуль window](https://docs.rs/iced/0.14.0/iced/window/index.html).

```rust
pub fn drag<T>(id: Id) -> Task<T>
pub fn drag_resize<T>(id: Id, direction: Direction) -> Task<T>
pub fn resize<T>(id: Id, new_size: Size) -> Task<T>
pub fn maximize<T>(id: Id, maximized: bool) -> Task<T>
pub fn minimize<T>(id: Id, minimized: bool) -> Task<T>
pub fn toggle_maximize<T>(id: Id) -> Task<T>
pub fn close<T>(id: Id) -> Task<T>
pub fn set_resizable<T>(id: Id, resizable: bool) -> Task<T>
pub fn toggle_decorations<T>(id: Id) -> Task<T>
pub fn move_to<T>(id: Id, position: Point) -> Task<T>
pub fn set_level<T>(id: Id, level: Level) -> Task<T>
```

`window::start_drag` **не существует**. Есть `drag` и `drag_resize`. `drag_resize` появился в 0.14 (в 0.13 его не было — проверено по исходнику тега `0.13.0`).

`window::Direction` ([core/src/window/direction.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/direction.rs)):

```rust
pub enum Direction {
    North, South, East, West,
    NorthEast, NorthWest, SouthEast, SouthWest,
}
```

### 4.2. `iced::mouse::Interaction`

Полный список вариантов в 0.14.0 ([core/src/mouse/interaction.rs#L4](https://github.com/iced-rs/iced/blob/0.14.0/core/src/mouse/interaction.rs#L4), docs: [mouse/enum.Interaction.html](https://docs.rs/iced/0.14.0/iced/mouse/enum.Interaction.html)):

```rust
pub enum Interaction {
    None, Hidden, Idle, ContextMenu, Help, Pointer, Progress, Wait,
    Cell, Crosshair, Text, Alias, Copy, Move, NoDrop, NotAllowed,
    Grab, Grabbing,
    ResizingHorizontally, ResizingVertically,
    ResizingDiagonallyUp, ResizingDiagonallyDown,
    ResizingColumn, ResizingRow,
    AllScroll, ZoomIn, ZoomOut,
}
```

Для кастомного титлбара обычно `Interaction::Grab` (drag) и `Interaction::ResizingHorizontally` / `ResizingVertically` / `ResizingDiagonally*` (края/углы). Удобный способ задать курсор без своего виджета — `mouse_area(...).interaction(mouse::Interaction::Grab)` ([widget/src/mouse_area.rs#L127](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/mouse_area.rs#L127)).

### 4.3. Как понять, какое окно прислало событие

`window::events()` даёт `Subscription<(Id, Event)>` ([runtime/src/window.rs#L215](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/window.rs#L215)):

```rust
use iced::window::{self, Event};

#[derive(Debug, Clone)]
enum Message {
    WindowEvent(window::Id, Event),
}

fn subscription(&self) -> Subscription<Message> {
    window::events().map(|(id, event)| Message::WindowEvent(id, event))
}

fn update(&mut self, message: Message) -> Task<Message> {
    match message {
        Message::WindowEvent(id, Event::CloseRequested) => {
            // решаем, что делать с конкретным окном
            window::close(id)
        }
        Message::WindowEvent(_id, _event) => Task::none(),
    }
}
```

Есть и узкие подписки: `window::close_events() -> Subscription<Id>`, `window::close_requests() -> Subscription<Id>`, `window::resize_events() -> Subscription<(Id, Size)>`, `window::open_events() -> Subscription<Id>`.

Для событий, которые приходят не через подписку, `Id` тащите в сообщении (как в `multi_window`: `Message::ScaleChanged(window::Id, String)`). В `view`/`title`/`theme` `Id` уже передан аргументом.

`window::Event` — enum ([core/src/window/event.rs#L8](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/event.rs#L8), docs: [window/enum.Event.html](https://docs.rs/iced/0.14.0/iced/window/enum.Event.html)):

```rust
pub enum Event {
    Opened { position: Option<Point>, size: Size },
    Closed,
    Moved(Point),
    Resized(Size),
    Rescaled(f32),
    RedrawRequested(Instant),
    CloseRequested,
    Focused,
    Unfocused,
    // ... FileHovered(PathBuf) / FileDropped(PathBuf) / FilesHoveredLeft
}
```

### 4.4. Пример кастомного фрейма

```rust
use iced::mouse;
use iced::widget::{column, mouse_area, row, space, text};
use iced::window;
use iced::{Element, Fill, Task};

fn view(&self, id: window::Id) -> Element<'_, Message> {
    let title_bar = mouse_area(
        row![
            text("Music Player"),
            space().width(Fill),
            mouse_area(text("—"))
                .on_press(Message::Minimize(id))
                .interaction(mouse::Interaction::Pointer),
            mouse_area(text("□"))
                .on_press(Message::Maximize(id))
                .interaction(mouse::Interaction::Pointer),
            mouse_area(text("✕"))
                .on_press(Message::Close(id))
                .interaction(mouse::Interaction::Pointer),
        ]
        .padding(6),
    )
    .on_press(Message::Drag(id))
    .interaction(mouse::Interaction::Grab);

    column![title_bar, self.content(id)].into()
}

fn update(&mut self, message: Message) -> Task<Message> {
    match message {
        Message::Drag(id) => window::drag(id),
        Message::Resize(id, direction) => window::drag_resize(id, direction),
        Message::Minimize(id) => window::minimize(id, true),
        Message::Maximize(id) => window::toggle_maximize(id),
        Message::Close(id) => window::close(id),
        _ => Task::none(),
    }
}
```

Важно: `window::drag`/`drag_resize` надо вызывать **сразу после нажатия ЛКМ**; в документации `Action::Drag` прямо сказано, что результат не гарантирован, если кнопка не была нажата непосредственно перед вызовом ([runtime/src/window.rs#L31-L43](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/window.rs#L31-L43)). `mouse_area::on_press` для этого подходит.

---

## 5. Рендерер: `tiny-skia` vs `wgpu`

Страница фич: [docs.rs/crate/iced/0.14.0/features](https://docs.rs/crate/iced/0.14.0/features). Исходник: [Cargo.toml#L25-L90](https://github.com/iced-rs/iced/blob/0.14.0/Cargo.toml#L25-L90).

### 5.1. Точные имена фич

Правильные имена:

- `tiny-skia` — программный рендерер;
- `wgpu` — GPU-рендерер со всеми дефолтными бэкендами wgpu;
- `wgpu-bare` — wgpu без дефолтных фич wgpu (минимум).

**Фич `renderer-tiny-skia` и `renderer-wgpu` не существует.** В iced 0.14 таких имён нет.

### 5.2. Что по умолчанию

`default = ["wgpu", "tiny-skia", "crisp", "web-colors", "thread-pool", "linux-theme-detection", "x11", "wayland"]`.

То есть по умолчанию включены **оба** рендерера. При этом `iced::Renderer` — это не «один из них», а fallback-тип ([renderer/src/lib.rs#L18-L36](https://github.com/iced-rs/iced/blob/0.14.0/renderer/src/lib.rs#L18-L36)):

```rust
#[cfg(all(feature = "wgpu-bare", feature = "tiny-skia"))]
mod renderer {
    pub type Renderer = crate::fallback::Renderer<
        iced_wgpu::Renderer,
        iced_tiny_skia::Renderer,
    >;
}
```

При старте fallback сначала пробует `wgpu`, а если тот не смог инициализироваться — `tiny-skia` ([renderer/src/fallback.rs#L297-L327](https://github.com/iced-rs/iced/blob/0.14.0/renderer/src/fallback.rs#L297-L327)). Выбрать бэкенд можно переменной окружения `ICED_BACKEND` (значения через запятую); `tiny-skia` тоже принимается как имя бэкенда ([renderer/src/fallback.rs#L276-L289](https://github.com/iced-rs/iced/blob/0.14.0/renderer/src/fallback.rs#L276-L289), [tiny_skia/src/window/compositor.rs#L39](https://github.com/iced-rs/iced/blob/0.14.0/tiny_skia/src/window/compositor.rs#L39)).

Если включить только `tiny-skia`, `iced::Renderer = iced_tiny_skia::Renderer`; если только `wgpu` — `iced_wgpu::Renderer`. Если не включить ни один, в release будет `compile_error!` ([renderer/src/lib.rs#L50-L60](https://github.com/iced-rs/iced/blob/0.14.0/renderer/src/lib.rs#L50-L60)).

### 5.3. Работает ли прозрачность с `tiny-skia`

**Нет, в 0.14.0 прозрачность с tiny-skia не работает.** `tiny-skia` выводит кадр через `softbuffer` ([tiny_skia/src/window/compositor.rs#L64](https://github.com/iced-rs/iced/blob/0.14.0/tiny_skia/src/window/compositor.rs#L64)), а `softbuffer` на момент 0.14.0 не поддерживает alpha-канал окна. Это зафиксировано в открытом issue [#2917 «color alpha values not working on non-vulkan rendering backends»](https://github.com/iced-rs/iced/issues/2917): прозрачный фон становится чёрным, и в комментарии сказано, что это ограничение `softbuffer` ([issuecomment-2887674635](https://github.com/iced-rs/iced/issues/2917#issuecomment-2887674635)). В марте 2026 там же написали, что upstream-фикс появился, но «need to update whenever softbuffer releases» ([issuecomment-4044735438](https://github.com/iced-rs/iced/issues/2917#issuecomment-4044735438)); в исходниках 0.14.0 обновления нет.

`winit` при этом получает `with_transparent(settings.transparent)` независимо от рендерера ([winit/src/conversion.rs#L52](https://github.com/iced-rs/iced/blob/0.14.0/winit/src/conversion.rs#L52)), но программный blit в `softbuffer` альфу теряет.

Практический вывод: для прозрачного окна/скруглённых углов на Windows и Linux используйте `wgpu`. В том же issue отмечено, что и у `wgpu` прозрачность зависит от бэкенда: на Linux работал Vulkan, а `WGPU_BACKEND=gl` — нет.

---

## 6. Контроль перерисовки (redraw)

### 6.1. Reactive rendering в 0.14

В 0.14 включён режим «реактивной отрисовки»: runtime перерисовывает окно, **когда происходит `update` или виджет явно попросил redraw**, а не на каждое событие ([CHANGELOG 0.14.0, Added: Reactive rendering](https://github.com/iced-rs/iced/blob/0.14.0/CHANGELOG.md#L11), [PR #2662](https://github.com/iced-rs/iced/pull/2662)). В описании PR: «only perform a redraw of the user interface when either an `update` occurs, or a widget explicitly requests it».

Это значит:

- если состояние не меняется и сообщений нет — окно не перерисовывается;
- любое сообщение/`update` приводит к перерисовке (даже если визуально ничего не изменилось);
- чтобы не жечь CPU/GPU, не надо подписываться на кадры «на всякий случай».

### 6.2. Какие API существуют

- `window::frames() -> Subscription<Instant>` — **есть**. Даёт `Instant` на каждый показанный кадр первого окна; частота = refresh rate монитора ([docs window/fn.frames.html](https://docs.rs/iced/0.14.0/iced/window/fn.frames.html), [runtime/src/window.rs#L200-L213](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/window.rs#L200-L213)).
- `window::RedrawRequest` — **есть**, публичный enum ([docs window/enum.RedrawRequest.html](https://docs.rs/iced/0.14.0/iced/window/enum.RedrawRequest.html), [core/src/window/redraw_request.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/redraw_request.rs)):

```rust
pub enum RedrawRequest {
    NextFrame,
    At(Instant),
    Wait,
}
```

- `window::Event::RedrawRequested(Instant)` — **есть** (см. §4.3).
- `window::redraw_requests` — **нет**. В списке функций модуля `window` такой функции нет ([docs window/index.html](https://docs.rs/iced/0.14.0/iced/window/index.html)); в исходниках 0.14.0 она тоже отсутствует.

Публичного «`window::redraw(id)`» из кода приложения тоже нет. Явно запросить кадр может виджет через `Shell`:

```rust
pub fn request_redraw(&mut self);                    // следующий кадр
pub fn request_redraw_at(&mut self, redraw_request: impl Into<window::RedrawRequest>);
```

Это `iced::advanced::Shell` ([core/src/shell.rs#L65-L82](https://github.com/iced-rs/iced/blob/0.14.0/core/src/shell.rs#L65-L82), [src/advanced.rs#L21](https://github.com/iced-rs/iced/blob/0.14.0/src/advanced.rs#L21)), то есть уровень кастомных виджетов. В обычном приложении «запросить redraw» = послать сообщение/изменить состояние.

### 6.3. Ограничение анимации ~30 fps

Для 30 fps используйте таймер-подписку `iced::time::every`, а не `window::frames()`:

```rust
use std::time::Duration;
use iced::time::Instant;
use iced::Subscription;

#[derive(Debug, Clone)]
enum Message {
    Tick(Instant),
}

fn subscription(&self) -> Subscription<Message> {
    if self.is_playing {
        iced::time::every(Duration::from_millis(33)).map(Message::Tick)
    } else {
        Subscription::none()
    }
}
```

`time::every(duration: Duration) -> Subscription<Instant>` — первый тик через `duration`, затем с этой же периодичностью ([docs time/fn.every.html](https://docs.rs/iced/0.14.0/iced/time/fn.every.html)).

**Важный подводный камень:** `time::every` доступен только с фичей `tokio` или `smol` (либо на wasm). С дефолтной `thread-pool` его нет: в `thread_pool.rs` модуль `time` пустой ([futures/src/backend/native/thread_pool.rs](https://github.com/iced-rs/iced/blob/0.14.0/futures/src/backend/native/thread_pool.rs)), а docs пишет «Available on ... feature `smol` or feature `tokio`». Поэтому в `Cargo.toml` для таймеров нужно добавить `tokio` (или `smol`). Примеры iced так и делают: `stopwatch` подключает `iced.features = ["smol"]` ([examples/stopwatch/Cargo.toml](https://github.com/iced-rs/iced/blob/0.14.0/examples/stopwatch/Cargo.toml)).

`window::frames()` для ограничения fps **не подходит**: он даёт кадры с частотой монитора, и каждое сообщение вызовет `update`/redraw. Его смысл — плавная анимация без пропуска кадров.

### 6.4. Перерисовываться только при изменении состояния

- Не подписывайтесь на `window::frames()` и не держите `time::every`, если ничего не проигрывается.
- Не включайте фичу `unconditional-rendering`: она «restores the old behavior» и заставляет перерисовывать на каждое runtime-событие ([Cargo.toml#L83](https://github.com/iced-rs/iced/blob/0.14.0/Cargo.toml#L83), [PR #2662](https://github.com/iced-rs/iced/pull/2662)).
- Меняйте состояние только по реальным событиям (нажатия, тики таймера, приход метаданных/обложек).
- Если нужно обновлять прогресс-бар, тикайте ровно с нужной частотой (`33 ms` для ~30 fps; для 60 fps — `16 ms`), а не на каждый кадр.

---

## 7. Изображения из памяти

### 7.1. `image::Handle`

В 0.14.0 `Handle` — enum с тремя вариантами ([docs widget/image/enum.Handle.html](https://docs.rs/iced/0.14.0/iced/widget/image/enum.Handle.html), [core/src/image.rs#L87-L160](https://github.com/iced-rs/iced/blob/0.14.0/core/src/image.rs#L87-L160)):

```rust
pub enum Handle {
    Path(Id, PathBuf),
    Bytes(Id, Bytes),
    Rgba { id: Id, width: u32, height: u32, pixels: Bytes },
}
```

Конструкторы:

```rust
pub fn from_path<T: Into<PathBuf>>(path: T) -> Handle
pub fn from_bytes(bytes: impl Into<Bytes>) -> Handle
pub fn from_rgba(width: u32, height: u32, pixels: impl Into<Bytes>) -> Handle
```

- `from_path` — файл на диске, формат угадывается по содержимому;
- `from_bytes` — **закодированные** байты (PNG/JPEG/...), формат угадывается;
- `from_rgba` — уже декодированные RGBA-пиксели, длина = `width * height * 4`.

Метода `from_data` в 0.14.0 **нет**. `Bytes` — это `bytes::Bytes`; `Vec<u8>` в него конвертируется через `Into`.

### 7.2. Использование с виджетом `image`

```rust
use iced::widget::{image, image::Handle};
use iced::ContentFit;

let handle = Handle::from_bytes(std::fs::read("cover.png")?);
// или: let handle = Handle::from_path("cover.png");
// или: let handle = Handle::from_rgba(w, h, rgba_pixels);

image(handle)
    .width(240)
    .height(240)
    .content_fit(ContentFit::Cover)
```

`image` — это helper `pub fn image<Handle>(handle: impl Into<Handle>) -> Image<Handle>` ([widget/src/helpers.rs#L1812](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/helpers.rs#L1812)); у `Image` есть `.width()`, `.height()`, `.content_fit()`, `.filter_method()`, `.rotation()`, `.opacity()`, `.scale()`, `.crop()`, `.border_radius()` ([widget/src/image.rs](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/image.rs)).

Важно: виджет `image` доступен только с фичей `image`. Она **не входит** в default. `image` включает кодеки `image`-крейта; `image-without-codecs` — без встроенных кодеков.

### 7.3. SVG

SVG поддерживается отдельно, фичей `svg` (тоже не default):

```rust
use iced::widget::svg;

let handle = svg::Handle::from_memory(bytes); // bytes: impl Into<Cow<'static, [u8]>>
// или: svg::Handle::from_path("icon.svg");

svg(handle).width(24).height(24)
```

`svg::Handle::from_path` и `from_memory` — [core/src/svg.rs#L77-L91](https://github.com/iced-rs/iced/blob/0.14.0/core/src/svg.rs#L77-L91), docs: [widget/svg/index.html](https://docs.rs/iced/0.14.0/iced/widget/svg/index.html). `image::Handle` SVG не рисует — для SVG нужен именно `svg`-виджет и фича `svg`.

---

## 8. Tray (иконка в системном трее)

**В iced 0.14.0 нет tray-модуля и нет примера tray.** Проверено:

- в [списке каталогов examples тега 0.14.0](https://github.com/iced-rs/iced/tree/0.14.0/examples) каталога `tray` нет (есть `multi_window`, `exit`, `events`, ...);
- в [CHANGELOG.md 0.14.0](https://github.com/iced-rs/iced/blob/0.14.0/CHANGELOG.md) нет ни одного упоминания `tray` (grep по файлу пуст);
- в списке модулей [docs.rs/iced/0.14.0/iced](https://docs.rs/iced/0.14.0/iced/) модуля `tray` нет;
- в workspace `Cargo.toml` нет зависимости `tray-icon`.

То есть `iced::tray`, интеграции с `tray-icon` и примера `examples/tray` в 0.14.0 не существует. Ближайшее по смыслу, что есть, — `window::show_system_menu()` (контекстное меню окна, Windows; [window/index.html](https://docs.rs/iced/0.14.0/iced/window/index.html)), но это не трей.

Если трей нужен, его придётся делать отдельным крейтом (`tray-icon`, `ksni` и т.п.) и вручную связывать с iced через сообщения/каналы. Готовой поддержки в iced 0.14.0 нет.

---

## 9. Клавиатура и фокус

### 9.1. Подписка

В 0.14.0 в модуле `keyboard` **только одна функция** — `listen` ([docs keyboard/index.html](https://docs.rs/iced/0.14.0/iced/keyboard/index.html)):

```rust
pub fn listen() -> Subscription<Event>
```

`on_key_press`/`on_key_release` в 0.14.0 **удалены**. В 0.13 они были (`futures/src/keyboard.rs` тега 0.13.0), а в 0.14 их объединили в `listen` — CHANGELOG: «Unified `keyboard` subscriptions into a single `listen` subscription» (#3135) ([CHANGELOG.md#L156](https://github.com/iced-rs/iced/blob/0.14.0/CHANGELOG.md#L156)).

```rust
fn subscription(&self) -> Subscription<Message> {
    iced::keyboard::listen().map(Message::Key)
}
```

`listen` слушает **только ignored** клавиатурные события: если фокус в `text_input`/`text_editor` и виджет событие поглотил, до `listen` оно не дойдёт ([futures/src/keyboard.rs#L6-L18](https://github.com/iced-rs/iced/blob/0.14.0/futures/src/keyboard.rs#L6-L18), docs: [keyboard/fn.listen.html](https://docs.rs/iced/0.14.0/iced/keyboard/fn.listen.html)). Для глобальных хоткеев это надо учитывать; для медиа-клавиш, скорее всего, подойдёт (их обычно никто не поглощает).

### 9.2. События и модификаторы

`keyboard::Event` ([core/src/keyboard/event.rs#L9-L46](https://github.com/iced-rs/iced/blob/0.14.0/core/src/keyboard/event.rs#L9-L46)):

```rust
pub enum Event {
    KeyPressed {
        key: Key,
        modified_key: Key,
        physical_key: key::Physical,
        location: Location,
        modifiers: Modifiers,
        text: Option<SmolStr>,
        repeat: bool,
    },
    KeyReleased {
        key: Key,
        modified_key: Key,
        physical_key: key::Physical,
        location: Location,
        modifiers: Modifiers,
    },
    ModifiersChanged(Modifiers),
}
```

`Modifiers` — bitflags ([core/src/keyboard/modifiers.rs#L5-L50](https://github.com/iced-rs/iced/blob/0.14.0/core/src/keyboard/modifiers.rs#L5-L50)):

```rust
Modifiers::SHIFT | Modifiers::CTRL | Modifiers::ALT | Modifiers::LOGO | Modifiers::NONE
```

и методы `shift()`, `control()`, `alt()`, `logo()`, `command()`. `Modifiers::COMMAND` — `LOGO` на macOS и `CTRL` на остальных платформах.

```rust
match event {
    iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
        if modifiers.command() && key == iced::keyboard::Key::Named(
            iced::keyboard::key::Named::Space
        ) {
            self.toggle_playback();
        }
    }
    iced::keyboard::Event::ModifiersChanged(modifiers) => {
        self.ctrl = modifiers.control();
    }
    _ => {}
}
```

### 9.3. Фокус `text_input`

`text_input::focus` как свободной функции в 0.14.0 **нет**. Программный фокус делается через `iced::widget::operation` ([docs widget/operation/index.html](https://docs.rs/iced/0.14.0/iced/widget/operation/index.html)):

```rust
pub fn focus<T>(id: impl Into<Id>) -> Task<T>
pub fn focus_next<T>() -> Task<T>
pub fn focus_previous<T>() -> Task<T>
pub fn is_focused(id: impl Into<Id>) -> Task<bool>
```

Исходник: [runtime/src/widget/operation.rs#L50-L66](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/widget/operation.rs#L50-L66).

```rust
use iced::widget::{operation, text_input};

text_input("Search", &self.query).id("search");

// в update:
operation::focus("search")
```

`"search"` — `&'static str`, реализует `Into<Id>`; `String` тоже. `focus_next()`/`focus_previous()` аргументов не принимают.

У `text_input::State` остался метод `state.focus()`, но это внутреннее состояние виджета, а не операция над деревом; для фокуса из `update` используйте `operation::focus`.

---

## 10. Изменения 0.13 → 0.14, важные для плеера

### 10.1. `Application` / `Sandbox`

Трейтов `Application` и `Sandbox` в 0.14.0 нет; в списке трейтов крейта только `Executor`, `Function`, `Program`, `Window` ([docs crate root](https://docs.rs/iced/0.14.0/iced/)). Это **не изменение 0.14**: уже в 0.13.0 `trait.Application` и `trait.Sandbox` дают 404 на docs.rs, а CHANGELOG 0.13.0 объявляет `Program` API, `Task` API и `Daemon` API ([CHANGELOG 0.13.0](https://github.com/iced-rs/iced/blob/0.13.0/CHANGELOG.md#L404-L406)). Переход с `Application`/`Sandbox` на `iced::application(...)`/`iced::daemon(...)` произошёл в 0.13; в 0.14 builder-API сохраняется.

### 10.2. `Task` vs `Command`

`Command` в 0.14.0 отсутствует (docs.rs 404), есть `Task`. Это тоже произошло в 0.13 («Task API»), но для кода, который мигрирует с 0.12, важно: `Command` заменён на `Task` полностью. В 0.14 используются `Task::perform`, `Task::future`, `Task::batch`, `Task::done`, `Task::none`, `Task::discard` ([runtime/src/task.rs](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/task.rs)).

### 10.3. `subscription`

- `keyboard::on_key_press`/`on_key_release` → `keyboard::listen` (см. §9.1).
- Добавлен `time::repeat` (повторяющийся async-операция с интервалом; в 0.13 его не было) — CHANGELOG 0.14.0.
- `window::events()` и `window::frames()` остались такими же, как в 0.13.
- `Subscription::batch`, `Subscription::none`, `Subscription::map` — без изменений.

### 10.4. `Theme` / `theme::Palette`

В 0.14.0:

```rust
pub fn custom(
    name: impl Into<Cow<'static, str>>,
    palette: Palette,
) -> Self
```

([core/src/theme.rs#L91-L96](https://github.com/iced-rs/iced/blob/0.14.0/core/src/theme.rs#L91-L96), docs: [enum.Theme.html#method.custom](https://docs.rs/iced/0.14.0/iced/enum.Theme.html#method.custom)).

В 0.13 сигнатура была `pub fn custom(name: String, palette: Palette)`, то есть в 0.14 имя стало `impl Into<Cow<'static, str>>`. Это расширение, а не поломка: `String` и `&'static str` подходят оба.

`Palette` в 0.14.0 ([core/src/theme/palette.rs#L9-L22](https://github.com/iced-rs/iced/blob/0.14.0/core/src/theme/palette.rs#L9-L22)):

```rust
pub struct Palette {
    pub background: Color,
    pub text: Color,
    pub primary: Color,
    pub success: Color,
    pub warning: Color,  // добавлено в 0.14
    pub danger: Color,
}
```

В 0.13 поля `warning` не было. Также в 0.14 генерация `palette::Extended` переведена на Oklch (CHANGELOG: «Overhauled `theme::Palette` generation by leveraging `Oklch`»).

Пример кастомной темы:

```rust
use iced::theme::Palette;
use iced::{Color, Theme};

let palette = Palette {
    background: Color::from_rgb(0.06, 0.07, 0.09),
    text: Color::from_rgb(0.92, 0.93, 0.95),
    primary: Color::from_rgb(0.35, 0.65, 1.0),
    success: Color::from_rgb(0.20, 0.80, 0.50),
    warning: Color::from_rgb(0.95, 0.70, 0.20),
    danger: Color::from_rgb(0.90, 0.30, 0.30),
};

let theme = Theme::custom("Music Player Dark", palette);
```

Для daemon: `.theme(move |_, _| theme.clone())` или хранить `Theme` в состоянии.

### 10.5. `container::Style` и `button::Style`

`container::Style` в 0.14.0 ([widget/src/container.rs#L462-L473](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/container.rs#L462-L473), docs: [widget/container/struct.Style.html](https://docs.rs/iced/0.14.0/iced/widget/container/struct.Style.html)):

```rust
pub struct Style {
    pub text_color: Option<Color>,
    pub background: Option<Background>,
    pub border: Border,
    pub shadow: Shadow,
    pub snap: bool,  // добавлено в 0.14 (фича crisp)
}
```

`button::Style` в 0.14.0 ([widget/src/button.rs#L487-L498](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/button.rs#L487-L498), docs: [widget/button/struct.Style.html](https://docs.rs/iced/0.14.0/iced/widget/button/struct.Style.html)):

```rust
pub struct Style {
    pub background: Option<Background>,
    pub text_color: Color,
    pub border: Border,
    pub shadow: Shadow,
    pub snap: bool,
}
```

`Background` — enum `Color(Color)` / `Gradient(Gradient)` ([core/src/background.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/background.rs)), а не просто `Color`.

`Border` ([core/src/border.rs#L5-L15](https://github.com/iced-rs/iced/blob/0.14.0/core/src/border.rs#L5-L15), docs: [struct.Border.html](https://docs.rs/iced/0.14.0/iced/struct.Border.html)):

```rust
pub struct Border {
    pub color: Color,
    pub width: f32,
    pub radius: Radius,
}
```

Радиус задаётся через `border::rounded(12.0)` / `border::radius(...)` или `Border::default().rounded(...)`; `Radius` хранит четыре угла.

Пример стиля контейнера:

```rust
use iced::{border, widget::container, Background, Color};

container::Style {
    background: Some(Background::Color(Color::from_rgb(0.10, 0.10, 0.12))),
    border: border::rounded(12.0)
        .width(1)
        .color(Color::from_rgba(1.0, 1.0, 1.0, 0.1)),
    ..container::Style::default()
}
```

Пример стиля кнопки:

```rust
use iced::{border, widget::button, Background, Color};

button::Style {
    background: Some(Background::Color(Color::from_rgb(0.18, 0.40, 0.90))),
    text_color: Color::WHITE,
    border: border::rounded(8.0),
    ..button::Style::default()
}
```

### 10.6. Прочие ломающие изменения 0.14

- `Widget::on_event` переименован в `Widget::update`, и он больше не возвращает `event::Status`; захват события — `Shell::capture_event` ([PR #2662](https://github.com/iced-rs/iced/pull/2662), CHANGELOG). Касается только кастомных виджетов.
- `window::run_with_handle` заменён на `window::run` (CHANGELOG 0.14.0; в 0.13 был `run_with_handle`).
- В `window::Settings` добавлены `maximized`, `fullscreen`, `closeable`, `minimizable`, `blur`; в 0.13 их не было (сверено с `core/src/window/settings.rs` тега 0.13.0).
- Добавлен `window::drag_resize` (в 0.13 не было).
- Новая фича `unconditional-rendering` (возврат к старому поведению «рисовать на каждое событие»).
- `time::repeat` (новое в 0.14).
- В `container::Style` и `button::Style` появилось поле `snap` (фича `crisp`); в 0.13 его не было. Если вы конструируете стили структурным литералом без `..Default::default()`, это ломает сборку — добавляйте поле или используйте `..`.

---

## Cargo.toml, фичи и MSRV

### Минимальная версия Rust

`rust-version = "1.88"`, edition 2024 ([Cargo.toml#L157-L166](https://github.com/iced-rs/iced/blob/0.14.0/Cargo.toml#L157-L166)). Это MSRV iced 0.14.0.

### Варианты зависимостей

**A. wgpu (рекомендуется для прозрачности и кастомного фрейма):**

```toml
[dependencies]
iced = { version = "0.14.0", default-features = false, features = [
    "wgpu",
    "tokio",          # нужен для iced::time::every
    "image",          # виджет image + кодеки
    "svg",            # виджет svg
    "crisp",
    "web-colors",
    "linux-theme-detection",
    "x11",            # Linux
    "wayland",        # Linux
] }
```

**B. tiny-skia (программный рендер, без прозрачности):**

```toml
[dependencies]
iced = { version = "0.14.0", default-features = false, features = [
    "tiny-skia",
    "tokio",
    "image",
    "svg",
    "crisp",
    "web-colors",
    "linux-theme-detection",
    "x11",
    "wayland",
] }
```

**C. Оба рендерера (fallback wgpu → tiny-skia), дефолтные фичи плюс нужное:**

```toml
[dependencies]
iced = { version = "0.14.0", features = [
    "tokio",
    "image",
    "svg",
] }
```

Вариант C ближе всего к «из коробки»: `wgpu` + `tiny-skia` включены, при неудаче wgpu автоматически откатится на tiny-skia. Но помните: при откате на tiny-skia прозрачность пропадёт.

`x11`/`wayland` можно указывать в общем манифесте для Windows+Linux: это фичи, а Linux-зависимости подключаются только на Linux.

### Все фичи iced 0.14.0

Со страницы [docs.rs/crate/iced/0.14.0/features](https://docs.rs/crate/iced/0.14.0/features) (34 флага, 9 включены по умолчанию):

`default`, `crisp`, `linux-theme-detection`, `thread-pool`, `tiny-skia`, `wayland`, `web-colors`, `wgpu`, `x11`, `wgpu-bare`, `advanced`, `advanced-shaping`, `basic-shaping`, `canvas`, `debug`, `fira-sans`, `highlighter`, `hot`, `iced_highlighter`, `image`, `image-without-codecs`, `lazy`, `markdown`, `qr_code`, `selector`, `sipper`, `smol`, `strict-assertions`, `svg`, `sysinfo`, `tester`, `time-travel`, `tokio`, `unconditional-rendering`, `webgl`.

Что важно:

- `image`, `svg`, `canvas`, `markdown`, `qr_code`, `lazy`, `advanced`, `debug` — **не** в default;
- `wgpu` и `tiny-skia` — оба в default;
- `thread-pool` — дефолтный executor, но у него **нет** `time::every`; для таймеров добавляйте `tokio` или `smol` (при наличии `tokio`/`smol` они имеют приоритет над `thread-pool` — [futures/src/backend/default.rs](https://github.com/iced-rs/iced/blob/0.14.0/futures/src/backend/default.rs));
- `wgpu-bare` — wgpu без дефолтных фич wgpu; обычно не нужен, если только вы не собираете минимальный бинарник и сами выбираете бэкенды wgpu;
- `unconditional-rendering` — не включать, если хотите экономить ресурсы.

---

## Открытые вопросы

1. **Прозрачность с wgpu на Windows.** Issue #2917 подтверждает прозрачность только для Vulkan на Linux; поведение `wgpu` с DX12 на Windows в нём не проверялось. Нужен экспериментальный прогон на целевой машине.
2. **`window::Settings::vsync`.** CHANGELOG 0.14.0 заявляет поле `vsync` у `window::Settings`, но в финальной структуре 0.14.0 его нет — `vsync` есть только в глобальном `iced::Settings`. Это расхождение CHANGELOG/кода; при необходимости vsync используйте глобальные настройки.
3. **Tray.** В iced 0.14.0 нет tray API; сроки появления неизвестны. В CHANGELOG и issues 0.14.0 упоминаний нет. Интеграция возможна только сторонним крейтом.
4. **Официальный пример `examples/daemon`.** Его нет в теге 0.14.0; ближайший — `examples/multi_window`. Если в будущем появится отдельный пример, его стоит перепроверить.
5. **`image::Handle` и фича `advanced`.** docs.rs помечает конструкторы `Handle` как «Available on crate feature `advanced` only», хотя в исходниках 0.14.0 `impl Handle` не обёрнут в `cfg(feature = "advanced")`. Вероятно, артефакт rustdoc; я не собирал тестовый проект с одной фичей `image`, чтобы проверить это компилятором.
6. **Поведение `time::every` при `thread-pool`.** Документация и исходники показывают, что функции нет без `tokio`/`smol`; компиляционную ошибку при дефолтных фичах я не воспроизводил (iced целиком не собирался). Это стоит проверить в реальной сборке.

---

## Источники

### docs.rs (iced 0.14.0)

- [Крейт iced 0.14.0](https://docs.rs/iced/0.14.0/iced/)
- [iced::daemon](https://docs.rs/iced/0.14.0/iced/daemon/index.html)
- [iced::daemon::daemon](https://docs.rs/iced/0.14.0/iced/daemon/fn.daemon.html)
- [iced::daemon::Daemon](https://docs.rs/iced/0.14.0/iced/daemon/struct.Daemon.html)
- [iced::daemon::TitleFn](https://docs.rs/iced/0.14.0/iced/daemon/trait.TitleFn.html)
- [iced::daemon::ViewFn](https://docs.rs/iced/0.14.0/iced/daemon/trait.ViewFn.html)
- [iced::daemon::ThemeFn](https://docs.rs/iced/0.14.0/iced/daemon/trait.ThemeFn.html)
- [iced::window](https://docs.rs/iced/0.14.0/iced/window/index.html)
- [iced::window::Settings](https://docs.rs/iced/0.14.0/iced/window/struct.Settings.html)
- [iced::window::Event](https://docs.rs/iced/0.14.0/iced/window/enum.Event.html)
- [iced::window::RedrawRequest](https://docs.rs/iced/0.14.0/iced/window/enum.RedrawRequest.html)
- [iced::window::open](https://docs.rs/iced/0.14.0/iced/window/fn.open.html)
- [iced::window::close](https://docs.rs/iced/0.14.0/iced/window/fn.close.html)
- [iced::window::drag](https://docs.rs/iced/0.14.0/iced/window/fn.drag.html)
- [iced::window::drag_resize](https://docs.rs/iced/0.14.0/iced/window/fn.drag_resize.html)
- [iced::window::resize](https://docs.rs/iced/0.14.0/iced/window/fn.resize.html)
- [iced::window::minimize](https://docs.rs/iced/0.14.0/iced/window/fn.minimize.html)
- [iced::window::maximize](https://docs.rs/iced/0.14.0/iced/window/fn.maximize.html)
- [iced::window::toggle_maximize](https://docs.rs/iced/0.14.0/iced/window/fn.toggle_maximize.html)
- [iced::window::events](https://docs.rs/iced/0.14.0/iced/window/fn.events.html)
- [iced::window::close_events](https://docs.rs/iced/0.14.0/iced/window/fn.close_events.html)
- [iced::window::frames](https://docs.rs/iced/0.14.0/iced/window/fn.frames.html)
- [iced::keyboard](https://docs.rs/iced/0.14.0/iced/keyboard/index.html)
- [iced::keyboard::listen](https://docs.rs/iced/0.14.0/iced/keyboard/fn.listen.html)
- [iced::widget::operation](https://docs.rs/iced/0.14.0/iced/widget/operation/index.html)
- [iced::widget::operation::focus](https://docs.rs/iced/0.14.0/iced/widget/operation/fn.focus.html)
- [iced::widget::operation::focus_next](https://docs.rs/iced/0.14.0/iced/widget/operation/fn.focus_next.html)
- [iced::widget::image](https://docs.rs/iced/0.14.0/iced/widget/image/index.html)
- [iced::widget::image::Handle](https://docs.rs/iced/0.14.0/iced/widget/image/enum.Handle.html)
- [iced::widget::svg](https://docs.rs/iced/0.14.0/iced/widget/svg/index.html)
- [iced::time::every](https://docs.rs/iced/0.14.0/iced/time/fn.every.html)
- [iced::mouse::Interaction](https://docs.rs/iced/0.14.0/iced/mouse/enum.Interaction.html)
- [iced::Theme](https://docs.rs/iced/0.14.0/iced/enum.Theme.html)
- [iced::theme::Palette](https://docs.rs/iced/0.14.0/iced/theme/struct.Palette.html)
- [iced::widget::container::Style](https://docs.rs/iced/0.14.0/iced/widget/container/struct.Style.html)
- [iced::widget::button::Style](https://docs.rs/iced/0.14.0/iced/widget/button/struct.Style.html)
- [iced::Border](https://docs.rs/iced/0.14.0/iced/struct.Border.html)
- [iced::exit](https://docs.rs/iced/0.14.0/iced/fn.exit.html)
- [Feature flags iced 0.14.0](https://docs.rs/crate/iced/0.14.0/features)

### GitHub (тег 0.14.0, commit 3997291)

- [CHANGELOG.md](https://github.com/iced-rs/iced/blob/0.14.0/CHANGELOG.md)
- [Cargo.toml (features, MSRV)](https://github.com/iced-rs/iced/blob/0.14.0/Cargo.toml)
- [src/daemon.rs](https://github.com/iced-rs/iced/blob/0.14.0/src/daemon.rs)
- [src/application.rs](https://github.com/iced-rs/iced/blob/0.14.0/src/application.rs)
- [runtime/src/window.rs](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/window.rs)
- [runtime/src/task.rs](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/task.rs)
- [runtime/src/widget/operation.rs](https://github.com/iced-rs/iced/blob/0.14.0/runtime/src/widget/operation.rs)
- [core/src/window/settings.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/settings.rs)
- [core/src/window/event.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/event.rs)
- [core/src/window/redraw_request.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/redraw_request.rs)
- [core/src/window/id.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/id.rs)
- [core/src/window/direction.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/window/direction.rs)
- [core/src/shell.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/shell.rs)
- [core/src/theme.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/theme.rs)
- [core/src/theme/palette.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/theme/palette.rs)
- [core/src/border.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/border.rs)
- [core/src/background.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/background.rs)
- [core/src/image.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/image.rs)
- [core/src/svg.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/svg.rs)
- [core/src/keyboard/event.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/keyboard/event.rs)
- [core/src/keyboard/modifiers.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/keyboard/modifiers.rs)
- [core/src/mouse/interaction.rs](https://github.com/iced-rs/iced/blob/0.14.0/core/src/mouse/interaction.rs)
- [widget/src/button.rs](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/button.rs)
- [widget/src/container.rs](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/container.rs)
- [widget/src/helpers.rs](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/helpers.rs)
- [widget/src/image.rs](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/image.rs)
- [widget/src/mouse_area.rs](https://github.com/iced-rs/iced/blob/0.14.0/widget/src/mouse_area.rs)
- [renderer/src/lib.rs](https://github.com/iced-rs/iced/blob/0.14.0/renderer/src/lib.rs)
- [renderer/src/fallback.rs](https://github.com/iced-rs/iced/blob/0.14.0/renderer/src/fallback.rs)
- [tiny_skia/src/window/compositor.rs](https://github.com/iced-rs/iced/blob/0.14.0/tiny_skia/src/window/compositor.rs)
- [winit/src/conversion.rs](https://github.com/iced-rs/iced/blob/0.14.0/winit/src/conversion.rs)
- [futures/src/keyboard.rs](https://github.com/iced-rs/iced/blob/0.14.0/futures/src/keyboard.rs)
- [futures/src/backend/native/thread_pool.rs](https://github.com/iced-rs/iced/blob/0.14.0/futures/src/backend/native/thread_pool.rs)
- [futures/src/backend/default.rs](https://github.com/iced-rs/iced/blob/0.14.0/futures/src/backend/default.rs)
- [examples/multi_window/src/main.rs](https://github.com/iced-rs/iced/blob/0.14.0/examples/multi_window/src/main.rs)
- [examples/stopwatch/Cargo.toml](https://github.com/iced-rs/iced/blob/0.14.0/examples/stopwatch/Cargo.toml)
- [Список examples тега 0.14.0](https://github.com/iced-rs/iced/tree/0.14.0/examples)

### GitHub (тег 0.13.0 и обсуждения)

- [CHANGELOG 0.13.0](https://github.com/iced-rs/iced/blob/0.13.0/CHANGELOG.md)
- [core/src/window/settings.rs 0.13.0](https://github.com/iced-rs/iced/blob/0.13.0/core/src/window/settings.rs)
- [widget/src/button.rs 0.13.0](https://github.com/iced-rs/iced/blob/0.13.0/widget/src/button.rs)
- [widget/src/container.rs 0.13.0](https://github.com/iced-rs/iced/blob/0.13.0/widget/src/container.rs)
- [core/src/theme/palette.rs 0.13.0](https://github.com/iced-rs/iced/blob/0.13.0/core/src/theme/palette.rs)
- [core/src/theme.rs 0.13.0](https://github.com/iced-rs/iced/blob/0.13.0/core/src/theme.rs)
- [futures/src/keyboard.rs 0.13.0](https://github.com/iced-rs/iced/blob/0.13.0/futures/src/keyboard.rs)
- [Issue #2917: color alpha values not working on non-vulkan rendering backends](https://github.com/iced-rs/iced/issues/2917)
- [PR #2662: Reactive Rendering](https://github.com/iced-rs/iced/pull/2662)
