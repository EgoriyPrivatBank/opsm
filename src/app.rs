//! OPSM window: layout, playback wiring, library views.

use std::path::PathBuf;
use std::time::Duration;

use iced::widget::{
    button, column, container, image, mouse_area, row, scrollable, slider, space, text, text_input,
};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Fill, Length, Subscription, Task,
    Theme, window,
};

use crate::audio::engine::{Command, Engine, Event as AudioEvent, PlaybackState};
use crate::audio::queue::{QueueTrack, Repeat};
use crate::i18n::{self, Key, Lang};
use crate::library::{
    GroupSummary, Library, LibraryEvent, PlayEvent, PlaylistSummary, SortKey, Track, TrackFilter,
};
use crate::paths;
use crate::settings::{self, Settings};
use crate::theme::{self, Palette};

pub fn run() -> iced::Result {
    iced::daemon(boot, update, view)
        .title(|_: &App, _: window::Id| String::from("OPSM"))
        .theme(|app: &App, _: window::Id| app.theme.clone())
        .style(|app: &App, _: &Theme| iced::theme::Style {
            background_color: app.palette.window,
            text_color: app.palette.text,
        })
        .subscription(subscription)
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    All,
    Albums,
    Artists,
    Genres,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Library,
    NowPlaying,
    Queue,
    Settings,
}

pub struct App {
    library: Option<Library>,
    engine: Option<Engine>,
    settings: Settings,
    lang: Lang,
    palette: Palette,
    theme: Theme,
    window: Option<window::Id>,
    tracks: Vec<Track>,
    albums: Vec<GroupSummary>,
    artists: Vec<GroupSummary>,
    genres: Vec<GroupSummary>,
    tab: Tab,
    screen: Screen,
    search: String,
    sort: SortKey,
    playback: Option<PlaybackState>,
    current: Option<Track>,
    queue: Vec<Track>,
    playlists: Vec<PlaylistSummary>,
    playlist_tracks: Vec<Track>,
    playlist_name: String,
    active_playlist: Option<i64>,
    scan: Option<(usize, usize)>,
    error: Option<String>,
    onboarding: bool,
    eq_open: bool,
    search_focused: bool,
    pending_seek: Option<f32>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Opened(window::Id),
    Closed(window::Id),
    Pump,
    Key(iced::keyboard::Event),
    SearchChanged(String),
    TabSelected(Tab),
    ScreenSelected(Screen),
    SortChanged(SortKey),
    Refresh,
    RowPressed(usize),
    PlayPause,
    Next,
    Previous,
    SeekChanged(f32),
    SeekCommit,
    VolumeChanged(f32),
    Shuffle,
    CycleRepeat,
    PickFolder,
    FolderPicked(Option<PathBuf>),
    ToggleLang,
    ToggleHotkeys,
    ToggleEq,
    ToggleMute,
    DismissError,
    Focus(bool),
    QueuePressed(usize),
    OpenNowPlaying,
    WindowDrag,
    Minimize,
    Maximize,
    CloseApp,
}

