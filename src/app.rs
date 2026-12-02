use iced::widget::{center, text};
use iced::window;
use iced::{Element, Size, Subscription, Task};

pub fn run() -> iced::Result {
    iced::daemon(boot, update, view)
        .title(|_: &App, _: window::Id| String::from("OPSM"))
        .theme(|_: &App, _: window::Id| iced::Theme::Dark)
        .subscription(subscription)
        .run()
}

#[derive(Default)]
pub struct App {
    window: Option<window::Id>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Opened(window::Id),
    Closed(window::Id),
}

fn boot() -> (App, Task<Message>) {
    let (id, open) = window::open(window::Settings {
        size: Size::new(1100.0, 700.0),
        min_size: Some(Size::new(840.0, 520.0)),
        decorations: false,
        ..window::Settings::default()
    });

    (App { window: Some(id) }, open.map(Message::Opened))
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Opened(id) => {
            app.window = Some(id);
            Task::none()
        }
        Message::Closed(id) => {
            if app.window == Some(id) {
                app.window = None;
            }

            // iced 0.14 does not wake the daemon loop once the last window is
            // gone, so an invisible window must exist when the exit task runs.
            let (_, open) = window::open(window::Settings {
                visible: false,
                ..window::Settings::default()
            });

            Task::batch([open.map(Message::Opened), iced::exit()])
        }
    }
}

fn view(_app: &App, _window: window::Id) -> Element<'_, Message> {
    center(text("OPSM").size(40)).into()
}

fn subscription(_app: &App) -> Subscription<Message> {
    window::close_events().map(Message::Closed)
}