fn boot() -> (App, Task<Message>) {
    let settings = settings::load();
    let lang = Lang::from_code(&settings.language);
    let palette = theme::violet_night();
    let theme = theme::iced_theme(&palette);

    let library = match Library::open(&paths::database_path(), &paths::covers_dir()) {
        Ok(library) => Some(library),
        Err(error) => {
            log::error!("library: cannot open: {error}");
            None
        }
    };
    let engine = Engine::spawn();
    engine.send(Command::SetVolume(settings.volume));
    engine.send(Command::SetExcludeDisliked(
        settings.dislike_mode == "exclude",
    ));

    let onboarding = settings.folders.is_empty();
    let mut app = App {
        library,
        engine: Some(engine),
        settings,
        lang,
        palette,
        theme,
        window: None,
        tracks: Vec::new(),
        albums: Vec::new(),
        artists: Vec::new(),
        genres: Vec::new(),
        tab: Tab::All,
        screen: Screen::Library,
        search: String::new(),
        sort: SortKey::Artist,
        playback: None,
        current: None,
        queue: Vec::new(),
        playlists: Vec::new(),
        playlist_tracks: Vec::new(),
        playlist_name: String::new(),
        active_playlist: None,
        scan: None,
        error: None,
        onboarding,
        eq_open: true,
        search_focused: false,
        pending_seek: None,
    };

    if !app.onboarding {
        app.start_scan();
        app.query_tracks();
    }

    let (id, open) = window::open(window::Settings {
        size: iced::Size::new(1180.0, 740.0),
        min_size: Some(iced::Size::new(900.0, 560.0)),
        decorations: false,
        ..window::Settings::default()
    });

    app.window = Some(id);

    (app, open.map(Message::Opened))
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Opened(id) => {
            app.window = Some(id);
            Task::none()
        }
        Message::Closed(_id) => app.exit(),
        Message::Pump => {
            app.drain_events();
            iced::widget::operation::is_focused("search").map(Message::Focus)
        }
        Message::Key(event) => {
            app.handle_key(event);
            Task::none()
        }
        Message::SearchChanged(value) => {
            app.search = value;
            app.query_tracks();
            Task::none()
        }
        Message::TabSelected(tab) => {
            app.tab = tab;
            app.query_tab();
            Task::none()
        }
        Message::ScreenSelected(screen) => {
            app.screen = screen;
            Task::none()
        }
        Message::SortChanged(sort) => {
            app.sort = sort;
            app.query_tracks();
            Task::none()
        }
        Message::Refresh => {
            if app.scan.is_some() {
                return Task::none();
            }

            if app.settings.folders.is_empty() {
                app.onboarding = true;
            } else {
                app.start_scan();
            }
            Task::none()
        }
        Message::RowPressed(index) => {
            app.play_index(index);
            Task::none()
        }
        Message::PlayPause => {
            app.send(Command::Toggle);
            Task::none()
        }
        Message::Next => {
            app.send(Command::Next);
            Task::none()
        }
        Message::Previous => {
            app.send(Command::Previous);
            Task::none()
        }
        Message::SeekChanged(value) => {
            app.pending_seek = Some(value);
            Task::none()
        }
        Message::SeekCommit => {
            if let Some(value) = app.pending_seek.take() {
                app.send(Command::Seek(Duration::from_secs_f32(value.max(0.0))));
            }
            Task::none()
        }
        Message::VolumeChanged(value) => {
            app.settings.volume = value.clamp(0.0, 1.0);
            app.send(Command::SetVolume(app.settings.volume));
            settings::save(&app.settings);
            Task::none()
        }
        Message::Shuffle => {
            let shuffle = !app.playback.as_ref().is_some_and(|state| state.shuffle);
            app.send(Command::SetShuffle(shuffle));
            Task::none()
        }
        Message::CycleRepeat => {
            let next = match app.playback.as_ref().map(|state| state.repeat) {
                Some(Repeat::Off) | None => Repeat::All,
                Some(Repeat::All) => Repeat::One,
                Some(Repeat::One) => Repeat::Off,
            };
            app.send(Command::SetRepeat(next));
            Task::none()
        }
        Message::PickFolder => Task::perform(
            async {
                rfd::AsyncFileDialog::new()
                    .pick_folder()
                    .await
                    .map(|handle| handle.path().to_path_buf())
            },
            Message::FolderPicked,
        ),
        Message::FolderPicked(Some(folder)) => {
            if !app.settings.folders.contains(&folder) {
                app.settings.folders.push(folder);
                settings::save(&app.settings);
            }

            app.onboarding = false;
            app.start_scan();
            Task::none()
        }
        Message::FolderPicked(None) => Task::none(),
        Message::ToggleLang => {
            app.lang = match app.lang {
                Lang::Ru => Lang::En,
                Lang::En => Lang::Ru,
            };
            app.settings.language = String::from(app.lang.code());
            settings::save(&app.settings);
            Task::none()
        }
        Message::ToggleHotkeys => {
            app.settings.hotkeys = !app.settings.hotkeys;
            settings::save(&app.settings);
            Task::none()
        }
        Message::ToggleEq => {
            app.eq_open = !app.eq_open;
            Task::none()
        }
        Message::OpenNowPlaying => {
            app.screen = match app.screen {
                Screen::NowPlaying => Screen::Library,
                _ => Screen::NowPlaying,
            };
            Task::none()
        }
        Message::WindowDrag => match app.window {
            Some(id) => window::drag(id),
            None => Task::none(),
        },
        Message::Minimize => match app.window {
            Some(id) => window::minimize(id, true),
            None => Task::none(),
        },
        Message::Maximize => match app.window {
            Some(id) => window::toggle_maximize(id),
            None => Task::none(),
        },
        Message::ToggleMute => {
            let muted = app.playback.as_ref().is_some_and(|state| state.muted);
            app.send(Command::SetMuted(!muted));
            Task::none()
        }
        Message::DismissError => {
            app.error = None;
            Task::none()
        }
        Message::Focus(focused) => {
            app.search_focused = focused;
            Task::none()
        }
        Message::QueuePressed(index) => {
            app.play_queue_index(index);
            Task::none()
        }
        Message::CloseApp => app.exit(),
    }
}

impl App {
    fn t(&self, key: Key) -> &'static str {
        i18n::text(self.lang, key)
    }

    fn send(&self, command: Command) {
        if let Some(engine) = &self.engine {
            engine.send(command);
        }
    }

    fn query_tracks(&self) {
        if let Some(library) = &self.library {
            library.tracks(TrackFilter {
                search: self.search.clone(),
                sort: self.sort,
                descending: false,
            });
        }
    }

    fn query_tab(&self) {
        let Some(library) = &self.library else {
            return;
        };

        match self.tab {
            Tab::All => self.query_tracks(),
            Tab::Albums => library.albums(),
            Tab::Artists => library.artists(),
            Tab::Genres => library.genres(),
        }
    }

    fn start_scan(&mut self) {
        match &self.library {
            Some(library) => {
                log::info!("scan: roots {:?}", self.settings.folders);
                library.scan(self.settings.folders.clone());
                self.scan = Some((0, 0));
            }
            None => self.error = Some(String::from("library is not open")),
        }
    }

    fn play_index(&mut self, index: usize) {
        if index >= self.tracks.len() {
            return;
        }

        let tracks = self.queue_tracks(&self.tracks);
        self.queue = self.tracks.clone();
        self.send(Command::SetQueue {
            tracks,
            start: index,
        });
    }

    fn play_queue_index(&mut self, index: usize) {
        if index >= self.queue.len() {
            return;
        }

        let tracks = self.queue_tracks(&self.queue);
        self.send(Command::SetQueue {
            tracks,
            start: index,
        });
    }

    fn queue_tracks(&self, tracks: &[Track]) -> Vec<QueueTrack> {
        tracks
            .iter()
            .map(|track| QueueTrack {
                path: PathBuf::from(&track.path),
                weight: track.weight,
                disliked: track.disliked,
            })
            .collect()
    }

    fn apply_track_update(&mut self, track: Track) {
        let path = track.path.clone();

        for item in self.tracks.iter_mut().chain(self.queue.iter_mut()) {
            if item.path == path {
                *item = track.clone();
            }
        }

        for item in &mut self.playlist_tracks {
            if item.path == path {
                *item = track.clone();
            }
        }

        if self
            .current
            .as_ref()
            .is_some_and(|current| current.path == path)
        {
            self.current = Some(track.clone());
        }

        self.send(Command::SetWeight {
            path: PathBuf::from(&track.path),
            weight: track.weight,
        });
    }

    fn drain_events(&mut self) {
        if let Some(engine) = &self.engine {
            while let Ok(event) = engine.events().try_recv() {
                match event {
                    AudioEvent::State(state) => self.playback = Some(state),
                    AudioEvent::TrackChanged { path, .. } => {
                        let path = path.to_string_lossy().into_owned();
                        self.current = self.tracks.iter().find(|track| track.path == path).cloned();
                    }
                    AudioEvent::Played { path, completed } => {
                        if let Some(library) = &self.library {
                            library.apply_play_event(
                                path.to_string_lossy().into_owned(),
                                if completed {
                                    PlayEvent::Finish
                                } else {
                                    PlayEvent::Skip
                                },
                            );
                        }
                    }
                    AudioEvent::Error(error) => self.error = Some(error),
                }
            }
        }

        let mut library_events = Vec::new();

        if let Some(library) = &self.library {
            while let Ok(event) = library.events().try_recv() {
                library_events.push(event);
            }
        }

        for event in library_events {
            match event {
                LibraryEvent::Tracks(tracks) => {
                    log::info!("library: {} tracks", tracks.len());
                    self.tracks = tracks;
                }
                LibraryEvent::Albums(albums) => self.albums = albums,
                LibraryEvent::Artists(artists) => self.artists = artists,
                LibraryEvent::Genres(genres) => self.genres = genres,
                LibraryEvent::ScanProgress { done, total, .. } => {
                    log::info!("scan progress {done}/{total}");
                    self.scan = Some((done, total));
                }
                LibraryEvent::ScanFinished {
                    added,
                    removed,
                    errors,
                } => {
                    log::info!("scan finished: +{added} -{removed} errors {errors}");
                    self.scan = None;
                    self.query_tracks();
                }
                LibraryEvent::Duplicates(_) => {}
                LibraryEvent::TrackUpdated(track) => self.apply_track_update(*track),
                LibraryEvent::Playlists(playlists) => self.playlists = playlists,
                LibraryEvent::PlaylistCreated(_) => {}
                LibraryEvent::PlaylistTracks(tracks) => self.playlist_tracks = tracks,
                LibraryEvent::Error(error) => {
                    log::error!("library: {error}");
                    self.error = Some(error);
                }
            }
        }
    }

    fn handle_key(&mut self, event: iced::keyboard::Event) {
        use iced::keyboard::key::Named;
        use iced::keyboard::{Event, Key};

        if !self.settings.hotkeys {
            return;
        }

        let Event::KeyPressed { key, modifiers, .. } = event else {
            return;
        };

        if self.search_focused || modifiers.control() || modifiers.alt() || modifiers.logo() {
            return;
        }

        match key {
            Key::Named(Named::Space) => self.send(Command::Toggle),
            Key::Named(Named::ArrowRight) | Key::Named(Named::ArrowLeft) => {
                let step = Duration::from_secs(5);
                let position = self
                    .playback
                    .as_ref()
                    .map(|state| state.position)
                    .unwrap_or_default();
                let target = if key == Key::Named(Named::ArrowRight) {
                    position.saturating_add(step)
                } else {
                    position.saturating_sub(step)
                };
                self.send(Command::Seek(target));
            }
            Key::Named(Named::ArrowUp) | Key::Named(Named::ArrowDown) => {
                let delta = if key == Key::Named(Named::ArrowUp) {
                    0.05
                } else {
                    -0.05
                };
                self.settings.volume = (self.settings.volume + delta).clamp(0.0, 1.0);
                self.send(Command::SetVolume(self.settings.volume));
                settings::save(&self.settings);
            }
            Key::Character(character) => {
                let lower = character.to_lowercase();

                match lower.as_str() {
                    "n" => self.send(Command::Next),
                    "p" => self.send(Command::Previous),
                    "m" => {
                        let muted = self.playback.as_ref().is_some_and(|state| state.muted);
                        self.send(Command::SetMuted(!muted));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn exit(&mut self) -> Task<Message> {
        settings::save(&self.settings);
        self.library = None;
        self.engine = None;

        // iced 0.14 does not wake a daemon whose last window is gone.
        let (_, open) = window::open(window::Settings {
            visible: false,
            ..window::Settings::default()
        });

        Task::batch([open.map(Message::Opened), iced::exit()])
    }
}

fn subscription(app: &App) -> Subscription<Message> {
    let mut subscriptions = vec![
        iced::time::every(Duration::from_millis(100)).map(|_| Message::Pump),
        window::close_events().map(Message::Closed),
    ];

    if app.settings.hotkeys {
        subscriptions.push(iced::keyboard::listen().map(Message::Key));
    }

    Subscription::batch(subscriptions)
}

fn view(app: &App, _window: window::Id) -> Element<'_, Message> {
    let content = if app.onboarding {
        onboarding_view(app)
    } else {
        match app.screen {
            Screen::Library => library_view(app),
            Screen::NowPlaying => now_playing_view(app),
            Screen::Queue => queue_view(app),
            Screen::Settings => settings_view(app),
        }
    };

    let mut layout = column![title_bar(app)]
        .spacing(14)
        .padding(14)
        .width(Fill)
        .height(Fill);

    if let Some(error) = &app.error {
        layout = layout.push(error_banner(app, error));
    }

    let column = layout.push(content).push(player_bar(app));

    container(column)
        .width(Fill)
        .height(Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(app.palette.window)),
            ..container::Style::default()
        })
        .into()
}

fn error_banner<'a>(app: &'a App, error: &'a str) -> Element<'a, Message> {
    container(
        row![
            text(error).size(13).width(Fill),
            button(text("✕").size(12))
                .on_press(Message::DismissError)
                .padding(4)
                .style(theme::ghost_button(&app.palette)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([8, 14])
    .width(Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(0.55, 0.1, 0.15, 0.55))),
        border: Border {
            color: Color::from_rgba(1.0, 0.4, 0.45, 0.5),
            width: 1.0,
            radius: 10.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn title_bar(app: &App) -> Element<'_, Message> {
    let search = text_input(app.t(Key::SearchPlaceholder), &app.search)
        .id("search")
        .on_input(Message::SearchChanged)
        .padding(12)
        .width(Fill)
        .style(theme::search(&app.palette));

    let window_buttons = row![
        window_button(app, "—", Message::Minimize),
        window_button(app, "□", Message::Maximize),
        window_button(app, "✕", Message::CloseApp),
    ]
    .spacing(6);

    let bar = row![search, window_buttons]
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Fill);

    mouse_area(bar)
        .interaction(iced::mouse::Interaction::Grab)
        .on_press(Message::WindowDrag)
        .into()
}

fn window_button<'a>(app: &'a App, glyph: &'static str, message: Message) -> Element<'a, Message> {
    button(text(glyph).size(16))
        .on_press(message)
        .padding([6, 12])
        .style(theme::ghost_button(&app.palette))
        .into()
}

fn library_view(app: &App) -> Element<'_, Message> {
    let main = column![library_header(app), tabs(app), library_content(app),]
        .spacing(14)
        .width(Fill)
        .height(Fill);

    row![sidebar(app), main]
        .spacing(14)
        .width(Fill)
        .height(Fill)
        .into()
}

fn sidebar(app: &App) -> Element<'_, Message> {
    let nav = |label: Key, screen: Screen| -> Element<'_, Message> {
        let active = app.screen == screen;
        button(text(app.t(label)).size(15))
            .on_press(Message::ScreenSelected(screen))
            .padding([10, 14])
            .width(Fill)
            .style(theme::tab(&app.palette, active))
            .into()
    };

    let count = format!("{} {}", app.tracks.len(), app.t(Key::Tracks));

    container(
        column![
            text("OPSM").size(26),
            space::vertical().height(18),
            nav(Key::Library, Screen::Library),
            nav(Key::Playlists, Screen::Queue),
            nav(Key::Favorites, Screen::Queue),
            nav(Key::Queue, Screen::Queue),
            nav(Key::Settings, Screen::Settings),
            space::vertical(),
            text(count).size(13).color(app.palette.muted),
        ]
        .spacing(8)
        .width(Fill)
        .height(Fill),
    )
    .width(215)
    .height(Fill)
    .padding(16)
    .style(theme::panel(&app.palette))
    .into()
}

fn library_header(app: &App) -> Element<'_, Message> {
    let title = text(app.t(Key::Library)).size(38);

    let refresh = button(text(app.t(Key::Refresh)).size(14))
        .on_press(Message::Refresh)
        .padding([8, 16])
        .style(theme::ghost_button(&app.palette));

    let filter = button(text(app.t(Key::Filter)).size(14))
        .on_press(Message::SortChanged(SortKey::Title))
        .padding([8, 16])
        .style(theme::ghost_button(&app.palette));

    let status = if let Some((done, total)) = app.scan {
        text(format!("{} {done}/{total}", app.t(Key::Scanning)))
            .size(13)
            .color(app.palette.muted)
    } else {
        text("").size(13)
    };

    row![title, space::horizontal(), status, refresh, filter]
        .spacing(10)
        .align_y(Alignment::Center)
        .into()
}

fn tabs(app: &App) -> Element<'_, Message> {
    let tab = |label: Key, value: Tab| -> Element<'_, Message> {
        button(text(app.t(label)).size(14))
            .on_press(Message::TabSelected(value))
            .padding([8, 18])
            .style(theme::tab(&app.palette, app.tab == value))
            .into()
    };

    row![
        tab(Key::TabAll, Tab::All),
        tab(Key::TabAlbums, Tab::Albums),
        tab(Key::TabArtists, Tab::Artists),
        tab(Key::TabGenres, Tab::Genres),
    ]
    .spacing(8)
    .into()
}

fn library_content(app: &App) -> Element<'_, Message> {
    let table: Element<'_, Message> = match app.tab {
        Tab::All => track_table(app),
        Tab::Albums => summary_table(app, &app.albums),
        Tab::Artists => summary_table(app, &app.artists),
        Tab::Genres => summary_table(app, &app.genres),
    };

    let mut right = column![now_playing_card(app)].spacing(14);

    if app.eq_open {
        right = right.push(equalizer_card(app));
    }

    row![table, container(right).width(300)]
        .spacing(14)
        .height(Fill)
        .into()
}

fn track_table(app: &App) -> Element<'_, Message> {
    let header = row![
        text(app.t(Key::TrackTitle))
            .size(13)
            .color(app.palette.muted)
            .width(Fill),
        text(app.t(Key::Artist))
            .size(13)
            .color(app.palette.muted)
            .width(Length::Fixed(160.0)),
        text(app.t(Key::Album))
            .size(13)
            .color(app.palette.muted)
            .width(Length::Fixed(200.0)),
        text(app.t(Key::Duration))
            .size(13)
            .color(app.palette.muted)
            .width(Length::Fixed(70.0)),
    ]
    .spacing(10)
    .padding([0, 10]);

    let mut list = column![header].spacing(4).width(Fill);

    if app.tracks.is_empty() {
        list = list.push(
            container(text(app.t(Key::NoTracks)).size(15).color(app.palette.muted))
                .padding(24)
                .center_x(Fill),
        );
    }

    for (index, track) in app.tracks.iter().enumerate() {
        list = list.push(track_row(app, track, Message::RowPressed(index)));
    }

    container(scrollable(list))
        .width(Fill)
        .height(Fill)
        .padding(14)
        .style(theme::panel(&app.palette))
        .into()
}

fn track_row<'a>(app: &'a App, track: &'a Track, message: Message) -> Element<'a, Message> {
    let playing = app
        .playback
        .as_ref()
        .and_then(|state| state.index)
        .is_some_and(|_| {
            app.current
                .as_ref()
                .map(|current| current.path == track.path)
                .unwrap_or(false)
        });

    let duration = format_duration(track.duration_ms);

    let line = row![
        cover(app, track, 40.0),
        column![
            text(&track.title).size(15),
            text(if track.artist.is_empty() {
                app.t(Key::UnknownArtist)
            } else {
                &track.artist
            })
            .size(12)
            .color(app.palette.muted),
        ]
        .width(Fill),
        text(if track.artist.is_empty() {
            app.t(Key::UnknownArtist)
        } else {
            &track.artist
        })
        .size(13)
        .color(app.palette.muted)
        .width(Length::Fixed(160.0)),
        text(if track.album.is_empty() {
            app.t(Key::UnknownAlbum)
        } else {
            &track.album
        })
        .size(13)
        .color(app.palette.muted)
        .width(Length::Fixed(200.0)),
        text(duration)
            .size(13)
            .color(app.palette.muted)
            .width(Length::Fixed(70.0)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    mouse_area(
        container(line)
            .padding(8)
            .width(Fill)
            .style(theme::row(&app.palette, playing)),
    )
    .on_press(message)
    .interaction(iced::mouse::Interaction::Pointer)
    .into()
}

fn summary_table<'a>(app: &'a App, summaries: &'a [GroupSummary]) -> Element<'a, Message> {
    let mut list = column![].spacing(6).width(Fill);

    if summaries.is_empty() {
        list = list.push(text(app.t(Key::NoTracks)).color(app.palette.muted).size(15));
    }

    for summary in summaries {
        let label = if summary.artist.is_empty() {
            summary.name.clone()
        } else {
            format!("{} — {}", summary.name, summary.artist)
        };

        list = list.push(
            container(
                row![
                    text(label).size(15).width(Fill),
                    text(format!("{}", summary.tracks))
                        .size(13)
                        .color(app.palette.muted),
                ]
                .spacing(10),
            )
            .padding(10)
            .width(Fill)
            .style(theme::row(&app.palette, false)),
        );
    }

    container(scrollable(list))
        .width(Fill)
        .height(Fill)
        .padding(14)
        .style(theme::panel(&app.palette))
        .into()
}

fn now_playing_card(app: &App) -> Element<'_, Message> {
    let track = app.current.as_ref();
    let title = track.map(|track| track.title.as_str()).unwrap_or("—");
    let artist = track
        .map(|track| track.artist.as_str())
        .filter(|artist| !artist.is_empty())
        .unwrap_or(app.t(Key::UnknownArtist));

    let position = app
        .pending_seek
        .or_else(|| {
            app.playback
                .as_ref()
                .map(|state| state.position.as_secs_f32())
        })
        .unwrap_or(0.0);
    let duration = app
        .playback
        .as_ref()
        .and_then(|state| state.duration)
        .map(|duration| duration.as_secs_f32())
        .unwrap_or(0.0);

    let playing = app.playback.as_ref().is_some_and(|state| state.playing);

    let progress = slider(0.0..=duration.max(1.0), position, Message::SeekChanged)
        .on_release(Message::SeekCommit);

    let cover_widget: Element<'_, Message> = match track {
        Some(track) => cover(app, track, 165.0),
        None => placeholder(app, 165.0),
    };

    container(
        column![
            cover_widget,
            text(title).size(22),
            text(artist).size(14).color(app.palette.muted),
            progress,
            row![
                text(format_duration((position * 1000.0) as u64)).size(12),
                space::horizontal(),
                text(format_duration((duration * 1000.0) as u64)).size(12),
            ],
            row![
                transport_button(app, "🔀", Message::Shuffle),
                transport_button(app, "⏮", Message::Previous),
                play_button(app, playing),
                transport_button(app, "⏭", Message::Next),
                transport_button(app, "🔁", Message::CycleRepeat),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(10)
        .align_x(Alignment::Center)
        .width(Fill),
    )
    .padding(18)
    .width(Fill)
    .style(theme::panel(&app.palette))
    .into()
}

fn equalizer_card(app: &App) -> Element<'_, Message> {
    let levels = [30.0, 46.0, 60.0, 52.0, 44.0, 38.0, 34.0, 30.0, 26.0, 22.0];

    let mut bars = row![]
        .spacing(8)
        .align_y(Alignment::End)
        .height(Length::Fixed(80.0));

    for level in levels {
        bars = bars.push(
            container(text(""))
                .width(10)
                .height(Length::Fixed(level))
                .style(|_theme| container::Style {
                    background: Some(Background::Color(app.palette.accent)),
                    border: Border {
                        radius: 4.0.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
        );
    }

    container(
        column![
            row![
                text(app.t(Key::Equalizer)).size(16),
                space::horizontal(),
                button(text("✕").size(13))
                    .on_press(Message::ToggleEq)
                    .padding(4)
                    .style(theme::ghost_button(&app.palette)),
            ],
            bars,
            text("Rock").size(13).color(app.palette.muted),
        ]
        .spacing(10),
    )
    .padding(16)
    .width(Fill)
    .style(theme::panel(&app.palette))
    .into()
}

fn player_bar(app: &App) -> Element<'_, Message> {
    let track = app.current.as_ref();
    let title = track.map(|track| track.title.as_str()).unwrap_or("—");
    let artist = track
        .map(|track| track.artist.as_str())
        .filter(|artist| !artist.is_empty())
        .unwrap_or(app.t(Key::UnknownArtist));

    let playing = app.playback.as_ref().is_some_and(|state| state.playing);

    let position = app
        .pending_seek
        .or_else(|| {
            app.playback
                .as_ref()
                .map(|state| state.position.as_secs_f32())
        })
        .unwrap_or(0.0);
    let duration = app
        .playback
        .as_ref()
        .and_then(|state| state.duration)
        .map(|duration| duration.as_secs_f32())
        .unwrap_or(0.0);

    let cover_widget: Element<'_, Message> = match track {
        Some(track) => cover(app, track, 56.0),
        None => placeholder(app, 56.0),
    };

    let progress = slider(0.0..=duration.max(1.0), position, Message::SeekChanged)
        .on_release(Message::SeekCommit);

    let volume = slider(0.0..=1.0, app.settings.volume, Message::VolumeChanged);

    container(
        row![
            cover_widget,
            column![
                text(title).size(16),
                text(artist).size(12).color(app.palette.muted)
            ]
            .width(Length::Fixed(220.0)),
            column![
                progress,
                row![
                    text(format_duration((position * 1000.0) as u64)).size(11),
                    space::horizontal(),
                    text(format_duration((duration * 1000.0) as u64)).size(11),
                ],
            ]
            .width(Fill),
            row![
                transport_button(app, "🔀", Message::Shuffle),
                transport_button(app, "⏮", Message::Previous),
                play_button(app, playing),
                transport_button(app, "⏭", Message::Next),
                transport_button(app, "🔁", Message::CycleRepeat),
                transport_button(app, "🎚", Message::ToggleEq),
                transport_button(app, "📝", Message::OpenNowPlaying),
                transport_button(app, "🎮", Message::Pump),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            row![
                button(text("🔊").size(14))
                    .on_press(Message::ToggleMute)
                    .padding(6)
                    .style(theme::ghost_button(&app.palette)),
                container(volume).width(120),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(14)
        .align_y(Alignment::Center)
        .width(Fill),
    )
    .padding(14)
    .width(Fill)
    .style(theme::bar(&app.palette))
    .into()
}

fn play_button(app: &App, playing: bool) -> Element<'_, Message> {
    button(text(if playing { "⏸" } else { "▶" }).size(20))
        .on_press(Message::PlayPause)
        .padding([8, 14])
        .style(theme::accent_button(&app.palette))
        .into()
}

fn transport_button<'a>(
    app: &'a App,
    glyph: &'static str,
    message: Message,
) -> Element<'a, Message> {
    button(text(glyph).size(16))
        .on_press(message)
        .padding(6)
        .style(theme::ghost_button(&app.palette))
        .into()
}

fn cover<'a>(app: &'a App, track: &Track, size: f32) -> Element<'a, Message> {
    if track.cover_kind == "none" {
        return placeholder(app, size);
    }

    match &track.cover_ref {
        Some(path) => image(image::Handle::from_path(path))
            .width(size)
            .height(size)
            .content_fit(ContentFit::Cover)
            .border_radius(6)
            .into(),
        None => placeholder(app, size),
    }
}

fn placeholder(app: &App, size: f32) -> Element<'_, Message> {
    container(text("♪").size(size * 0.4).color(app.palette.muted))
        .width(size)
        .height(size)
        .center_x(Length::Fixed(size))
        .center_y(Length::Fixed(size))
        .style(|_theme| container::Style {
            background: Some(Background::Color(app.palette.popup)),
            border: Border {
                color: app.palette.border,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn onboarding_view(app: &App) -> Element<'_, Message> {
    container(
        column![
            text(app.t(Key::FirstRunTitle)).size(34),
            text(app.t(Key::FirstRunHint))
                .size(16)
                .color(app.palette.muted),
            button(text(app.t(Key::AddFolder)).size(16))
                .on_press(Message::PickFolder)
                .padding([12, 22])
                .style(theme::accent_button(&app.palette)),
        ]
        .spacing(18)
        .align_x(Alignment::Center),
    )
    .width(Fill)
    .height(Fill)
    .center_x(Fill)
    .center_y(Fill)
    .style(theme::panel(&app.palette))
    .into()
}

fn now_playing_view(app: &App) -> Element<'_, Message> {
    let levels = [
        40.0, 70.0, 110.0, 150.0, 120.0, 90.0, 140.0, 170.0, 100.0, 60.0, 80.0, 130.0,
    ];
    let mut bars = row![].spacing(10).align_y(Alignment::End).height(Fill);

    for level in levels {
        bars = bars.push(
            container(text(""))
                .width(14)
                .height(Length::Fixed(level))
                .style(|_theme| container::Style {
                    background: Some(Background::Color(app.palette.accent)),
                    border: Border {
                        radius: 6.0.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
        );
    }

    let visualizer = container(bars)
        .width(Fill)
        .height(Fill)
        .padding(24)
        .style(theme::panel(&app.palette));

    let track = app.current.as_ref();
    let side: Element<'_, Message> = match track {
        Some(track) if track.cover_kind != "none" => container(
            column![
                cover(app, track, 300.0),
                text(app.t(Key::LyricsNotFound))
                    .size(14)
                    .color(app.palette.muted),
            ]
            .spacing(14)
            .align_x(Alignment::Center),
        )
        .width(Length::Fixed(380.0))
        .height(Fill)
        .center_x(Length::Fixed(380.0))
        .center_y(Fill)
        .style(theme::panel(&app.palette))
        .into(),
        _ => container(
            text(app.t(Key::LyricsNotFound))
                .size(16)
                .color(app.palette.muted),
        )
        .width(Length::Fixed(380.0))
        .height(Fill)
        .center_x(Length::Fixed(380.0))
        .center_y(Fill)
        .style(theme::panel(&app.palette))
        .into(),
    };

    row![visualizer, side].spacing(14).height(Fill).into()
}

fn queue_view(app: &App) -> Element<'_, Message> {
    let mut list = column![text(app.t(Key::Queue)).size(32)].spacing(10);

    if app.queue.is_empty() {
        list = list.push(
            column![
                text(app.t(Key::EmptyQueue))
                    .size(16)
                    .color(app.palette.muted),
                text(app.t(Key::QueueHint))
                    .size(13)
                    .color(app.palette.muted),
            ]
            .spacing(6),
        );
    }

    for (index, track) in app.queue.iter().enumerate() {
        list = list.push(track_row(app, track, Message::QueuePressed(index)));
    }

    container(scrollable(list))
        .width(Fill)
        .height(Fill)
        .padding(18)
        .style(theme::panel(&app.palette))
        .into()
}

fn settings_view(app: &App) -> Element<'_, Message> {
    let language = button(text(format!(
        "{}: {}",
        app.t(Key::Language),
        app.lang.code()
    )))
    .on_press(Message::ToggleLang)
    .padding([8, 16])
    .style(theme::ghost_button(&app.palette));

    let hotkeys = button(text(format!(
        "{}: {}",
        app.t(Key::Hotkeys),
        if app.settings.hotkeys { "on" } else { "off" }
    )))
    .on_press(Message::ToggleHotkeys)
    .padding([8, 16])
    .style(theme::ghost_button(&app.palette));

    let add = button(text(app.t(Key::AddFolder)))
        .on_press(Message::PickFolder)
        .padding([8, 16])
        .style(theme::accent_button(&app.palette));

    let mut folders = column![text(app.t(Key::Folders)).size(18)].spacing(8);

    for folder in &app.settings.folders {
        folders = folders.push(
            text(folder.to_string_lossy())
                .size(13)
                .color(app.palette.muted),
        );
    }

    container(
        column![
            text(app.t(Key::Settings)).size(32),
            language,
            hotkeys,
            folders,
            add,
            text(app.t(Key::SettingsHint))
                .size(12)
                .color(app.palette.muted),
            button(text(app.t(Key::Theme)))
                .padding([8, 16])
                .style(theme::ghost_button(&app.palette)),
        ]
        .spacing(16),
    )
    .width(Fill)
    .height(Fill)
    .padding(24)
    .style(theme::panel(&app.palette))
    .into()
}

fn format_duration(milliseconds: u64) -> String {
    let total_seconds = milliseconds / 1000;
    format!("{}:{:02}", total_seconds / 60, total_seconds % 60)
}
