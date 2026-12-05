//! OPSM window: layout, playback wiring, library views.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crossbeam_channel::Receiver;
use iced::widget::{
    Id, Space, Stack, button, column, container, image, mouse_area, pick_list, row, scrollable,
    slider, space, text, text_input, vertical_slider,
};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Fill, Length, Subscription, Task,
    Theme, window,
};

use crate::audio::device::OutputDevice;
use crate::audio::engine::{Command, Engine, Event as AudioEvent, PlaybackState};
use crate::audio::equalizer::{EqSettings, PRESETS};
use crate::audio::queue::{QueueTrack, Repeat};
use crate::audio::visualizer::BANDS as SPECTRUM_BANDS;
use crate::diagnostics::Journal;
use crate::i18n::{self, Key, Lang};
use crate::icons::{self, Icon};
use crate::library::{
    GroupSummary, Library, LibraryEvent, PlayEvent, PlaylistSummary, SortKey, Track, TrackFilter,
};
use crate::lyrics::{self, LyricsDoc};
use crate::paths;
use crate::settings::{self, Settings};
use crate::system::game_mode;
use crate::system::screen;
use crate::system::tray;
use crate::system::{TrayCommand, tray_menu_title};
use crate::theme::{self, Palette};

/// Ниже этой ширины правая колонка с обложкой и эквалайзером прячется,
/// чтобы таблица треков не сжималась в ноль.
const RIGHT_CARD_MIN_WIDTH: f32 = 1240.0;
/// Ниже этой ширины боковая панель остаётся только иконками.
const SIDEBAR_ICONS_MAX_WIDTH: f32 = 980.0;
/// Выше этой высоты контекстное меню трека прокручивается.
const MENU_MAX_HEIGHT: f32 = 420.0;
const MENU_WIDTH: f32 = 240.0;
const SUBMENU_WIDTH: f32 = 220.0;
/// Высота одного пункта меню — подменю выравнивается по строке «В плейлист».
const MENU_ROW_HEIGHT: f32 = 31.0;

/// Высота меню по числу пунктов: до предела растёт, дальше прокручивается.
fn menu_height(rows: usize) -> f32 {
    let content = rows as f32 * 32.0 + rows.saturating_sub(1) as f32 * 2.0 + 12.0;
    content.min(MENU_MAX_HEIGHT)
}

/// Starts the OPSM application and runs it until the window is closed or the
/// process exits through the tray menu.
pub fn run(external: Receiver<Vec<String>>, startup: Vec<String>) -> iced::Result {
    let external = Arc::new(Mutex::new(external));

    iced::daemon(
        move || boot(external.clone(), startup.clone()),
        update,
        view,
    )
    .title(|_: &App, _: window::Id| String::from("OPSM"))
    .theme(|app: &App, _: window::Id| app.theme.clone())
    .style(|app: &App, _: &Theme| iced::theme::Style {
        background_color: app.palette.window,
        text_color: app.palette.text,
    })
    .subscription(subscription)
    .run()
}

/// Tabs of the library screen: all tracks, albums, artists or genres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    All,
    Albums,
    Artists,
    Genres,
}

/// Screen currently shown in the main content area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Library,
    Favorites,
    Playlist(i64),
    NowPlaying,
    Queue,
    Settings,
}

/// A modal dialog drawn above the whole interface.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Dialog {
    Delete { id: i64, name: String },
    Rename { id: i64, text: String },
    Create { path: Option<String>, text: String },
}

/// A playlist row being dragged in the sidebar.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PlaylistDrag {
    id: i64,
    /// Where the button went down; a click that slips a little is not a drag.
    start: iced::Point,
    moved: bool,
}

/// The playlist whose right-click menu is open.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PlaylistMenu {
    id: i64,
    /// Where the menu was opened; the menu must not follow the cursor.
    anchor: iced::Point,
}

/// The track whose right-click menu is open and the list it belongs to.
#[derive(Debug, Clone, PartialEq)]
struct TrackMenu {
    kind: ListKind,
    path: String,
    index: usize,
    track: Track,
    /// Where the menu was opened; the menu must not follow the cursor.
    anchor: iced::Point,
}

/// Application state: settings, library handle, playback state and the
/// current screen.
pub struct App {
    library: Option<Library>,
    engine: Option<Engine>,
    settings: Settings,
    persist: bool,
    lang: Lang,
    palette: Palette,
    theme: Theme,
    window: Option<window::Id>,
    window_size: iced::Size,
    journal: Journal,
    tracks: Vec<Track>,
    albums: Vec<GroupSummary>,
    artists: Vec<GroupSummary>,
    genres: Vec<GroupSummary>,
    tab: Tab,
    screen: Screen,
    search: String,
    search_open: bool,
    search_results: Vec<Track>,
    search_generation: u64,
    sort: SortKey,
    descending: bool,
    sidebar_open: bool,
    playback: Option<PlaybackState>,
    devices: Vec<OutputDevice>,
    device_error: Option<String>,
    current: Option<Track>,
    queue: Vec<Track>,
    playlists: Vec<PlaylistSummary>,
    playlist_choices: Vec<PlaylistChoice>,
    playlist_tracks: Vec<Track>,
    dialog: Option<Dialog>,
    drag: Option<PlaylistDrag>,
    menu_submenu: Option<String>,
    pending_add: Option<String>,
    pointer: iced::Point,
    track_menu: Option<TrackMenu>,
    playlist_menu: Option<PlaylistMenu>,
    favorites: Vec<Track>,
    playlist_name: String,
    new_playlist: String,
    active_playlist: Option<i64>,
    delete_armed: bool,
    spectrum: [f32; SPECTRUM_BANDS],
    eq_name: String,
    lyrics: Option<LyricsDoc>,
    lyrics_track: Option<String>,
    lyrics_target: Option<String>,
    lyric_line: Option<usize>,
    lyrics_scroll: Id,
    scan: Option<(usize, usize)>,
    error: Option<String>,
    onboarding: bool,
    eq_open: bool,
    search_focused: bool,
    pending_seek: Option<f32>,
    tray: Option<tray::Tray>,
    tray_mode: bool,
    game_mode: bool,
    game_detected: bool,
    game_manual: Option<bool>,
    last_game_check: Instant,
    white_list_text: String,
    black_list_text: String,
    external: Arc<Mutex<Receiver<Vec<String>>>>,
    notified_path: Option<String>,
    theme_choices: Vec<theme::ThemeChoice>,
    theme_choice: Option<theme::ThemeChoice>,
    background: theme::BackgroundSpec,
    background_handle: Option<image::Handle>,
    cover_handle: Option<image::Handle>,
    cover_color: Option<Color>,
    layout: theme::ThemeLayout,
    player_bar: theme::ThemePlayerBar,
    pending_close: Option<PendingClose>,
}

/// Geometry read right before the window disappears.
struct PendingClose {
    id: window::Id,
    request: CloseRequest,
    size: Option<iced::Size>,
    position: Option<Option<iced::Point>>,
    maximized: Option<bool>,
    minimized: Option<Option<bool>>,
}

impl PendingClose {
    fn ready(&self) -> bool {
        self.size.is_some()
            && self.position.is_some()
            && self.maximized.is_some()
            && self.minimized.is_some()
    }

    /// A quit wins over a tray collapse that is already waiting for geometry.
    fn retarget(&mut self, request: CloseRequest) {
        if matches!(request, CloseRequest::Quit) {
            self.request = CloseRequest::Quit;
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum CloseRequest {
    Quit,
    ToTray,
}

/// Every user and system action handled by the update function.
#[derive(Debug, Clone)]
pub enum Message {
    Opened(window::Id),
    Closed(window::Id),
    Pump,
    Key(iced::keyboard::Event),
    SearchChanged(String),
    SearchToggled,
    SearchClosed,
    SearchResultPressed(usize),
    TabSelected(Tab),
    ScreenSelected(Screen),
    SortChanged(SortKey),
    SortBy(SortKey),
    DevicesLoaded(Result<Vec<OutputDevice>, String>),
    DeviceSelected(String),
    RendererChanged(String),
    Refresh,
    RowPressed(usize),
    FavoritePressed(usize),
    PlaylistPressed(usize),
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
    CreatePlaylist,
    NewPlaylistName(String),
    PlaylistNameChanged(String),
    RenamePlaylist,
    DeletePlaylist,
    OpenPlaylist(i64),
    OpenFavorites,
    ToggleFavorite(String),
    ToggleDislike(String),
    AddToPlaylist {
        playlist_id: i64,
        path: String,
    },
    RemoveFromPlaylist(String),
    RenamePlaylistRequested(i64),
    DeletePlaylistRequested(i64),
    PickPlaylistIcon(i64),
    PlaylistIconPicked {
        id: i64,
        path: Option<PathBuf>,
    },
    ResetPlaylistIcon(i64),
    DialogText(String),
    DialogConfirm,
    DialogCancel,
    PlaylistDragStart(i64),
    PlaylistDragOver(usize),
    PlaylistReleased,
    MenuSubmenu(Option<String>),
    MenuCreatePlaylist(String),
    PointerMoved(iced::Point),
    OpenTrackMenu {
        kind: ListKind,
        path: String,
        index: usize,
        track: Track,
    },
    CloseTrackMenu,
    OpenPlaylistMenu(i64),
    ClosePlaylistMenu,
    CloseMenus,
    QueueRemove(usize),
    DeleteFromLibrary(String),
    PickLyrics,
    LrcPicked(Option<PathBuf>),
    LyricsLoaded {
        path: String,
        doc: LyricsDoc,
    },
    ToggleDislikeMode,
    EqToggle,
    EqBand(usize, f32),
    EqPreset(String),
    EqName(String),
    EqSavePreset,
    Spectrum,
    ToggleLang,
    ToggleHotkeys,
    CrossfadeChanged(f32),
    ToggleTray,
    ToggleGameMode,
    WhiteListChanged(String),
    BlackListChanged(String),
    ToggleNotifications,
    ThemeSelected(theme::ThemeChoice),
    ReloadTheme,
    ToggleEq,
    ToggleMute,
    ToggleSidebar,
    DismissError,
    QueuePressed(usize),
    FileDropped(PathBuf),
    OpenNowPlaying,
    WindowDrag,
    StartResize(window::Direction),
    Minimize,
    Maximize,
    CloseApp,
    SnapshotSize(iced::Size),
    SnapshotPosition(Option<iced::Point>),
    SnapshotMaximized(bool),
    SnapshotMinimized(Option<bool>),
    MinimizeDetected(window::Id, Option<bool>),
    WindowResized(iced::Size),
    CloseRequested(window::Id),
}

fn boot(external: Arc<Mutex<Receiver<Vec<String>>>>, startup: Vec<String>) -> (App, Task<Message>) {
    let settings = settings::load();
    let lang = Lang::from_code(&settings.language);

    let themes_dir = paths::themes_dir();
    theme::ensure_builtin_themes(&themes_dir);
    let theme_choices = theme::load_choices(&themes_dir);
    let (palette, theme_file, theme_problem) = match theme::load_theme(&themes_dir, &settings.theme)
    {
        Ok(file) => match Palette::from_theme(&file) {
            Ok(palette) => (palette, Some(file), None),
            Err(error) => (theme::fallback_palette(), None, Some(error)),
        },
        Err(error) => (theme::fallback_palette(), None, Some(error)),
    };
    let (background, background_handle) = background_for(theme_file.as_ref(), &themes_dir);
    let layout = theme_file
        .as_ref()
        .map(|file| file.layout.clone())
        .unwrap_or_default();
    let player_bar = theme_file
        .as_ref()
        .map(|file| file.player_bar.clone())
        .unwrap_or_default();
    let theme = theme::iced_theme(&palette);
    let theme_choice = theme_choices
        .iter()
        .find(|choice| choice.id == settings.theme)
        .cloned();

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
    engine.send(Command::SetEq {
        enabled: settings.eq_enabled,
        gains: settings.eq_array(),
    });
    engine.send(Command::SetCrossfade(Duration::from_secs(
        settings.crossfade_secs as u64,
    )));

    let onboarding = settings.folders.is_empty();
    crate::system::notify::register();
    let white_list_text = settings.game_white_list.join(", ");
    let black_list_text = settings.game_black_list.join(", ");
    let tray = tray::spawn(lang);
    let restored = settings.window_restore(screen::position_on_screen);
    let journal = Journal::new(
        crate::diagnostics::logging_enabled(),
        paths::data_dir().join("actions.log"),
    );
    let mut app = App {
        library,
        engine: Some(engine),
        settings,
        persist: true,
        lang,
        palette,
        theme,
        window: None,
        window_size: iced::Size::new(restored.width, restored.height),
        journal,
        tracks: Vec::new(),
        albums: Vec::new(),
        artists: Vec::new(),
        genres: Vec::new(),
        tab: Tab::All,
        screen: Screen::Library,
        search: String::new(),
        search_open: false,
        search_results: Vec::new(),
        search_generation: 0,
        sort: SortKey::Artist,
        descending: false,
        sidebar_open: false,
        playback: None,
        devices: Vec::new(),
        device_error: None,
        current: None,
        queue: Vec::new(),
        playlists: Vec::new(),
        playlist_choices: Vec::new(),
        playlist_tracks: Vec::new(),
        dialog: None,
        drag: None,
        menu_submenu: None,
        pending_add: None,
        pointer: iced::Point::ORIGIN,
        track_menu: None,
        playlist_menu: None,
        favorites: Vec::new(),
        playlist_name: String::new(),
        new_playlist: String::new(),
        active_playlist: None,
        delete_armed: false,
        spectrum: [0.0; SPECTRUM_BANDS],
        eq_name: String::new(),
        lyrics: None,
        lyrics_track: None,
        lyrics_target: None,
        lyric_line: None,
        lyrics_scroll: Id::new("lyrics"),
        scan: None,
        error: None,
        onboarding,
        eq_open: true,
        search_focused: false,
        pending_seek: None,
        tray,
        tray_mode: false,
        game_mode: false,
        game_detected: false,
        game_manual: None,
        last_game_check: Instant::now(),
        white_list_text,
        black_list_text,
        external,
        notified_path: None,
        theme_choices,
        theme_choice,
        background,
        background_handle,
        cover_handle: None,
        cover_color: None,
        layout,
        player_bar,
        pending_close: None,
    };

    if let Some(problem) = theme_problem {
        app.error = Some(problem);
    }

    if !startup.is_empty() {
        app.append_paths(startup);
    }

    if let Some(library) = &app.library {
        library.playlists();
    }

    app.update_tray_title();

    if !app.onboarding {
        app.start_scan();
        app.query_tracks();
    }

    let open = open_window(&mut app.window, &app.settings);

    (app, open)
}

fn window_settings(settings: &Settings) -> window::Settings {
    let restored = settings.window_restore(screen::position_on_screen);

    window::Settings {
        size: iced::Size::new(restored.width, restored.height),
        min_size: Some(iced::Size::new(
            settings::MIN_WINDOW_WIDTH,
            settings::MIN_WINDOW_HEIGHT,
        )),
        position: match restored.position {
            Some((x, y)) => window::Position::Specific(iced::Point::new(x, y)),
            None => window::Position::Default,
        },
        maximized: restored.maximized,
        decorations: false,
        // Remember the geometry before the system close request destroys the window.
        exit_on_close_request: false,
        ..window::Settings::default()
    }
}

fn open_window(tracked: &mut Option<window::Id>, settings: &Settings) -> Task<Message> {
    let (id, open) = window::open(window_settings(settings));

    // Window creation is asynchronous. Track the id now, so a second show
    // request while this window is still being created focuses it instead of
    // opening a duplicate.
    *tracked = Some(id);

    open.map(Message::Opened)
}

/// Whether a minimized window should move to the tray instead of staying in
/// the taskbar. The decision is pure so it can be tested without a desktop.
fn should_collapse_to_tray(tray_on_minimize: bool, has_tray: bool, closing: bool) -> bool {
    tray_on_minimize && has_tray && !closing
}

/// Un-minimizes before focusing: winit ignores focus on a minimized window.
fn focus_existing_window(id: window::Id) -> Task<Message> {
    Task::batch([window::minimize(id, false), window::gain_focus(id)])
}

fn action_of(message: &Message) -> Option<String> {
    match message {
        Message::Pump
        | Message::Spectrum
        | Message::PointerMoved(_)
        | Message::MinimizeDetected(_, Some(false))
        | Message::MinimizeDetected(_, None) => None,
        _ => Some(format!("{message:?}")),
    }
}

fn log_action(app: &mut App, message: &Message) {
    let Some(detail) = action_of(message) else {
        return;
    };
    let action = detail.split(['(', '{', ' ']).next().unwrap_or("Message");
    app.journal
        .record_message(action, &detail, app.window_size, &app.settings.theme);
}

/// Actions in the content close the search panel. A click on a button is
/// captured by that button, so the `mouse_area` around the content never sees
/// it; closing here keeps the panel from lingering over a new screen.
fn dismisses_search(message: &Message) -> bool {
    matches!(
        message,
        Message::ScreenSelected(_)
            | Message::TabSelected(_)
            | Message::SortBy(_)
            | Message::SortChanged(_)
            | Message::Refresh
            | Message::RowPressed(_)
            | Message::QueuePressed(_)
    )
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    log_action(app, &message);

    if app.search_open && dismisses_search(&message) {
        app.close_search();
    }

    if (app.track_menu.is_some() || app.playlist_menu.is_some())
        && !matches!(
            &message,
            Message::PointerMoved(_)
                | Message::Pump
                | Message::Spectrum
                | Message::MinimizeDetected(..)
                | Message::MenuSubmenu(_)
                | Message::OpenTrackMenu { .. }
                | Message::CloseTrackMenu
                | Message::OpenPlaylistMenu(_)
                | Message::ClosePlaylistMenu
        )
    {
        app.track_menu = None;
        app.menu_submenu = None;
        app.playlist_menu = None;
    }

    match message {
        Message::Opened(id) => {
            log::info!("window: opened {id:?}");
            app.window = Some(id);
            app.tray_mode = false;
            Task::none()
        }
        Message::Closed(id) => {
            if app.window == Some(id) {
                app.window = None;
            }

            if app.pending_close.is_some() {
                // The window vanished before the snapshot arrived.
                return app.finish_close();
            }

            if app.tray_mode {
                // Collapsed to the tray: the window is gone on purpose.
                Task::none()
            } else {
                app.exit()
            }
        }
        Message::SnapshotSize(size) => {
            if let Some(close) = app.pending_close.as_mut() {
                close.size = Some(size);
            }
            app.finish_close_when_ready()
        }
        Message::SnapshotPosition(position) => {
            if let Some(close) = app.pending_close.as_mut() {
                close.position = Some(position);
            }
            app.finish_close_when_ready()
        }
        Message::SnapshotMaximized(maximized) => {
            if let Some(close) = app.pending_close.as_mut() {
                close.maximized = Some(maximized);
            }
            app.finish_close_when_ready()
        }
        Message::SnapshotMinimized(minimized) => {
            if let Some(close) = app.pending_close.as_mut() {
                close.minimized = Some(minimized);
            }
            app.finish_close_when_ready()
        }
        Message::MinimizeDetected(id, Some(true)) if app.window == Some(id) => {
            if should_collapse_to_tray(
                app.settings.tray_on_minimize,
                app.tray.is_some(),
                app.pending_close.is_some(),
            ) {
                app.begin_close(CloseRequest::ToTray)
            } else {
                Task::none()
            }
        }
        Message::MinimizeDetected(_, _) => Task::none(),
        Message::WindowResized(size) => {
            app.window_size = size;
            Task::none()
        }
        Message::CloseRequested(id) => {
            if app.window == Some(id) {
                app.begin_close(CloseRequest::Quit)
            } else {
                Task::none()
            }
        }
        Message::Pump => {
            app.drain_events();
            app.check_game_mode();

            let mut commands = Vec::new();

            if let Some(tray) = &app.tray {
                while let Ok(command) = tray.commands.try_recv() {
                    commands.push(command);
                }
            }

            for command in commands {
                match command {
                    TrayCommand::PlayPause => app.send(Command::Toggle),
                    TrayCommand::Next => app.send(Command::Next),
                    TrayCommand::Previous => app.send(Command::Previous),
                    TrayCommand::Show => {
                        log::info!("tray: show window");
                        return match app.window {
                            Some(id) => focus_existing_window(id),
                            None => open_window(&mut app.window, &app.settings),
                        };
                    }
                    TrayCommand::Quit => return app.begin_close(CloseRequest::Quit),
                }
            }

            let mut forwarded = Vec::new();

            if let Ok(receiver) = app.external.lock() {
                while let Ok(paths) = receiver.try_recv() {
                    forwarded.push(paths);
                }
            }

            if !forwarded.is_empty() {
                for paths in forwarded {
                    app.append_paths(paths);
                }

                // A second launch brings the running window to the front.
                return match app.window {
                    Some(id) => focus_existing_window(id),
                    None => open_window(&mut app.window, &app.settings),
                };
            }

            if app.window.is_none() {
                // No interface while in the tray; events are drained above.
                return Task::none();
            }

            // No widget operations here: iced_aw's context menu panics when an
            // operation walks its overlay, and the search focus is tracked by
            // the messages that open and close it.
            let mut tasks: Vec<Task<Message>> = Vec::new();

            if let Some(load) = app.request_lyrics() {
                tasks.push(load);
            }

            if let Some(scroll) = app.sync_lyrics() {
                tasks.push(scroll);
            }

            // Win+D and the taskbar menu minimize the window without going
            // through the interface, so the tray setting is checked here.
            if should_collapse_to_tray(
                app.settings.tray_on_minimize,
                app.tray.is_some(),
                app.pending_close.is_some(),
            ) && let Some(id) = app.window
            {
                tasks.push(
                    window::is_minimized(id)
                        .map(move |minimized| Message::MinimizeDetected(id, minimized)),
                );
            }

            Task::batch(tasks)
        }
        Message::Key(event) => {
            let escape = matches!(
                &event,
                iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                    ..
                }
            );

            if escape && app.dialog.is_some() {
                app.dialog = None;
                return Task::none();
            }

            if escape && app.drag.is_some() {
                app.drag = None;
                return Task::none();
            }

            if escape {
                app.menu_submenu = None;
            }

            if escape && app.track_menu.is_some() {
                app.track_menu = None;
                return Task::none();
            }

            if app.search_open && escape {
                app.close_search();
                return Task::none();
            }

            app.handle_key(event);
            Task::none()
        }
        Message::SearchChanged(value) => {
            app.search = value;
            app.search_generation = app.search_generation.wrapping_add(1);
            app.search_results.clear();

            let query = app.search.trim().to_owned();
            if !query.is_empty()
                && let Some(library) = &app.library
            {
                library.search(query, 50, app.search_generation);
            }

            Task::none()
        }
        Message::SearchToggled => {
            if app.search_open {
                app.close_search();
                Task::none()
            } else {
                app.search_open = true;
                // The open field owns the keyboard; polling the widget tree for
                // focus would run a widget operation and crash an iced_aw menu.
                app.search_focused = true;
                iced::widget::operation::focus("search")
            }
        }
        Message::SearchClosed => {
            app.close_search();
            Task::none()
        }
        Message::SearchResultPressed(index) => {
            let Some(track) = app.search_results.get(index).cloned() else {
                return Task::none();
            };

            app.queue = app.search_results.clone();
            app.current = Some(track);
            let tracks = app.queue_tracks(&app.queue);
            let start = queue_start(&app.queue, index);

            if start < tracks.len() {
                app.send(Command::SetQueue { tracks, start });
                app.send(Command::Play);
            }

            app.close_search();
            Task::none()
        }
        Message::TabSelected(tab) => {
            app.tab = tab;
            app.query_tab();
            Task::none()
        }
        Message::ScreenSelected(screen) => {
            app.screen = screen;

            if screen == Screen::Settings {
                return Task::perform(
                    async { crate::audio::device::list() },
                    Message::DevicesLoaded,
                );
            }

            Task::none()
        }
        Message::SortChanged(sort) => {
            app.sort = sort;
            app.descending = false;
            app.query_tracks();
            Task::none()
        }
        Message::SortBy(sort) => {
            if app.sort == sort {
                app.descending = !app.descending;
            } else {
                app.sort = sort;
                app.descending = false;
            }
            app.query_tracks();
            Task::none()
        }
        Message::DevicesLoaded(devices) => {
            match devices {
                Ok(devices) => {
                    app.devices = devices;
                    app.device_error = None;
                }
                Err(error) => {
                    app.devices.clear();
                    app.device_error = Some(error);
                }
            }
            Task::none()
        }
        Message::DeviceSelected(name) => {
            // The label waits for `PlaybackState.device`: the engine may fall
            // back to the default device or fail, so the interface must not
            // claim a device that is not actually in use.
            app.device_error = None;
            app.send(Command::SwitchDevice(name));
            Task::none()
        }
        Message::RendererChanged(renderer) => {
            app.settings.renderer = renderer;
            app.save_settings();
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
        Message::FavoritePressed(index) => {
            let tracks = app.queue_tracks(&app.favorites);
            let start = queue_start(&app.favorites, index);

            if start < tracks.len() {
                app.queue = app.favorites.clone();
                app.send(Command::SetQueue { tracks, start });
            }
            Task::none()
        }
        Message::PlaylistPressed(index) => {
            let tracks = app.queue_tracks(&app.playlist_tracks);
            let start = queue_start(&app.playlist_tracks, index);

            if start < tracks.len() {
                app.queue = app.playlist_tracks.clone();
                app.send(Command::SetQueue { tracks, start });
            }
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
            app.save_settings();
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
                app.save_settings();
            }

            app.onboarding = false;
            app.start_scan();
            Task::none()
        }
        Message::FolderPicked(None) => Task::none(),
        Message::CreatePlaylist => {
            let name = app.new_playlist.trim().to_owned();
            app.pending_add = None;

            if name.is_empty() {
                app.error = Some(app.t(Key::PlaylistNameRequired).to_owned());
            } else if let Some(library) = &app.library {
                library.create_playlist(name);
            }
            Task::none()
        }
        Message::NewPlaylistName(value) => {
            app.new_playlist = value;
            Task::none()
        }
        Message::PlaylistNameChanged(value) => {
            app.playlist_name = value;
            Task::none()
        }
        Message::RenamePlaylist => {
            let name = app.playlist_name.trim().to_owned();

            if name.is_empty() {
                app.error = Some(app.t(Key::PlaylistNameRequired).to_owned());
            } else if let (Some(library), Some(id)) = (&app.library, app.active_playlist) {
                library.rename_playlist(id, name);
            }
            Task::none()
        }
        Message::DeletePlaylist => {
            if !app.delete_armed {
                app.delete_armed = true;
                return Task::none();
            }

            if let (Some(library), Some(id)) = (&app.library, app.active_playlist) {
                library.delete_playlist(id);
            }

            app.delete_armed = false;
            app.active_playlist = None;
            app.screen = Screen::Library;
            Task::none()
        }
        Message::OpenPlaylist(id) => {
            app.active_playlist = Some(id);
            app.delete_armed = false;
            app.screen = Screen::Playlist(id);

            if let Some(playlist) = app.playlists.iter().find(|playlist| playlist.id == id) {
                app.playlist_name = playlist.name.clone();
            }

            if let Some(library) = &app.library {
                library.playlist_tracks(id);
            }
            Task::none()
        }
        Message::OpenFavorites => {
            app.screen = Screen::Favorites;

            if let Some(library) = &app.library {
                library.favorites();
            }
            Task::none()
        }
        Message::ToggleFavorite(path) => {
            let favorite = app.find_track(&path).is_some_and(|track| track.favorite);

            if let Some(library) = &app.library {
                library.set_favorite(path, !favorite);
                library.favorites();
            }
            Task::none()
        }
        Message::ToggleDislike(path) => {
            let disliked = app.find_track(&path).is_some_and(|track| track.disliked);

            if let Some(library) = &app.library {
                library.set_disliked(path, !disliked);
            }
            Task::none()
        }
        Message::AddToPlaylist { playlist_id, path } => {
            if let Some(library) = &app.library {
                library.add_to_playlist(playlist_id, path);
            }
            Task::none()
        }
        Message::RemoveFromPlaylist(path) => {
            if let (Some(library), Some(id)) = (&app.library, app.active_playlist) {
                library.remove_from_playlist(id, path);
            }
            Task::none()
        }
        Message::RenamePlaylistRequested(id) => {
            if let Some(playlist) = app.playlists.iter().find(|playlist| playlist.id == id) {
                app.dialog = Some(Dialog::Rename {
                    id,
                    text: playlist.name.clone(),
                });
            }
            Task::none()
        }
        Message::DeletePlaylistRequested(id) => {
            if let Some(playlist) = app.playlists.iter().find(|playlist| playlist.id == id) {
                app.dialog = Some(Dialog::Delete {
                    id,
                    name: playlist.name.clone(),
                });
            }
            Task::none()
        }
        Message::PickPlaylistIcon(id) => Task::perform(
            async move {
                rfd::AsyncFileDialog::new()
                    .add_filter("Image", &["png", "jpg", "jpeg", "webp"])
                    .pick_file()
                    .await
                    .map(|handle| handle.path().to_path_buf())
            },
            move |path| Message::PlaylistIconPicked { id, path },
        ),
        Message::PlaylistIconPicked { id, path } => {
            if let (Some(library), Some(path)) = (&app.library, path) {
                library.set_playlist_icon(id, Some(path.to_string_lossy().into_owned()));
            }
            Task::none()
        }
        Message::ResetPlaylistIcon(id) => {
            if let Some(library) = &app.library {
                library.set_playlist_icon(id, None);
            }
            Task::none()
        }
        Message::DialogText(value) => {
            if let Some(dialog) = &mut app.dialog {
                match dialog {
                    Dialog::Rename { text, .. } | Dialog::Create { text, .. } => {
                        *text = value;
                    }
                    Dialog::Delete { .. } => {}
                }
            }
            Task::none()
        }
        Message::DialogCancel => {
            app.dialog = None;
            app.pending_add = None;
            Task::none()
        }
        Message::DialogConfirm => {
            let Some(dialog) = app.dialog.take() else {
                return Task::none();
            };

            match dialog {
                Dialog::Delete { id, .. } => {
                    if let Some(library) = &app.library {
                        library.delete_playlist(id);
                    }

                    if app.active_playlist == Some(id) {
                        app.active_playlist = None;
                        app.screen = Screen::Library;
                    }
                }
                Dialog::Rename { id, text } => {
                    let name = text.trim().to_owned();

                    if name.is_empty() {
                        app.dialog = Some(Dialog::Rename { id, text });
                        return Task::none();
                    }

                    if let Some(library) = &app.library {
                        library.rename_playlist(id, name.clone());
                    }

                    if app.active_playlist == Some(id) {
                        app.playlist_name = name;
                    }
                }
                Dialog::Create { path, text } => {
                    let name = text.trim().to_owned();

                    if name.is_empty() {
                        app.dialog = Some(Dialog::Create { path, text });
                        return Task::none();
                    }

                    app.new_playlist = name;
                    app.pending_add = path;

                    if let Some(library) = &app.library {
                        library.create_playlist(app.new_playlist.clone());
                    }
                }
            }

            Task::none()
        }
        Message::PlaylistDragStart(id) => {
            if app.playlists.iter().any(|playlist| playlist.id == id) {
                app.drag = Some(PlaylistDrag {
                    id,
                    start: app.pointer,
                    moved: false,
                });
            }
            Task::none()
        }
        Message::PlaylistDragOver(index) => {
            if let Some(drag) = app.drag.as_mut() {
                let dx = app.pointer.x - drag.start.x;
                let dy = app.pointer.y - drag.start.y;

                // A few pixels of slip still count as a click, not a reorder.
                if dx * dx + dy * dy < 16.0 {
                    return Task::none();
                }

                if let Some(from) = app
                    .playlists
                    .iter()
                    .position(|playlist| playlist.id == drag.id)
                    && from != index
                {
                    move_playlist(&mut app.playlists, from, index);
                    drag.moved = true;
                }
            }
            Task::none()
        }
        Message::PlaylistReleased => {
            let Some(drag) = app.drag.take() else {
                return Task::none();
            };

            if drag.moved {
                if let Some(library) = &app.library {
                    library.set_playlist_order(
                        app.playlists.iter().map(|playlist| playlist.id).collect(),
                    );
                }
                return Task::none();
            }

            update(app, Message::OpenPlaylist(drag.id))
        }
        Message::MenuSubmenu(path) => {
            if app.menu_submenu != path {
                app.menu_submenu = path;
            }
            Task::none()
        }
        Message::MenuCreatePlaylist(path) => {
            app.track_menu = None;
            app.menu_submenu = None;
            app.dialog = Some(Dialog::Create {
                path: Some(path),
                text: String::new(),
            });
            Task::none()
        }
        Message::PointerMoved(position) => {
            app.pointer = position;
            Task::none()
        }
        Message::OpenTrackMenu {
            kind,
            path,
            index,
            track,
        } => {
            app.track_menu = Some(TrackMenu {
                kind,
                path,
                index,
                track,
                anchor: app.pointer,
            });
            app.playlist_menu = None;
            app.menu_submenu = None;
            Task::none()
        }
        Message::CloseTrackMenu => {
            app.track_menu = None;
            app.menu_submenu = None;
            Task::none()
        }
        Message::OpenPlaylistMenu(id) => {
            app.track_menu = None;
            app.menu_submenu = None;
            app.playlist_menu = Some(PlaylistMenu {
                id,
                anchor: app.pointer,
            });
            Task::none()
        }
        Message::ClosePlaylistMenu => {
            app.playlist_menu = None;
            Task::none()
        }
        Message::CloseMenus => {
            app.track_menu = None;
            app.menu_submenu = None;
            app.playlist_menu = None;
            Task::none()
        }
        Message::QueueRemove(index) => {
            let Some(track) = app.queue.get(index) else {
                return Task::none();
            };

            let path = track.path.clone();
            let current = app.current.as_ref().map(|track| track.path.clone());
            let (queue, next) = remove_from_queue(&app.queue, index, current.as_deref());

            app.queue = queue;
            app.current = next.and_then(|index| app.queue.get(index).cloned());
            app.send(Command::RemoveFromQueue { path: path.into() });

            Task::none()
        }
        Message::DeleteFromLibrary(path) => {
            if let Some(library) = &app.library {
                library.delete_track(path.clone());
                library.favorites();

                if let Some(id) = app.active_playlist {
                    library.playlist_tracks(id);
                }
            }

            app.queue.retain(|track| track.path != path);
            app.search_results.retain(|track| track.path != path);

            if app.current.as_ref().is_some_and(|track| track.path == path) {
                app.current = None;
            }

            app.send(Command::RemoveFromQueue {
                path: std::path::PathBuf::from(&path),
            });
            app.query_tracks();

            Task::none()
        }
        Message::ToggleDislikeMode => {
            app.settings.dislike_mode = if app.settings.dislike_mode == "exclude" {
                String::from("less")
            } else {
                String::from("exclude")
            };
            app.save_settings();
            app.send(Command::SetExcludeDisliked(
                app.settings.dislike_mode == "exclude",
            ));
            Task::none()
        }
        Message::EqToggle => {
            app.settings.eq_enabled = !app.settings.eq_enabled;
            app.save_settings();
            app.send(Command::SetEq {
                enabled: app.settings.eq_enabled,
                gains: app.settings.eq_array(),
            });
            Task::none()
        }
        Message::EqBand(index, gain) => {
            if index < 10 {
                app.settings.eq_gains.resize(10, 0.0);
                app.settings.eq_gains[index] = gain.clamp(-12.0, 12.0);
                app.save_settings();
                app.send(Command::SetEq {
                    enabled: app.settings.eq_enabled,
                    gains: app.settings.eq_array(),
                });
            }
            Task::none()
        }
        Message::EqPreset(name) => {
            let gains = EqSettings::preset(&name).or_else(|| {
                app.settings.eq_presets.get(&name).map(|gains| {
                    let mut array = [0.0; 10];
                    for (slot, value) in array.iter_mut().zip(gains.iter()) {
                        *slot = *value;
                    }
                    array
                })
            });

            if let Some(gains) = gains {
                app.settings.eq_gains = gains.to_vec();
                app.save_settings();
                app.send(Command::SetEq {
                    enabled: app.settings.eq_enabled,
                    gains,
                });
            }
            Task::none()
        }
        Message::EqName(value) => {
            app.eq_name = value;
            Task::none()
        }
        Message::EqSavePreset => {
            let name = app.eq_name.trim().to_owned();

            if !name.is_empty() {
                app.settings
                    .eq_presets
                    .insert(name, app.settings.eq_gains.clone());
                app.eq_name.clear();
                app.save_settings();
            }
            Task::none()
        }
        Message::Spectrum => {
            if let Some(engine) = &app.engine {
                app.spectrum = engine.spectrum();
            }
            Task::none()
        }
        Message::PickLyrics => {
            app.lyrics_target = app.current.as_ref().map(|track| track.path.clone());

            Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .add_filter("LRC", &["lrc"])
                        .pick_file()
                        .await
                        .map(|handle| handle.path().to_path_buf())
                },
                Message::LrcPicked,
            )
        }
        Message::LrcPicked(Some(file)) => {
            if let Some(target) = app.lyrics_target.take() {
                let path = file.to_string_lossy().into_owned();

                if let Some(library) = &app.library {
                    library.set_lyrics_path(target.clone(), Some(path.clone()));
                }

                if let Some(current) = &mut app.current
                    && current.path == target
                {
                    current.lyrics_path = Some(path);
                    app.lyrics = None;
                    app.lyrics_track = None;
                    app.lyric_line = None;
                }
            }
            Task::none()
        }
        Message::LrcPicked(None) => {
            app.lyrics_target = None;
            Task::none()
        }
        Message::LyricsLoaded { path, doc } => {
            if app.current.as_ref().is_some_and(|track| track.path == path) {
                app.lyrics = Some(doc);
                app.lyrics_track = Some(path);
                app.lyric_line = None;
            }
            Task::none()
        }
        Message::ToggleLang => {
            app.lang = match app.lang {
                Lang::Ru => Lang::En,
                Lang::En => Lang::Ru,
            };
            app.settings.language = String::from(app.lang.code());
            app.save_settings();

            if let Some(tray) = &app.tray {
                tray.set_language(app.lang);
            }

            Task::none()
        }
        Message::ToggleHotkeys => {
            app.settings.hotkeys = !app.settings.hotkeys;
            app.save_settings();
            Task::none()
        }
        Message::CrossfadeChanged(value) => {
            app.settings.crossfade_secs = value
                .round()
                .clamp(0.0, settings::MAX_CROSSFADE_SECS as f32)
                as u32;
            app.save_settings();
            app.send(Command::SetCrossfade(Duration::from_secs(
                app.settings.crossfade_secs as u64,
            )));
            Task::none()
        }
        Message::ToggleTray => {
            app.settings.tray_on_minimize = !app.settings.tray_on_minimize;
            app.save_settings();
            Task::none()
        }
        Message::ToggleGameMode => {
            let enabled = !app.game_mode;
            app.game_manual = Some(enabled);
            app.apply_game_mode(enabled);
            Task::none()
        }
        Message::WhiteListChanged(value) => {
            app.settings.game_white_list = settings::parse_process_list(&value);
            app.white_list_text = value;
            app.save_settings();
            Task::none()
        }
        Message::BlackListChanged(value) => {
            app.settings.game_black_list = settings::parse_process_list(&value);
            app.black_list_text = value;
            app.save_settings();
            Task::none()
        }
        Message::ToggleNotifications => {
            app.settings.notifications = !app.settings.notifications;
            app.save_settings();
            Task::none()
        }
        Message::ThemeSelected(choice) => {
            if let Err(error) = app.apply_theme(&choice.id) {
                app.palette = theme::fallback_palette();
                app.theme = theme::iced_theme(&app.palette);
                app.background = theme::BackgroundSpec::solid();
                app.background_handle = None;
                app.cover_handle = None;
                app.cover_color = None;
                app.layout = theme::ThemeLayout::default();
                app.player_bar = theme::ThemePlayerBar::default();
                app.theme_choice = app
                    .theme_choices
                    .iter()
                    .find(|choice| choice.id == "violet-night")
                    .cloned();
                app.error = Some(error);
            } else {
                app.error = None;
            }
            Task::none()
        }
        Message::ReloadTheme => {
            log::info!("theme: reload requested");
            app.reload_theme();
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
        Message::StartResize(direction) => match app.window {
            Some(id) => window::drag_resize(id, direction),
            None => Task::none(),
        },
        Message::Minimize => {
            if app.settings.tray_on_minimize && app.tray.is_some() {
                return app.begin_close(CloseRequest::ToTray);
            }

            match app.window {
                Some(id) => window::minimize(id, true),
                None => Task::none(),
            }
        }
        Message::Maximize => match app.window {
            Some(id) => window::toggle_maximize(id),
            None => Task::none(),
        },
        Message::ToggleMute => {
            let muted = app.playback.as_ref().is_some_and(|state| state.muted);
            app.send(Command::SetMuted(!muted));
            Task::none()
        }
        Message::ToggleSidebar => {
            app.sidebar_open = !app.sidebar_open;
            Task::none()
        }
        Message::DismissError => {
            app.error = None;
            Task::none()
        }
        Message::QueuePressed(index) => {
            app.play_queue_index(index);
            Task::none()
        }
        Message::FileDropped(path) => {
            app.append_paths(vec![path.to_string_lossy().into_owned()]);
            Task::none()
        }
        Message::CloseApp => app.begin_close(CloseRequest::Quit),
    }
}

impl App {
    fn t(&self, key: Key) -> &'static str {
        i18n::text(self.lang, key)
    }

    /// Application state for headless tests: no database, audio engine or tray.
    pub fn for_tests() -> Self {
        let settings = Settings::default();
        let lang = Lang::Ru;
        let palette = theme::fallback_palette();
        let (_sender, receiver) = crossbeam_channel::unbounded();

        Self {
            library: None,
            engine: None,
            settings,
            persist: false,
            lang,
            palette,
            theme: theme::iced_theme(&palette),
            window: None,
            window_size: iced::Size::new(1180.0, 740.0),
            journal: Journal::disabled(),
            tracks: Vec::new(),
            albums: Vec::new(),
            artists: Vec::new(),
            genres: Vec::new(),
            tab: Tab::All,
            screen: Screen::Library,
            search: String::new(),
            search_open: false,
            search_results: Vec::new(),
            search_generation: 0,
            sort: SortKey::Artist,
            descending: false,
            sidebar_open: false,
            playback: None,
            devices: Vec::new(),
            device_error: None,
            current: None,
            queue: Vec::new(),
            playlists: Vec::new(),
            playlist_choices: Vec::new(),
            playlist_tracks: Vec::new(),
            dialog: None,
            drag: None,
            menu_submenu: None,
            pending_add: None,
            pointer: iced::Point::ORIGIN,
            track_menu: None,
            playlist_menu: None,
            favorites: Vec::new(),
            playlist_name: String::new(),
            new_playlist: String::new(),
            active_playlist: None,
            delete_armed: false,
            spectrum: [0.0; SPECTRUM_BANDS],
            eq_name: String::new(),
            lyrics: None,
            lyrics_track: None,
            lyrics_target: None,
            lyric_line: None,
            lyrics_scroll: Id::new("lyrics"),
            scan: None,
            error: None,
            onboarding: false,
            eq_open: true,
            search_focused: false,
            pending_seek: None,
            tray: None,
            tray_mode: false,
            game_mode: false,
            game_detected: false,
            game_manual: None,
            last_game_check: Instant::now(),
            white_list_text: String::new(),
            black_list_text: String::new(),
            external: Arc::new(Mutex::new(receiver)),
            notified_path: None,
            theme_choices: Vec::new(),
            theme_choice: None,
            background: theme::BackgroundSpec::solid(),
            background_handle: None,
            cover_handle: None,
            cover_color: None,
            layout: theme::ThemeLayout::default(),
            player_bar: theme::ThemePlayerBar::default(),
            pending_close: None,
        }
    }

    /// Headless state on `screen` at a stable viewport, for snapshot tests.
    pub fn for_tests_screen(screen: Screen) -> Self {
        let mut app = Self::for_tests();
        app.screen = screen;
        app.window_size = iced::Size::new(1100.0, 680.0);
        app
    }

    fn save_settings(&self) {
        if self.persist {
            settings::save(&self.settings);
        }
    }

    fn send(&self, command: Command) {
        if let Some(engine) = &self.engine {
            engine.send(command);
        }
    }

    fn apply_theme(&mut self, id: &str) -> Result<(), String> {
        let directory = paths::themes_dir();
        let file = theme::load_theme(&directory, id)?;
        let palette = Palette::from_theme(&file)?;
        let (background, background_handle) = background_for(Some(&file), &directory);
        log::info!("theme: applied {id}");

        self.palette = palette;
        self.theme = theme::iced_theme(&self.palette);
        self.background = background;
        self.background_handle = background_handle;
        self.layout = file.layout.clone();
        self.player_bar = file.player_bar.clone();
        self.settings.theme = id.to_owned();
        self.save_settings();
        self.theme_choices = theme::load_choices(&directory);
        self.theme_choice = self
            .theme_choices
            .iter()
            .find(|choice| choice.id == id)
            .cloned();
        self.update_cover_background();

        Ok(())
    }

    /// Re-reads the folder; a broken current theme falls back to violet.
    fn reload_theme(&mut self) {
        let directory = paths::themes_dir();
        theme::ensure_builtin_themes(&directory);
        self.theme_choices = theme::load_choices(&directory);
        let id = self.settings.theme.clone();

        if let Err(error) = self.apply_theme(&id) {
            self.palette = theme::fallback_palette();
            self.theme = theme::iced_theme(&self.palette);
            self.background = theme::BackgroundSpec::solid();
            self.background_handle = None;
            self.cover_color = None;
            self.layout = theme::ThemeLayout::default();
            self.player_bar = theme::ThemePlayerBar::default();
            self.theme_choice = self
                .theme_choices
                .iter()
                .find(|choice| choice.id == "violet-night")
                .cloned();
            self.error = Some(error);
        }
    }

    fn update_cover_background(&mut self) {
        self.cover_color = None;
        self.cover_handle = None;

        let Some(track) = &self.current else {
            return;
        };
        let Some(cover) = track.cover_ref.as_deref() else {
            return;
        };

        match self.background.kind {
            theme::BackgroundKind::CoverColor => {
                self.cover_color = average_cover_color(Path::new(cover));
            }
            theme::BackgroundKind::CoverBlur => {
                self.cover_handle = blurred_cover(Path::new(cover));
            }
            _ => {}
        }
    }

    fn update_tray_title(&self) {
        let Some(tray) = &self.tray else {
            return;
        };

        let title = self
            .current
            .as_ref()
            .map(|track| tray_menu_title(&track.title, &track.artist))
            .unwrap_or_else(|| String::from("—"));
        tray.set_title(title);
    }

    /// Track-change notification: off by default and never during game mode.
    fn show_notification(&mut self) {
        if !self.settings.notifications || self.game_mode {
            return;
        }

        let Some(track) = &self.current else {
            return;
        };

        // Repeat one is not a track change.
        if self.notified_path.as_deref() == Some(track.path.as_str()) {
            return;
        }

        let cover = track
            .cover_ref
            .as_deref()
            .map(std::path::Path::new)
            .filter(|path| path.is_file());
        let artist = if track.artist.is_empty() {
            self.t(Key::UnknownArtist)
        } else {
            track.artist.as_str()
        };
        let shown_title = track.title.clone();
        let path = track.path.clone();

        match crate::system::notify::show(&shown_title, artist, cover) {
            Ok(()) => {
                log::info!("notification: shown for {shown_title}");
                self.notified_path = Some(path);
            }
            Err(error) => log::warn!("notification: {error}"),
        }
    }

    /// Polls the foreground window every couple of seconds; the button
    /// overrides the result until the detected state changes.
    fn check_game_mode(&mut self) {
        if self.last_game_check.elapsed() < Duration::from_secs(2) {
            return;
        }

        self.last_game_check = Instant::now();
        let detected = game_mode::foreground().is_some_and(|foreground| {
            game_mode::is_game(
                &foreground.process,
                foreground.fullscreen,
                &self.settings.game_white_list,
                &self.settings.game_black_list,
            )
        }) || game_mode::running_whitelisted(&self.settings.game_white_list);

        if detected != self.game_detected {
            self.game_detected = detected;
            self.game_manual = None;
        }

        let enabled = self.game_manual.unwrap_or(detected);
        self.apply_game_mode(enabled);
    }

    fn apply_game_mode(&mut self, enabled: bool) {
        if self.game_mode == enabled {
            return;
        }

        self.game_mode = enabled;
        log::info!("game mode: {}", if enabled { "on" } else { "off" });
        self.send(Command::SetGameMode(enabled));

        if let Some(library) = &self.library {
            library.set_scan_paused(enabled);
        }
    }

    fn close_search(&mut self) {
        self.search_open = false;
        self.search_focused = false;
        self.search.clear();
        self.search_results.clear();
        self.search_generation = self.search_generation.wrapping_add(1);
    }

    fn apply_search_results(&mut self, generation: u64, rows: Vec<Track>) {
        if generation == self.search_generation {
            self.search_results = rows;
        }
    }

    fn query_tracks(&self) {
        if let Some(library) = &self.library {
            library.tracks(library_request(self.sort, self.descending));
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
        let tracks = self.queue_tracks(&self.tracks);
        let start = queue_start(&self.tracks, index);

        if start >= tracks.len() {
            return;
        }

        self.queue = self.tracks.clone();
        self.send(Command::SetQueue { tracks, start });
    }

    fn play_queue_index(&mut self, index: usize) {
        let tracks = self.queue_tracks(&self.queue);
        let start = queue_start(&self.queue, index);

        if start >= tracks.len() {
            return;
        }

        self.send(Command::SetQueue { tracks, start });
    }

    fn queue_tracks(&self, tracks: &[Track]) -> Vec<QueueTrack> {
        tracks
            .iter()
            .filter(|track| !track.missing)
            .map(to_queue_track)
            .collect()
    }

    /// Adds files from a second launch or a window drop to the queue end.
    ///
    /// The library resolves them against the whole database: the visible
    /// `tracks` list is filtered by the active search and would turn a known
    /// file into a nameless row.
    fn append_paths(&mut self, paths: Vec<String>) {
        if paths.is_empty() {
            return;
        }

        match &self.library {
            Some(library) => library.resolve_paths(paths),
            None => {
                let tracks = paths.iter().map(|path| minimal_track(path)).collect();
                self.enqueue_tracks(tracks);
            }
        }
    }

    fn adopt_resolved_paths(&mut self, paths: Vec<(String, Option<Track>)>) {
        let tracks = paths
            .into_iter()
            .map(|(path, track)| track.unwrap_or_else(|| minimal_track(&path)))
            .collect();
        self.enqueue_tracks(tracks);
    }

    fn enqueue_tracks(&mut self, tracks: Vec<Track>) {
        if tracks.is_empty() {
            return;
        }

        let queue_tracks = tracks.iter().map(to_queue_track).collect();
        self.send(Command::Enqueue {
            tracks: queue_tracks,
        });
        self.queue.extend(tracks);
    }

    fn find_track(&self, path: &str) -> Option<&Track> {
        self.tracks
            .iter()
            .chain(self.favorites.iter())
            .chain(self.playlist_tracks.iter())
            .chain(self.queue.iter())
            .find(|track| track.path == path)
            .or_else(|| self.current.as_ref().filter(|track| track.path == path))
    }

    fn apply_track_update(&mut self, track: Track) {
        let path = track.path.clone();

        for item in self.tracks.iter_mut().chain(self.queue.iter_mut()) {
            if item.path == path {
                *item = track.clone();
            }
        }

        for item in self
            .playlist_tracks
            .iter_mut()
            .chain(self.favorites.iter_mut())
        {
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
        self.send(Command::SetDisliked {
            path: PathBuf::from(&track.path),
            disliked: track.disliked,
        });

        if let Some(gain) = track.replay_gain {
            self.send(Command::SetReplayGain {
                path: PathBuf::from(&track.path),
                gain,
                peak: track.replay_peak.unwrap_or(0.0),
            });
        }
    }

    fn request_lyrics(&mut self) -> Option<Task<Message>> {
        let track = self.current.clone()?;

        if self.lyrics_track.as_deref() == Some(track.path.as_str()) {
            return None;
        }

        self.lyrics_track = Some(track.path.clone());
        self.lyrics = None;
        self.lyric_line = None;

        let path = PathBuf::from(&track.path);
        let manual = track.lyrics_path.as_ref().map(PathBuf::from);

        Some(Task::perform(
            async move {
                let doc = lyrics::load(&path, manual.as_deref());
                (path.to_string_lossy().into_owned(), doc)
            },
            |(path, doc)| Message::LyricsLoaded { path, doc },
        ))
    }

    fn sync_lyrics(&mut self) -> Option<Task<Message>> {
        let index = {
            let doc = self.lyrics.as_ref()?;

            if doc.lines.is_empty() {
                return None;
            }

            let position = self
                .playback
                .as_ref()
                .map(|state| state.position)
                .unwrap_or_default();

            lyrics::line_at(&doc.lines, position)
        };

        if index == self.lyric_line {
            return None;
        }

        self.lyric_line = index;
        let index = index?;

        Some(iced::widget::operation::scroll_to(
            self.lyrics_scroll.clone(),
            iced::widget::scrollable::AbsoluteOffset {
                x: Some(0.0),
                y: Some((index as f32 * 24.0 - 60.0).max(0.0)),
            },
        ))
    }

    fn drain_events(&mut self) {
        let mut audio_events = Vec::new();

        if let Some(engine) = &self.engine {
            while let Ok(event) = engine.events().try_recv() {
                audio_events.push(event);
            }
        }

        for event in audio_events {
            match event {
                AudioEvent::State(state) => self.playback = Some(state),
                AudioEvent::TrackChanged { path, .. } => {
                    let path = path.to_string_lossy().into_owned();
                    let found = self.find_track(&path).cloned();
                    self.current = found;
                    self.update_tray_title();
                    self.update_cover_background();
                    self.show_notification();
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
                AudioEvent::ReplayGain { path, gain, peak } => {
                    if let Some(library) = &self.library {
                        library.set_replay_gain(path.to_string_lossy().into_owned(), gain, peak);
                    }
                }
                AudioEvent::Error(error) => self.error = Some(error),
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
                LibraryEvent::ResolvedPaths(paths) => self.adopt_resolved_paths(paths),
                LibraryEvent::SearchResults { generation, rows } => {
                    self.apply_search_results(generation, rows);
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

                    if let Some(library) = &self.library {
                        if let Some(id) = self.active_playlist {
                            library.playlist_tracks(id);
                        }

                        if self.screen == Screen::Favorites {
                            library.favorites();
                        }
                    }
                }
                LibraryEvent::Duplicates(_) => {}
                LibraryEvent::Favorites(tracks) => self.favorites = tracks,
                LibraryEvent::TrackUpdated(track) => self.apply_track_update(*track),
                LibraryEvent::Playlists(playlists) => {
                    let active_exists = self
                        .active_playlist
                        .is_some_and(|id| playlists.iter().any(|playlist| playlist.id == id));
                    self.playlist_choices = playlists
                        .iter()
                        .map(|playlist| PlaylistChoice {
                            id: playlist.id,
                            name: playlist.name.clone(),
                        })
                        .collect();
                    self.playlists = playlists;

                    if self.active_playlist.is_some() && !active_exists {
                        self.active_playlist = None;
                        self.screen = Screen::Library;
                    }
                }
                LibraryEvent::PlaylistCreated(id) => {
                    let name = std::mem::take(&mut self.new_playlist);
                    self.playlist_name = name;
                    self.active_playlist = Some(id);
                    self.screen = Screen::Playlist(id);

                    if let Some(path) = self.pending_add.take()
                        && let Some(library) = &self.library
                    {
                        library.add_to_playlist(id, path);
                    }

                    if let Some(library) = &self.library {
                        library.playlist_tracks(id);
                    }
                }
                LibraryEvent::PlaylistTracks { id, tracks } => {
                    if self.active_playlist == Some(id) {
                        self.playlist_tracks = tracks;
                    }
                }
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
                self.save_settings();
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

    /// Reads the live geometry first: the window is destroyed by the cross, by
    /// the tray collapse and by quitting from the tray menu.
    fn begin_close(&mut self, request: CloseRequest) -> Task<Message> {
        let Some(id) = self.window else {
            return match request {
                CloseRequest::Quit => self.exit(),
                CloseRequest::ToTray => Task::none(),
            };
        };

        if let Some(pending) = self.pending_close.as_mut() {
            pending.retarget(request);
            return Task::none();
        }

        self.pending_close = Some(PendingClose {
            id,
            request,
            size: None,
            position: None,
            maximized: None,
            minimized: None,
        });

        Task::batch([
            window::size(id).map(Message::SnapshotSize),
            window::position(id).map(Message::SnapshotPosition),
            window::is_maximized(id).map(Message::SnapshotMaximized),
            window::is_minimized(id).map(Message::SnapshotMinimized),
        ])
    }

    fn finish_close_when_ready(&mut self) -> Task<Message> {
        if self.pending_close.as_ref().is_some_and(PendingClose::ready) {
            self.finish_close()
        } else {
            Task::none()
        }
    }

    fn finish_close(&mut self) -> Task<Message> {
        let Some(close) = self.pending_close.take() else {
            return Task::none();
        };

        if let (Some(size), Some(position), Some(maximized), Some(minimized)) =
            (close.size, close.position, close.maximized, close.minimized)
        {
            self.settings.remember_window(
                size.width,
                size.height,
                position.map(|point| (point.x, point.y)),
                maximized,
                minimized == Some(true),
            );
        }

        match close.request {
            CloseRequest::Quit => self.exit(),
            CloseRequest::ToTray => {
                self.save_settings();
                self.window = None;
                self.tray_mode = true;
                window::close(close.id)
            }
        }
    }

    fn exit(&mut self) -> Task<Message> {
        self.save_settings();
        self.library = None;
        self.engine = None;
        self.tray = None;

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
        window::close_requests().map(Message::CloseRequested),
    ];

    if app.settings.hotkeys {
        subscriptions.push(iced::keyboard::listen().map(Message::Key));
    }

    subscriptions.push(iced::event::listen_with(
        |event, _status, _window| match event {
            iced::Event::Window(iced::window::Event::FileDropped(path)) => {
                Some(Message::FileDropped(path))
            }
            iced::Event::Window(iced::window::Event::Resized(size)) => {
                Some(Message::WindowResized(size))
            }
            iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                Some(Message::PointerMoved(position))
            }
            _ => None,
        },
    ));

    if app.drag.is_some() {
        // A release outside the dragged row must still finish the reorder.
        subscriptions.push(iced::event::listen_with(
            |event, _status, _window| match event {
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                    iced::mouse::Button::Left,
                )) => Some(Message::PlaylistReleased),
                _ => None,
            },
        ));
    }

    if app.screen == Screen::NowPlaying && app.window.is_some() && !app.game_mode {
        subscriptions.push(iced::time::every(Duration::from_millis(33)).map(|_| Message::Spectrum));
    }

    Subscription::batch(subscriptions)
}

fn view(app: &App, _window: window::Id) -> Element<'_, Message> {
    let content = if app.onboarding {
        onboarding_view(app)
    } else {
        match app.screen {
            Screen::Library => library_view(app),
            Screen::Favorites => favorites_view(app),
            Screen::Playlist(_) => playlist_view(app),
            Screen::NowPlaying => now_playing_view(app),
            Screen::Queue => queue_view(app),
            Screen::Settings => settings_view(app),
        }
    };

    let content: Element<'_, Message> = if app.search_open {
        // A click anywhere in the content closes the panel and still reaches
        // the widget below it.
        mouse_area(content).on_press(Message::SearchClosed).into()
    } else {
        content
    };

    let mut layout = column![title_bar(app)]
        .spacing(14)
        .padding(14)
        .width(Fill)
        .height(Fill);

    if app.search_open {
        layout = layout.push(search_panel(app));
    }

    if let Some(error) = &app.error {
        layout = layout.push(error_banner(app, error));
    }

    let column = layout.push(content).push(player_bar(app));

    let base: Element<'_, Message> = container(column).width(Fill).height(Fill).into();

    let mut layers = Stack::new()
        .push(background_layer(app))
        .push(base)
        .push(resize_overlay());

    if app.dialog.is_some() {
        layers = layers.push(dialog_layer(app));
    }

    if app.track_menu.is_some() {
        layers = layers.push(track_menu_layer(app));
    }

    if app.playlist_menu.is_some() {
        layers = layers.push(playlist_menu_layer(app));
    }

    layers.width(Fill).height(Fill).into()
}

fn dialog_layer(app: &App) -> Element<'_, Message> {
    let Some(dialog) = &app.dialog else {
        return Space::new().into();
    };

    let title = match dialog {
        Dialog::Delete { .. } => app.t(Key::DeletePlaylistTitle),
        Dialog::Rename { .. } => app.t(Key::Rename),
        Dialog::Create { .. } => app.t(Key::CreatePlaylistFromMenu),
    };

    let confirm = match dialog {
        Dialog::Delete { .. } => app.t(Key::Delete),
        Dialog::Rename { .. } => app.t(Key::Rename),
        Dialog::Create { .. } => app.t(Key::Create),
    };

    let (value, hint) = match dialog {
        Dialog::Delete { name, .. } => (
            format!("{} «{name}»?", app.t(Key::DeletePlaylistTitle)),
            app.t(Key::DeletePlaylistNote).to_owned(),
        ),
        Dialog::Rename { text, .. } => (text.clone(), String::new()),
        Dialog::Create { text, .. } => (text.clone(), String::new()),
    };

    let mut body = column![text(title).size(17)].spacing(12).width(Fill);

    if matches!(dialog, Dialog::Delete { .. }) {
        body = body.push(text(value).size(13));
        body = body.push(text(hint).size(12).color(app.palette.muted));
    } else {
        body = body.push(
            text(app.t(Key::PlaylistName))
                .size(12)
                .color(app.palette.muted),
        );
        body = body.push(
            text_input(app.t(Key::PlaylistName), &value)
                .id("dialog-input")
                .on_input(Message::DialogText)
                .on_submit(Message::DialogConfirm)
                .padding(10)
                .style(theme::search(&app.palette)),
        );
    }

    body = body.push(
        row![
            button(text(app.t(Key::Cancel)).size(13))
                .on_press(Message::DialogCancel)
                .padding([8, 14])
                .style(theme::ghost_button(&app.palette)),
            button(text(confirm).size(13))
                .on_press(Message::DialogConfirm)
                .padding([8, 14])
                .style(theme::accent_button(&app.palette)),
        ]
        .spacing(8),
    );

    let panel = container(body)
        .width(Length::Fixed(420.0))
        .padding(20)
        .style(theme::panel(&app.palette));

    let backdrop = container(
        container(panel)
            .center_x(Fill)
            .center_y(Fill)
            .width(Fill)
            .height(Fill),
    )
    .width(Fill)
    .height(Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.55,
        })),
        ..container::Style::default()
    });

    mouse_area(backdrop).on_press(Message::DialogCancel).into()
}

/// Program that boots a headless application for GUI tests.
pub struct HeadlessProgram;

impl iced::Program for HeadlessProgram {
    type State = App;
    type Message = Message;
    type Theme = Theme;
    type Renderer = iced::Renderer;
    type Executor = iced::executor::Default;

    fn name() -> &'static str {
        "opsm"
    }

    fn boot(&self) -> (App, Task<Message>) {
        (App::for_tests(), Task::none())
    }

    fn settings(&self) -> iced::Settings {
        iced::Settings::default()
    }

    fn window(&self) -> Option<window::Settings> {
        None
    }

    fn update(&self, app: &mut App, message: Message) -> Task<Message> {
        update(app, message)
    }

    fn view<'a>(&self, app: &'a App, id: window::Id) -> Element<'a, Message> {
        view(app, id)
    }

    fn theme(&self, app: &App, _: window::Id) -> Option<Theme> {
        Some(app.theme.clone())
    }
}

/// Creates the program used by headless GUI tests.
pub fn program() -> HeadlessProgram {
    HeadlessProgram
}

/// Paints the theme background under the interface.
fn background_layer(app: &App) -> Element<'_, Message> {
    use iced::gradient::{Gradient, Linear};

    let window = app.palette.window;
    let panel = app.palette.panel;
    let dim = app.background.dim;
    let stretch = app.background.stretch;

    match app.background.kind {
        theme::BackgroundKind::Solid => container(space())
            .width(Fill)
            .height(Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(window)),
                ..container::Style::default()
            })
            .into(),
        theme::BackgroundKind::Gradient => container(space())
            .width(Fill)
            .height(Fill)
            .style(move |_| container::Style {
                background: Some(Background::Gradient(Gradient::Linear(
                    Linear::new(std::f32::consts::FRAC_PI_2)
                        .add_stop(0.0, window)
                        .add_stop(1.0, panel),
                ))),
                ..container::Style::default()
            })
            .into(),
        theme::BackgroundKind::CoverColor => container(space())
            .width(Fill)
            .height(Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(app.cover_color.unwrap_or(window))),
                ..container::Style::default()
            })
            .into(),
        theme::BackgroundKind::Image | theme::BackgroundKind::CoverBlur => {
            let handle = match app.background.kind {
                theme::BackgroundKind::Image => app.background_handle.as_ref(),
                _ => app.cover_handle.as_ref(),
            };

            let Some(handle) = handle else {
                return container(space())
                    .width(Fill)
                    .height(Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(panel)),
                        ..container::Style::default()
                    })
                    .into();
            };

            let mut layers =
                Stack::new().push(image(handle.clone()).width(Fill).height(Fill).content_fit(
                    if stretch {
                        ContentFit::Fill
                    } else {
                        ContentFit::Cover
                    },
                ));

            let dim = if app.background.kind == theme::BackgroundKind::CoverBlur {
                dim.max(0.25)
            } else {
                dim
            };

            if dim > 0.0 {
                layers =
                    layers.push(container(space()).width(Fill).height(Fill).style(move |_| {
                        container::Style {
                            background: Some(Background::Color(Color::from_rgba(
                                0.0, 0.0, 0.0, dim,
                            ))),
                            ..container::Style::default()
                        }
                    }));
            }

            layers.width(Fill).height(Fill).into()
        }
    }
}

fn background_for(
    file: Option<&theme::ThemeFile>,
    directory: &Path,
) -> (theme::BackgroundSpec, Option<image::Handle>) {
    let Some(file) = file else {
        return (theme::BackgroundSpec::solid(), None);
    };

    let background = file.background(directory);
    let handle = background
        .image
        .as_ref()
        .filter(|path| path.is_file())
        .map(image::Handle::from_path);

    (background, handle)
}

fn average_cover_color(path: &Path) -> Option<Color> {
    let cover = ::image::open(path).ok()?;
    let pixel = cover
        .resize(1, 1, ::image::imageops::FilterType::Nearest)
        .to_rgba8();
    let [red, green, blue, _] = pixel.get_pixel(0, 0).0;

    Some(Color::from_rgb8(red, green, blue))
}

/// Blurred copy of the cover for the `cover_blur` background.
fn blurred_cover(path: &Path) -> Option<image::Handle> {
    let cover = ::image::open(path).ok()?;
    let rgba = cover
        .resize(960, 540, ::image::imageops::FilterType::Triangle)
        .to_rgba8();
    let blurred = ::image::imageops::blur(&rgba, 24.0);

    let key = {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        path.hash(&mut hasher);
        hasher.finish()
    };
    let file = paths::data_dir().join(format!("cover-blur-{key:016x}.png"));
    blurred.save(&file).ok()?;

    Some(image::Handle::from_path(file))
}

fn resize_overlay() -> Element<'static, Message> {
    use iced::mouse::Interaction;

    let zone = |direction: window::Direction,
                width: Length,
                height: Length,
                cursor: Interaction|
     -> Element<'static, Message> {
        mouse_area(container(space()).width(width).height(height))
            .on_press(Message::StartResize(direction))
            .interaction(cursor)
            .into()
    };

    column![
        row![
            zone(
                window::Direction::NorthWest,
                Length::Fixed(12.0),
                Length::Fixed(6.0),
                Interaction::ResizingDiagonallyDown
            ),
            zone(
                window::Direction::North,
                Fill,
                Length::Fixed(6.0),
                Interaction::ResizingVertically
            ),
            zone(
                window::Direction::NorthEast,
                Length::Fixed(12.0),
                Length::Fixed(6.0),
                Interaction::ResizingDiagonallyUp
            ),
        ]
        .width(Fill),
        row![
            zone(
                window::Direction::West,
                Length::Fixed(6.0),
                Fill,
                Interaction::ResizingHorizontally
            ),
            space::horizontal(),
            zone(
                window::Direction::East,
                Length::Fixed(6.0),
                Fill,
                Interaction::ResizingHorizontally
            ),
        ]
        .width(Fill)
        .height(Fill),
        row![
            zone(
                window::Direction::SouthWest,
                Length::Fixed(12.0),
                Length::Fixed(6.0),
                Interaction::ResizingDiagonallyUp
            ),
            zone(
                window::Direction::South,
                Fill,
                Length::Fixed(6.0),
                Interaction::ResizingVertically
            ),
            zone(
                window::Direction::SouthEast,
                Length::Fixed(12.0),
                Length::Fixed(6.0),
                Interaction::ResizingDiagonallyDown
            ),
        ]
        .width(Fill),
    ]
    .width(Fill)
    .height(Fill)
    .into()
}

fn error_banner<'a>(app: &'a App, error: &'a str) -> Element<'a, Message> {
    container(
        row![
            text(error).size(13).width(Fill),
            button(icons::icon(Icon::Close, app.palette.muted, 12.0))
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
    let search: Element<'_, Message> = if app.search_open {
        let field = text_input(app.t(Key::SearchPlaceholder), &app.search)
            .id("search")
            .on_input(Message::SearchChanged)
            .padding(12)
            .width(Fill)
            .style(theme::search(&app.palette));
        let close = container(
            button(icons::icon(Icon::Close, app.palette.muted, 16.0))
                .on_press(Message::SearchClosed)
                .padding(8)
                .style(theme::ghost_button(&app.palette)),
        )
        .id(Id::new("search-close"));

        row![field, close]
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Fill)
            .into()
    } else {
        let toggle = container(
            button(icons::icon(Icon::Search, app.palette.muted, 16.0))
                .on_press(Message::SearchToggled)
                .padding([6, 12])
                .style(theme::ghost_button(&app.palette)),
        )
        .id(Id::new("search-toggle"));

        row![toggle, space::horizontal()].width(Fill).into()
    };

    let window_buttons = row![
        window_button(app, "window-minimize", Icon::Minimize, Message::Minimize),
        window_button(app, "window-maximize", Icon::Maximize, Message::Maximize),
        window_button(app, "window-close", Icon::Close, Message::CloseApp),
    ]
    .spacing(6);

    let grip = mouse_area(
        container(icons::icon(Icon::Grip, app.palette.muted, 16.0))
            .padding([10, 6])
            .center_y(Length::Fixed(40.0)),
    )
    .interaction(iced::mouse::Interaction::Grab)
    .on_press(Message::WindowDrag);

    row![grip, search, window_buttons]
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Fill)
        .into()
}

fn search_panel(app: &App) -> Element<'_, Message> {
    let body: Element<'_, Message> = if app.search_results.is_empty() {
        let hint = if app.search.trim().is_empty() {
            Key::SearchHint
        } else {
            Key::NoTracks
        };
        container(text(app.t(hint)).size(13)).padding(12).into()
    } else {
        let mut rows = column![].spacing(2);
        for (index, track) in app.search_results.iter().enumerate() {
            rows = rows.push(search_result_row(app, index, track));
        }
        let rows_height = (app.search_results.len() as f32 * 56.0).min(360.0);
        scrollable(rows).height(Length::Fixed(rows_height)).into()
    };

    container(body)
        .padding(8)
        .width(Fill)
        .style(theme::panel(&app.palette))
        .into()
}

fn search_result_row<'a>(app: &'a App, index: usize, track: &'a Track) -> Element<'a, Message> {
    let duration = format_duration(track.duration_ms);

    container(
        button(
            row![
                cover(app, track, 28.0),
                column![
                    text(&track.title).size(13).width(Fill),
                    text(&track.artist).size(11).width(Fill),
                ]
                .spacing(2)
                .width(Fill),
                text(duration).size(11),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .width(Fill),
        )
        .on_press(Message::SearchResultPressed(index))
        .padding([6, 8])
        .width(Fill)
        .style(theme::ghost_button(&app.palette)),
    )
    .into()
}

fn window_button<'a>(
    app: &'a App,
    id: &'static str,
    icon: Icon,
    message: Message,
) -> Element<'a, Message> {
    container(
        button(icons::icon(icon, app.palette.text, 16.0))
            .on_press(message)
            .padding([6, 12])
            .style(theme::ghost_button(&app.palette)),
    )
    .id(Id::new(id))
    .into()
}

fn library_view(app: &App) -> Element<'_, Message> {
    let main = column![library_header(app), tabs(app), library_content(app),]
        .spacing(14)
        .width(Fill)
        .height(Fill);

    with_sidebar(app, main.into())
}

fn has_column(app: &App, name: &str) -> bool {
    app.layout.columns.iter().any(|column| column == name)
}

fn nav_glyph(label: Key) -> Icon {
    match label {
        Key::Library => Icon::Library,
        Key::Queue => Icon::Queue,
        Key::Settings => Icon::Settings,
        Key::Favorites => Icon::Favorites,
        _ => Icon::Music,
    }
}

fn nav_content(app: &App, icons_mode: bool, label: Key, active: bool) -> Element<'_, Message> {
    if icons_mode {
        icons::icon(
            nav_glyph(label),
            if active {
                app.palette.accent
            } else {
                app.palette.text
            },
            20.0,
        )
        .into()
    } else {
        text(app.t(label)).size(15).into()
    }
}

fn sidebar(app: &App) -> Element<'_, Message> {
    let narrow = app.window_size.width < SIDEBAR_ICONS_MAX_WIDTH;
    let icons = app.layout.sidebar_mode == "icons" || (narrow && !app.sidebar_open);

    let nav = |label: Key, screen: Screen| -> Element<'_, Message> {
        let active = app.screen == screen;
        let content = nav_content(app, icons, label, active);

        button(content)
            .on_press(Message::ScreenSelected(screen))
            .padding(if icons { [10, 10] } else { [10, 14] })
            .width(Fill)
            .style(theme::tab(&app.palette, active))
            .into()
    };

    let count = format!("{} {}", app.tracks.len(), app.t(Key::Tracks));
    let mut items = column![].spacing(8).width(Fill).height(Fill);

    if !icons {
        items = items.push(text("OPSM").size(26));
        items = items.push(space::vertical().height(18));
    }

    items = items.push(nav(Key::Library, Screen::Library));
    items = items.push(
        button(nav_content(
            app,
            icons,
            Key::Favorites,
            app.screen == Screen::Favorites,
        ))
        .on_press(Message::OpenFavorites)
        .padding(if icons { [10, 10] } else { [10, 14] })
        .width(Fill)
        .style(theme::tab(&app.palette, app.screen == Screen::Favorites)),
    );
    items = items.push(nav(Key::Queue, Screen::Queue));
    items = items.push(nav(Key::Settings, Screen::Settings));

    if narrow {
        // The icon rail hides the playlist list, so it gets an explicit button
        // that opens the same list as a drawer inside the sidebar.
        items = items.push(
            button(icons::icon(
                Icon::ListMusic,
                if app.sidebar_open {
                    app.palette.accent
                } else {
                    app.palette.text
                },
                20.0,
            ))
            .on_press(Message::ToggleSidebar)
            .padding([10, 10])
            .width(Fill)
            .style(theme::tab(&app.palette, app.sidebar_open)),
        );
    }

    if !icons {
        let mut playlists = column![
            text(app.t(Key::Playlists))
                .size(13)
                .color(app.palette.muted)
        ]
        .spacing(4);

        for (index, playlist) in app.playlists.iter().enumerate() {
            let active = app.active_playlist == Some(playlist.id);
            let row = container(
                row![
                    playlist_icon(app, playlist, 32.0),
                    text(format!("{} ({})", playlist.name, playlist.tracks)).size(13),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([4, 8])
            .width(Fill)
            .style(theme::row(&app.palette, active));

            let row = mouse_area(row)
                .on_press(Message::PlaylistDragStart(playlist.id))
                .on_move(move |_| Message::PlaylistDragOver(index))
                .on_release(Message::PlaylistReleased)
                .on_right_press(Message::OpenPlaylistMenu(playlist.id));

            playlists = playlists.push(row);
        }

        playlists = playlists.push(
            text_input(app.t(Key::NewPlaylist), &app.new_playlist)
                .on_input(Message::NewPlaylistName)
                .on_submit(Message::CreatePlaylist)
                .padding(8)
                .style(theme::search(&app.palette)),
        );

        playlists = playlists.push(
            button(text(app.t(Key::Create)).size(13))
                .on_press(Message::CreatePlaylist)
                .padding([6, 10])
                .width(Fill)
                .style(theme::ghost_button(&app.palette)),
        );

        items = items.push(space::vertical().height(8));
        items = items.push(playlists);
        items = items.push(space::vertical());
        items = items.push(text(count).size(13).color(app.palette.muted));
    }

    container(items)
        .id(Id::new("sidebar"))
        .width(if icons { 72.0 } else { 215.0 })
        .height(Fill)
        .padding(if icons { 10 } else { 16 })
        .style(theme::panel(&app.palette))
        .into()
}

/// Четыре обложки, своя картинка или заглушка с нотой.
fn playlist_icon<'a>(app: &'a App, playlist: &PlaylistSummary, size: f32) -> Element<'a, Message> {
    if let Some(path) = &playlist.icon_path {
        return image(image::Handle::from_path(path))
            .width(size)
            .height(size)
            .content_fit(ContentFit::Cover)
            .border_radius(6)
            .into();
    }

    match playlist.covers.len() {
        0 => placeholder(app, size),
        1 => image(image::Handle::from_path(&playlist.covers[0]))
            .width(size)
            .height(size)
            .content_fit(ContentFit::Cover)
            .border_radius(6)
            .into(),
        _ => {
            let gap = 2.0;
            let cell = (size - gap) / 2.0;
            let mut grid = column![].spacing(gap);

            for pair in playlist.covers.chunks(2) {
                let mut line = row![].spacing(gap);
                for path in pair {
                    line = line.push(
                        image(image::Handle::from_path(path))
                            .width(cell)
                            .height(cell)
                            .content_fit(ContentFit::Cover)
                            .border_radius(3),
                    );
                }
                if pair.len() == 1 {
                    line = line.push(placeholder(app, cell));
                }
                grid = grid.push(line);
            }

            grid.into()
        }
    }
}

fn playlist_menu<'a>(app: &'a App, id: i64, has_icon: bool) -> Element<'a, Message> {
    let item = |icon: Icon, label: String, message: Message| -> Element<'a, Message> {
        button(
            row![
                icons::icon(icon, app.palette.text, 15.0),
                text(label).size(13),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .on_press(message)
        .padding([7, 10])
        .width(Fill)
        .style(theme::ghost_button(&app.palette))
        .into()
    };

    let mut menu = column![]
        .spacing(2)
        .width(Length::Fixed(220.0))
        .push(item(
            Icon::Pencil,
            app.t(Key::Rename).to_owned(),
            Message::RenamePlaylistRequested(id),
        ))
        .push(item(
            Icon::Trash,
            app.t(Key::Delete).to_owned(),
            Message::DeletePlaylistRequested(id),
        ))
        .push(item(
            Icon::Image,
            app.t(Key::ChangeIcon).to_owned(),
            Message::PickPlaylistIcon(id),
        ));

    if has_icon {
        menu = menu.push(item(
            Icon::Close,
            app.t(Key::ResetIcon).to_owned(),
            Message::ResetPlaylistIcon(id),
        ));
    }

    container(menu)
        .padding(6)
        .style(theme::panel(&app.palette))
        .into()
}

fn favorites_view(app: &App) -> Element<'_, Message> {
    saved_view(app, app.t(Key::Favorites).to_owned(), &app.favorites, None)
}
fn playlist_view(app: &App) -> Element<'_, Message> {
    let title = app
        .active_playlist
        .and_then(|id| app.playlists.iter().find(|playlist| playlist.id == id))
        .map(|playlist| playlist.name.clone())
        .unwrap_or_else(|| app.t(Key::Playlists).to_owned());

    saved_view(app, title, &app.playlist_tracks, app.active_playlist)
}

fn saved_view<'a>(
    app: &'a App,
    title: String,
    tracks: &'a [Track],
    playlist: Option<i64>,
) -> Element<'a, Message> {
    let count = format!("{}: {}", app.t(Key::Tracks), tracks.len());

    let mut header = row![
        text(title).size(38),
        space::horizontal(),
        text(count).size(13).color(app.palette.muted)
    ];

    if playlist.is_some() {
        let rename = text_input(app.t(Key::PlaylistName), &app.playlist_name)
            .on_input(Message::PlaylistNameChanged)
            .on_submit(Message::RenamePlaylist)
            .padding(8)
            .width(Length::Fixed(220.0))
            .style(theme::search(&app.palette));

        header = header.push(rename);
        header = header.push(
            button(text(app.t(Key::Rename)).size(13))
                .on_press(Message::RenamePlaylist)
                .padding([8, 12])
                .style(theme::ghost_button(&app.palette)),
        );
        header = header.push(
            button(text(if app.delete_armed {
                format!("{}?", app.t(Key::Delete))
            } else {
                app.t(Key::Delete).to_owned()
            }))
            .on_press(Message::DeletePlaylist)
            .padding([8, 12])
            .style(theme::ghost_button(&app.palette)),
        );
    }

    let header = header.spacing(10).align_y(Alignment::Center);

    let body = track_table(
        app,
        tracks,
        if playlist.is_some() {
            ListKind::Playlist
        } else {
            ListKind::Favorites
        },
    );

    let main = column![header, body].spacing(14).width(Fill).height(Fill);

    with_sidebar(app, main.into())
}

fn library_header(app: &App) -> Element<'_, Message> {
    let title = text(app.t(Key::Library)).size(38);

    let refresh = button(text(app.t(Key::Refresh)).size(14))
        .on_press(Message::Refresh)
        .padding([8, 16])
        .style(theme::ghost_button(&app.palette));

    let status = if let Some((done, total)) = app.scan {
        text(format!("{} {done}/{total}", app.t(Key::Scanning)))
            .size(13)
            .color(app.palette.muted)
    } else {
        text("").size(13)
    };

    row![title, space::horizontal(), status, refresh]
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
        Tab::All => track_table(app, &app.tracks, ListKind::Library),
        Tab::Albums => summary_table(app, &app.albums),
        Tab::Artists => summary_table(app, &app.artists),
        Tab::Genres => summary_table(app, &app.genres),
    };

    let mut right = column![].spacing(14);
    let wide = app.window_size.width >= RIGHT_CARD_MIN_WIDTH;

    if app.layout.now_playing_card && wide {
        right = right.push(now_playing_card(app));
    }

    let eq_visible = (app.layout.equalizer == "docked" || app.eq_open) && wide;

    if eq_visible {
        right = right.push(equalizer_card(app));
    }

    let show_card = wide && (app.layout.now_playing_card || eq_visible);

    if !show_card {
        return table;
    }

    row![table, container(scrollable(right)).width(300)]
        .spacing(14)
        .height(Fill)
        .into()
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PlaylistChoice {
    id: i64,
    name: String,
}

impl std::fmt::Display for PlaylistChoice {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.name)
    }
}

/// Which track list a row belongs to; decides how the context menu behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Library,
    Favorites,
    Playlist,
    Queue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuAction {
    ToggleFavorite,
    ToggleDisliked,
    AddToPlaylist(i64),
    RemoveFromPlaylist,
    RemoveFromQueue,
    DeleteFromLibrary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MenuEntry {
    icon: Icon,
    label: Key,
    action: MenuAction,
}

/// Builds the context-menu entries for a track row.
fn track_menu(kind: ListKind, track: &Track) -> Vec<MenuEntry> {
    let mut entries = vec![
        MenuEntry {
            icon: if track.favorite {
                Icon::HeartFilled
            } else {
                Icon::Heart
            },
            label: if track.favorite {
                Key::RemoveFromFavorites
            } else {
                Key::Like
            },
            action: MenuAction::ToggleFavorite,
        },
        MenuEntry {
            icon: Icon::ThumbsDown,
            label: if track.disliked {
                Key::ClearDislike
            } else {
                Key::Dislike
            },
            action: MenuAction::ToggleDisliked,
        },
    ];

    entries.push(MenuEntry {
        icon: Icon::ListMusic,
        label: Key::AddToPlaylist,
        action: MenuAction::AddToPlaylist(0),
    });

    match kind {
        ListKind::Library | ListKind::Favorites => entries.push(MenuEntry {
            icon: Icon::Trash,
            label: Key::DeleteFromLibrary,
            action: MenuAction::DeleteFromLibrary,
        }),
        ListKind::Playlist => entries.push(MenuEntry {
            icon: Icon::Close,
            label: Key::RemoveFromPlaylist,
            action: MenuAction::RemoveFromPlaylist,
        }),
        ListKind::Queue => entries.push(MenuEntry {
            icon: Icon::Close,
            label: Key::RemoveFromQueue,
            action: MenuAction::RemoveFromQueue,
        }),
    }

    entries
}

fn sort_header<'a>(
    app: &'a App,
    sortable: bool,
    key: SortKey,
    id: &'static str,
    label: &str,
    width: Length,
) -> Element<'a, Message> {
    let mut label = label.to_owned();
    if sortable && app.sort == key {
        label.push_str(if app.descending { " ↓" } else { " ↑" });
    }

    if !sortable {
        return container(text(label).size(13).color(app.palette.muted))
            .width(width)
            .into();
    }

    container(
        button(text(label).size(13).color(app.palette.muted))
            .on_press(Message::SortBy(key))
            .padding(0)
            .width(Fill)
            .style(theme::ghost_button(&app.palette)),
    )
    .id(Id::new(id))
    .width(width)
    .into()
}

fn track_table<'a>(app: &'a App, tracks: &'a [Track], kind: ListKind) -> Element<'a, Message> {
    let sortable = kind == ListKind::Library;
    let mut header = row![sort_header(
        app,
        sortable,
        SortKey::Title,
        "sort-title",
        app.t(Key::TrackTitle),
        Length::FillPortion(4),
    )];

    if has_column(app, "artist") {
        header = header.push(sort_header(
            app,
            sortable,
            SortKey::Artist,
            "sort-artist",
            app.t(Key::Artist),
            Length::FillPortion(2),
        ));
    }

    if has_column(app, "album") {
        header = header.push(sort_header(
            app,
            sortable,
            SortKey::Album,
            "sort-album",
            app.t(Key::Album),
            Length::FillPortion(3),
        ));
    }

    if has_column(app, "duration") {
        header = header.push(sort_header(
            app,
            sortable,
            SortKey::Duration,
            "sort-duration",
            app.t(Key::Duration),
            Length::Fixed(96.0),
        ));
    }

    let header = header.spacing(10).padding([0, 10]);

    let mut list = column![header].spacing(4).width(Fill);

    if tracks.is_empty() {
        let message = if kind == ListKind::Playlist {
            Key::EmptyPlaylist
        } else {
            Key::NoTracks
        };

        list = list.push(
            container(text(app.t(message)).size(15).color(app.palette.muted))
                .padding(24)
                .center_x(Fill),
        );
    }

    for (index, track) in tracks.iter().enumerate() {
        let play = match kind {
            ListKind::Library => Message::RowPressed(index),
            ListKind::Favorites => Message::FavoritePressed(index),
            ListKind::Playlist => Message::PlaylistPressed(index),
            ListKind::Queue => Message::QueuePressed(index),
        };

        list = list.push(track_row(app, index, track, play, kind));
    }

    container(scrollable(list))
        .width(Fill)
        .height(Fill)
        .padding(14)
        .style(theme::panel(&app.palette))
        .into()
}

fn track_row<'a>(
    app: &'a App,
    index: usize,
    track: &'a Track,
    message: Message,
    kind: ListKind,
) -> Element<'a, Message> {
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

    let (cover_size, title_size, meta_size, _row_gap, row_padding) =
        match app.layout.density.as_str() {
            "compact" => (28.0, 13.0, 11.0, 1.0, 4),
            "large" => (52.0, 17.0, 14.0, 4.0, 12),
            _ => (40.0, 15.0, 13.0, 2.0, 8),
        };

    let duration = format_duration(track.duration_ms);
    let title = if track.missing {
        track.path.rsplit(['\\', '/']).next().unwrap_or(&track.path)
    } else {
        track.title.as_str()
    };
    let artist = if track.missing {
        app.t(Key::FileMissing)
    } else if track.artist.is_empty() {
        app.t(Key::UnknownArtist)
    } else {
        track.artist.as_str()
    };

    let mut line = row![
        row![cover(app, track, cover_size), text(title).size(title_size)]
            .spacing(10)
            .width(Length::FillPortion(4)),
    ];

    if has_column(app, "artist") {
        line = line.push(
            text(artist)
                .size(meta_size)
                .color(app.palette.muted)
                .width(Length::FillPortion(2)),
        );
    }

    if has_column(app, "album") {
        line = line.push(
            text(if track.album.is_empty() {
                app.t(Key::UnknownAlbum)
            } else {
                &track.album
            })
            .size(meta_size)
            .color(app.palette.muted)
            .width(Length::FillPortion(3)),
        );
    }

    if has_column(app, "duration") {
        line = line.push(
            text(duration)
                .size(meta_size)
                .color(app.palette.muted)
                .width(Length::Fixed(96.0)),
        );
    }

    let line = line.spacing(10).align_y(Alignment::Center).width(Fill);

    let info = mouse_area(line)
        .on_press(message)
        .on_right_press(Message::OpenTrackMenu {
            kind,
            path: track.path.clone(),
            index,
            track: track.clone(),
        })
        .interaction(iced::mouse::Interaction::Pointer);

    container(info)
        .padding(row_padding)
        .width(Fill)
        .style(theme::row(&app.palette, playing))
        .into()
}

/// Places a menu layer at `origin` with a backdrop that closes it on an
/// outside click. The menu is the last child, so it takes the pointer first.
fn menu_stack<'a>(origin: iced::Point, content: Element<'a, Message>) -> Element<'a, Message> {
    let backdrop =
        mouse_area(container(Space::new()).width(Fill).height(Fill)).on_press(Message::CloseMenus);

    Stack::new()
        .push(backdrop)
        .push(
            column![
                Space::new().height(Length::Fixed(origin.y)),
                row![Space::new().width(Length::Fixed(origin.x)), content],
            ]
            .width(Fill)
            .height(Fill),
        )
        .into()
}

fn menu_origin(pointer: iced::Point, window: iced::Size, menu: iced::Size) -> iced::Point {
    const MARGIN: f32 = 8.0;

    let x = (window.width - menu.width - MARGIN).max(MARGIN);
    let y = (window.height - menu.height - MARGIN).max(MARGIN);

    iced::Point::new(pointer.x.clamp(MARGIN, x), pointer.y.clamp(MARGIN, y))
}

fn track_menu_layer(app: &App) -> Element<'_, Message> {
    let Some(menu) = &app.track_menu else {
        return Space::new().into();
    };

    let entries = track_menu(menu.kind, &menu.track);
    let submenu = app.menu_submenu.as_deref() == Some(menu.path.as_str());
    let width = MENU_WIDTH + 12.0 + if submenu { SUBMENU_WIDTH + 4.0 } else { 0.0 };
    let height = menu_height(entries.len()) + 12.0;
    let origin = menu_origin(menu.anchor, app.window_size, iced::Size::new(width, height));

    menu_stack(
        origin,
        menu_overlay(app, menu.kind, &menu.track, menu.index),
    )
}

/// The playlist right-click menu, anchored at the cursor.
fn playlist_menu_layer(app: &App) -> Element<'_, Message> {
    let Some(menu) = &app.playlist_menu else {
        return Space::new().into();
    };
    let Some(playlist) = app.playlists.iter().find(|playlist| playlist.id == menu.id) else {
        return Space::new().into();
    };

    let rows = if playlist.icon_path.is_some() { 4 } else { 3 };
    let height = menu_height(rows) + 12.0;
    let origin = menu_origin(
        menu.anchor,
        app.window_size,
        iced::Size::new(220.0 + 12.0, height),
    );

    menu_stack(
        origin,
        playlist_menu(app, playlist.id, playlist.icon_path.is_some()),
    )
}

fn menu_overlay<'a>(
    app: &'a App,
    kind: ListKind,
    track: &'a Track,
    index: usize,
) -> Element<'a, Message> {
    let entries = track_menu(kind, track);
    let height = menu_height(entries.len());
    let mut menu = column![].spacing(2).width(Length::Fixed(MENU_WIDTH));
    let mut add_row = 0usize;
    let submenu_open = app.menu_submenu.as_deref() == Some(track.path.as_str());

    for (row, entry) in entries.iter().enumerate() {
        let label = app.t(entry.label).to_owned();

        let item = button(
            row![
                icons::icon(entry.icon, app.palette.text, 15.0),
                text(label).size(13),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .on_press(menu_message(entry.action, track, index))
        .padding([7, 10])
        .width(Fill)
        .style(theme::ghost_button(&app.palette));

        if matches!(entry.action, MenuAction::AddToPlaylist(_)) {
            add_row = row;
            menu = menu.push(mouse_area(item).on_move({
                let path = track.path.clone();
                move |_| Message::MenuSubmenu(Some(path.clone()))
            }));
        } else {
            menu = menu.push(item);
        }
    }

    let main = container(
        scrollable(menu)
            .width(Length::Fixed(MENU_WIDTH))
            .height(Length::Fixed(height)),
    )
    .padding(6)
    .style(theme::panel(&app.palette));

    if !submenu_open {
        return main.into();
    }

    let mut list = column![].spacing(2).width(Length::Fixed(SUBMENU_WIDTH));
    for choice in &app.playlist_choices {
        list = list.push(
            button(text(choice.name.clone()).size(13))
                .on_press(Message::AddToPlaylist {
                    playlist_id: choice.id,
                    path: track.path.clone(),
                })
                .padding([7, 10])
                .width(Fill)
                .style(theme::ghost_button(&app.palette)),
        );
    }
    list = list.push(
        button(text(app.t(Key::CreatePlaylistFromMenu)).size(13))
            .on_press(Message::MenuCreatePlaylist(track.path.clone()))
            .padding([7, 10])
            .width(Fill)
            .style(theme::ghost_button(&app.palette)),
    );

    let submenu = column![
        Space::new()
            .height(add_row as f32 * MENU_ROW_HEIGHT)
            .width(Length::Fixed(0.0)),
        container(
            scrollable(list)
                .width(Length::Fixed(SUBMENU_WIDTH))
                .height(Length::Fixed(menu_height(app.playlist_choices.len() + 1))),
        )
        .padding(6)
        .style(theme::panel(&app.palette)),
    ];

    container(row![main, submenu].spacing(4)).into()
}

fn menu_message(action: MenuAction, track: &Track, index: usize) -> Message {
    match action {
        MenuAction::ToggleFavorite => Message::ToggleFavorite(track.path.clone()),
        MenuAction::ToggleDisliked => Message::ToggleDislike(track.path.clone()),
        MenuAction::AddToPlaylist(_) => Message::MenuSubmenu(Some(track.path.clone())),
        MenuAction::RemoveFromPlaylist => Message::RemoveFromPlaylist(track.path.clone()),
        MenuAction::RemoveFromQueue => Message::QueueRemove(index),
        MenuAction::DeleteFromLibrary => Message::DeleteFromLibrary(track.path.clone()),
    }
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
    let shuffle = app.playback.as_ref().is_some_and(|state| state.shuffle);
    let repeat = app
        .playback
        .as_ref()
        .map(|state| state.repeat)
        .unwrap_or_default();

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
                toggle_button(app, "now-shuffle", Icon::Shuffle, Message::Shuffle, shuffle),
                transport_button(app, "now-prev", Icon::Previous, Message::Previous),
                play_button(app, "now-play", playing),
                transport_button(app, "now-next", Icon::Next, Message::Next),
                repeat_button(app, "now-repeat", repeat),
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
    .id(Id::new("now-playing-card"))
    .into()
}

fn equalizer_card(app: &App) -> Element<'_, Message> {
    let mut sliders = row![].spacing(2).align_y(Alignment::End);

    for (index, frequency) in crate::audio::equalizer::BANDS.iter().enumerate() {
        let gain = app.settings.eq_gains.get(index).copied().unwrap_or(0.0);
        let label = if *frequency >= 1000.0 {
            format!("{}k", (*frequency / 1000.0) as u32)
        } else {
            format!("{}", *frequency as u32)
        };

        sliders = sliders.push(
            column![
                vertical_slider(-12.0..=12.0, gain, move |value| Message::EqBand(
                    index, value
                ))
                .height(90)
                .width(14),
                text(label).size(9).color(app.palette.muted),
            ]
            .spacing(2)
            .align_x(Alignment::Center)
            .width(Fill),
        );
    }

    let mut preset_names: Vec<String> =
        PRESETS.iter().map(|(name, _)| (*name).to_owned()).collect();
    preset_names.extend(app.settings.eq_presets.keys().cloned());

    let presets = pick_list(preset_names, None::<String>, Message::EqPreset)
        .placeholder(app.t(Key::EqPreset))
        .padding(5)
        .text_size(12)
        .width(Fill);

    let save = row![
        text_input(app.t(Key::EqPresetName), &app.eq_name)
            .on_input(Message::EqName)
            .on_submit(Message::EqSavePreset)
            .padding(6)
            .width(Fill)
            .style(theme::search(&app.palette)),
        button(icons::icon(Icon::Plus, app.palette.text, 14.0))
            .on_press(Message::EqSavePreset)
            .padding(6)
            .style(theme::ghost_button(&app.palette)),
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    container(
        column![
            row![
                text(app.t(Key::Equalizer)).size(16),
                space::horizontal(),
                button(text(app.t(Key::EqBypass)).size(11))
                    .on_press(Message::EqToggle)
                    .padding([4, 8])
                    .style(theme::tab(&app.palette, app.settings.eq_enabled)),
                button(icons::icon(Icon::Close, app.palette.muted, 13.0))
                    .on_press(Message::ToggleEq)
                    .padding(4)
                    .style(theme::ghost_button(&app.palette)),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            sliders,
            presets,
            save,
        ]
        .spacing(8),
    )
    .padding(14)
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
    let shuffle = app.playback.as_ref().is_some_and(|state| state.shuffle);
    let repeat = app
        .playback
        .as_ref()
        .map(|state| state.repeat)
        .unwrap_or_default();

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

    let muted = app.playback.as_ref().is_some_and(|state| state.muted);

    let cover_widget: Element<'_, Message> = match track {
        Some(track) => cover(app, track, 56.0),
        None => placeholder(app, 56.0),
    };

    let progress = slider(0.0..=duration.max(1.0), position, Message::SeekChanged)
        .on_release(Message::SeekCommit);

    // Шаг 1 %: без него iced округляет движение ползунка до конца диапазона.
    let volume = slider(0.0..=1.0, app.settings.volume, Message::VolumeChanged).step(0.01_f32);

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
                toggle_button(
                    app,
                    "player-shuffle",
                    Icon::Shuffle,
                    Message::Shuffle,
                    shuffle,
                ),
                transport_button(app, "player-prev", Icon::Previous, Message::Previous),
                play_button(app, "player-play", playing),
                transport_button(app, "player-next", Icon::Next, Message::Next),
                repeat_button(app, "player-repeat", repeat),
                eq_button(app),
                transport_button(app, "player-lyrics", Icon::Lyrics, Message::OpenNowPlaying),
                toggle_button(
                    app,
                    "player-game",
                    Icon::Gamepad,
                    Message::ToggleGameMode,
                    app.game_mode
                ),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            row![
                toggle_button_tinted(
                    app,
                    "player-mute",
                    mute_icon(muted),
                    Message::ToggleMute,
                    muted,
                    mute_ink(app, false),
                ),
                container(volume).id(Id::new("volume-slider")).width(120),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(14)
        .align_y(Alignment::Center)
        .width(Fill),
    )
    .padding(((app.player_bar.height - 68.0) / 2.0).clamp(6.0, 40.0))
    .width(Fill)
    .style(theme::bar(&app.palette))
    .into()
}

fn play_button<'a>(app: &'a App, id: &'static str, playing: bool) -> Element<'a, Message> {
    let icon = if playing { Icon::Pause } else { Icon::Play };
    let button = button(icons::icon(icon, app.palette.window, 20.0)).on_press(Message::PlayPause);

    let button = match app.player_bar.play_button.as_str() {
        "square" => button
            .padding([8, 14])
            .style(theme::accent_button_radius(&app.palette, 6.0)),
        "flat" => button
            .padding([8, 14])
            .style(theme::ghost_button(&app.palette)),
        _ => button
            .padding([8, 14])
            .style(theme::accent_button(&app.palette)),
    };

    container(button).id(Id::new(id)).into()
}

fn transport_button<'a>(
    app: &'a App,
    id: &'static str,
    icon: Icon,
    message: Message,
) -> Element<'a, Message> {
    container(
        button(icons::icon(icon, app.palette.text, 16.0))
            .on_press(message)
            .padding(6)
            .style(theme::ghost_button(&app.palette)),
    )
    .id(Id::new(id))
    .into()
}

fn toggle_button<'a>(
    app: &'a App,
    id: &'static str,
    icon: Icon,
    message: Message,
    active: bool,
) -> Element<'a, Message> {
    toggle_button_tinted(app, id, icon, message, active, app.palette.text)
}

/// Like [`toggle_button`], but the inactive icon uses a custom colour.
fn toggle_button_tinted<'a>(
    app: &'a App,
    id: &'static str,
    icon: Icon,
    message: Message,
    active: bool,
    inactive: Color,
) -> Element<'a, Message> {
    let color = if active { app.palette.accent } else { inactive };

    container(
        button(icons::icon(icon, color, 16.0))
            .on_press(message)
            .padding(6)
            .style(theme::tab(&app.palette, active)),
    )
    .id(Id::new(id))
    .into()
}

fn eq_button<'a>(app: &'a App) -> Element<'a, Message> {
    if app.window_size.width >= RIGHT_CARD_MIN_WIDTH {
        return toggle_button(
            app,
            "player-eq",
            Icon::Equalizer,
            Message::ToggleEq,
            app.eq_open,
        );
    }

    // The card cannot fit next to the table in a narrow window, so the button
    // is visibly disabled instead of silently doing nothing.
    container(icons::icon(Icon::Equalizer, app.palette.muted, 16.0))
        .id(Id::new("player-eq"))
        .padding(6)
        .into()
}

fn repeat_button<'a>(app: &'a App, id: &'static str, repeat: Repeat) -> Element<'a, Message> {
    let (icon, active) = match repeat {
        Repeat::One => (Icon::RepeatOne, true),
        Repeat::All => (Icon::Repeat, true),
        Repeat::Off => (Icon::Repeat, false),
    };

    toggle_button(app, id, icon, Message::CycleRepeat, active)
}

fn mute_icon(muted: bool) -> Icon {
    if muted { Icon::Muted } else { Icon::Volume }
}

/// The spec asks for a dimmed speaker while the sound is on, and the accent
/// colour while muted.
fn mute_ink(app: &App, muted: bool) -> Color {
    if muted {
        app.palette.accent
    } else {
        app.palette.muted
    }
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
    container(icons::icon(Icon::Music, app.palette.muted, size * 0.4))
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
    let visualizer: Element<'_, Message> = if app.game_mode {
        container(text(app.t(Key::GameMode)).size(16).color(app.palette.muted))
            .width(Fill)
            .height(Fill)
            .center_x(Fill)
            .center_y(Fill)
            .style(theme::panel(&app.palette))
            .into()
    } else {
        let mut bars = row![].spacing(4).align_y(Alignment::End).height(Fill);

        for level in app.spectrum {
            let height = 8.0 + level * 220.0;

            bars = bars.push(
                container(text(""))
                    .width(Fill)
                    .height(Length::Fixed(height))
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

        container(bars)
            .width(Fill)
            .height(Fill)
            .padding(24)
            .style(theme::panel(&app.palette))
            .into()
    };

    let main = column![
        text(app.t(Key::NowPlaying)).size(38),
        row![visualizer, lyrics_panel(app)].spacing(14).height(Fill),
    ]
    .spacing(14)
    .width(Fill)
    .height(Fill);

    with_sidebar(app, main.into())
}

fn lyrics_panel(app: &App) -> Element<'_, Message> {
    let mut content = column![].spacing(10).width(Fill).height(Fill);
    let mut has_lyrics = false;

    if let Some(doc) = &app.lyrics
        && doc.has_text()
    {
        has_lyrics = true;

        if !doc.lines.is_empty() {
            let mut list = column![].spacing(6).width(Fill);

            for (index, line) in doc.lines.iter().enumerate() {
                let current = app.lyric_line == Some(index);

                list = list.push(
                    text(&line.text)
                        .size(if current { 17.0 } else { 14.0 })
                        .color(if current {
                            app.palette.accent
                        } else {
                            app.palette.muted
                        }),
                );
            }

            content = content.push(scrollable(list).id(app.lyrics_scroll.clone()).height(Fill));
        } else if let Some(plain) = &doc.plain {
            content = content.push(scrollable(text(plain.as_str()).size(14)).height(Fill));
        }
    }

    if !has_lyrics {
        if let Some(track) = &app.current
            && track.cover_kind != "none"
        {
            content = content.push(container(cover(app, track, 240.0)).center_x(Fill));
        }

        content = content.push(
            text(app.t(Key::LyricsNotFound))
                .size(15)
                .color(app.palette.muted),
        );
        content = content.push(
            text(app.t(Key::LyricsHint))
                .size(12)
                .color(app.palette.muted),
        );
    }

    content = content.push(
        button(text(app.t(Key::LoadLyrics)).size(13))
            .on_press(Message::PickLyrics)
            .padding([8, 14])
            .style(theme::ghost_button(&app.palette)),
    );

    container(content)
        .width(Length::Fixed(380.0))
        .height(Fill)
        .padding(18)
        .style(theme::panel(&app.palette))
        .into()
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
        list = list.push(track_row(
            app,
            index,
            track,
            Message::QueuePressed(index),
            ListKind::Queue,
        ));
    }

    let main = container(scrollable(list))
        .width(Fill)
        .height(Fill)
        .padding(18)
        .style(theme::panel(&app.palette));

    with_sidebar(app, main.into())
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
        if app.settings.hotkeys {
            app.t(Key::On)
        } else {
            app.t(Key::Off)
        }
    )))
    .on_press(Message::ToggleHotkeys)
    .padding([8, 16])
    .style(theme::ghost_button(&app.palette));

    let device_names: Vec<String> = app
        .devices
        .iter()
        .map(|device| device.name.clone())
        .collect();
    let selected_device = app.playback.as_ref().and_then(|state| state.device.clone());
    let mut device = column![
        text(format!(
            "{}: {}",
            app.t(Key::OutputDevice),
            selected_device.clone().unwrap_or_default()
        )),
        pick_list(device_names, selected_device, Message::DeviceSelected)
            .padding(8)
            .text_size(13)
            .width(Length::Fixed(280.0)),
    ]
    .spacing(4);

    if let Some(error) = &app.device_error {
        device = device.push(text(error.clone()).size(12).color(app.palette.muted));
    }

    let crossfade = column![
        text(format!(
            "{}: {} {}",
            app.t(Key::Crossfade),
            app.settings.crossfade_secs,
            app.t(Key::Seconds)
        )),
        slider(
            0.0..=settings::MAX_CROSSFADE_SECS as f32,
            app.settings.crossfade_secs as f32,
            Message::CrossfadeChanged
        )
        .width(240),
    ]
    .spacing(4);

    let tray = button(text(format!(
        "{}: {}",
        app.t(Key::MinimizeToTray),
        if app.settings.tray_on_minimize {
            app.t(Key::On)
        } else {
            app.t(Key::Off)
        }
    )))
    .on_press(Message::ToggleTray)
    .padding([8, 16])
    .style(theme::ghost_button(&app.palette));

    let white_list = text_input(app.t(Key::WhiteList), &app.white_list_text)
        .on_input(Message::WhiteListChanged)
        .padding(8);

    let black_list = text_input(app.t(Key::BlackList), &app.black_list_text)
        .on_input(Message::BlackListChanged)
        .padding(8);

    let notifications = button(text(format!(
        "{}: {}",
        app.t(Key::Notifications),
        if app.settings.notifications {
            app.t(Key::On)
        } else {
            app.t(Key::Off)
        }
    )))
    .on_press(Message::ToggleNotifications)
    .padding([8, 16])
    .style(theme::ghost_button(&app.palette));

    let dislike = button(text(format!(
        "{}: {}",
        app.t(Key::DislikeMode),
        if app.settings.dislike_mode == "exclude" {
            app.t(Key::ExcludeDisliked)
        } else {
            app.t(Key::PlayLess)
        }
    )))
    .on_press(Message::ToggleDislikeMode)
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

    let heading = |key: Key| -> Element<'_, Message> {
        text(app.t(key)).size(20).color(app.palette.muted).into()
    };

    let game_mode = button(text(format!(
        "{}: {}",
        app.t(Key::GameMode),
        if app.game_mode {
            app.t(Key::On)
        } else {
            app.t(Key::Off)
        }
    )))
    .on_press(Message::ToggleGameMode)
    .padding([8, 16])
    .style(theme::ghost_button(&app.palette));

    let renderer = if cfg!(windows) {
        // iced 0.14 freezes on softbuffer after the first frame here, so the CPU
        // backend is not offered: a saved "tiny-skia" is ignored by `main.rs`.
        column![
            text(format!("{}: wgpu", app.t(Key::Renderer))).size(13),
            text(app.t(Key::RendererCpuUnavailable))
                .size(12)
                .color(app.palette.muted),
        ]
        .spacing(6)
    } else {
        column![
            text(format!(
                "{}: {}",
                app.t(Key::Renderer),
                app.settings.renderer
            ))
            .size(13),
            row![
                pick_list(
                    vec![String::from("wgpu"), String::from("tiny-skia")],
                    Some(app.settings.renderer.clone()),
                    Message::RendererChanged,
                )
                .padding(6)
                .text_size(13)
                .width(Length::Fixed(220.0)),
                text(app.t(Key::RendererRestart))
                    .size(12)
                    .color(app.palette.muted),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(6)
    };

    let main = container(scrollable(
        column![
            text(app.t(Key::Settings)).size(32),
            heading(Key::General),
            language,
            hotkeys,
            notifications,
            heading(Key::Appearance),
            row![
                pick_list(
                    app.theme_choices.as_slice(),
                    app.theme_choice.clone(),
                    Message::ThemeSelected,
                )
                .placeholder(app.t(Key::Theme))
                .padding(6)
                .text_size(13)
                .width(Length::Fixed(220.0)),
                button(text(app.t(Key::ReloadTheme)))
                    .on_press(Message::ReloadTheme)
                    .padding([8, 16])
                    .style(theme::ghost_button(&app.palette)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            renderer,
            heading(Key::Sound),
            device,
            crossfade,
            dislike,
            heading(Key::TrayAndGames),
            tray,
            game_mode,
            white_list,
            black_list,
            heading(Key::Folders),
            folders,
            add,
            text(app.t(Key::SettingsHint))
                .size(12)
                .color(app.palette.muted),
        ]
        .spacing(16),
    ))
    .width(Fill)
    .height(Fill)
    .padding(24)
    .style(theme::panel(&app.palette));

    with_sidebar(app, main.into())
}

fn to_queue_track(track: &Track) -> QueueTrack {
    QueueTrack {
        path: PathBuf::from(&track.path),
        weight: track.weight,
        disliked: track.disliked,
        replay_gain: track.replay_gain,
        replay_peak: track.replay_peak,
        replay_checked: track.replay_checked,
    }
}

/// Row for a file the library does not know: enough to play and show a title.
fn minimal_track(path: &str) -> Track {
    let title = std::path::Path::new(path)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_owned());

    Track {
        id: 0,
        path: path.to_owned(),
        title,
        artist: String::new(),
        album: String::new(),
        genre: String::new(),
        year: None,
        duration_ms: 0,
        added_at: 0,
        cover_kind: String::from("none"),
        cover_ref: None,
        weight: 1.0,
        favorite: false,
        disliked: false,
        lyrics_path: None,
        replay_gain: None,
        replay_peak: None,
        replay_checked: false,
        missing: false,
    }
}

/// Removes a queue entry. `None` means the current track was removed and
/// playback must stop; `Some(index)` is the position of the new current row.
fn library_request(sort: SortKey, descending: bool) -> TrackFilter {
    // The table is never filtered by the search box: its query only feeds the
    // popup panel.
    TrackFilter {
        search: String::new(),
        sort,
        descending,
    }
}

/// Moves the dragged playlist to a new slot, keeping every other row in order.
fn move_playlist(playlists: &mut Vec<PlaylistSummary>, from: usize, to: usize) {
    if from == to || from >= playlists.len() || to >= playlists.len() {
        return;
    }

    let playlist = playlists.remove(from);
    playlists.insert(to, playlist);
}

fn remove_from_queue(
    queue: &[Track],
    index: usize,
    current: Option<&str>,
) -> (Vec<Track>, Option<usize>) {
    if index >= queue.len() {
        return (queue.to_vec(), None);
    }

    let current_index = current.and_then(|path| queue.iter().position(|track| track.path == path));

    if current_index == Some(index) {
        let mut queue = queue.to_vec();
        queue.remove(index);
        return (queue, None);
    }

    let mut queue = queue.to_vec();
    queue.remove(index);

    let next = current_index.map(|position| {
        if index < position {
            position - 1
        } else {
            position
        }
    });
    (queue, next)
}

fn queue_start(tracks: &[Track], index: usize) -> usize {
    tracks
        .iter()
        .take(index.min(tracks.len()))
        .filter(|track| !track.missing)
        .count()
}

fn format_duration(milliseconds: u64) -> String {
    let total_seconds = milliseconds / 1000;
    format!("{}:{:02}", total_seconds / 60, total_seconds % 60)
}

fn with_sidebar<'a>(app: &'a App, main: Element<'a, Message>) -> Element<'a, Message> {
    let side = sidebar(app);

    if app.layout.sidebar == "right" {
        row![main, side]
    } else {
        row![side, main]
    }
    .spacing(14)
    .width(Fill)
    .height(Fill)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ice_queue_navigation() {
        iced_test::run(program(), "tests/ice").expect("ice scenario should pass");
    }

    #[test]
    fn headless_screenshot_of_queue() {
        use iced_test::emulator::{Emulator, Mode};
        use iced_test::futures::futures::channel::mpsc;

        let preset = iced_test::program::Preset::new("queue", || {
            let mut app = App::for_tests();
            app.screen = Screen::Queue;
            (app, Task::none())
        });
        let (sender, _receiver) = mpsc::channel(64);
        let mut emulator = Emulator::with_preset(
            sender,
            &program(),
            Mode::Zen,
            iced::Size::new(1100.0, 680.0),
            Some(&preset),
        );

        let theme = emulator.theme(&program()).expect("theme");
        let screenshot = emulator.screenshot(&program(), &theme, 1.0);
        let rgba = ::image::RgbaImage::from_raw(
            screenshot.size.width,
            screenshot.size.height,
            screenshot.rgba.to_vec(),
        )
        .expect("rgba buffer");
        let path = Path::new("target")
            .join("gui-snapshots")
            .join("queue-1100x680.png");
        std::fs::create_dir_all(path.parent().expect("folder")).expect("create folder");
        rgba.save(&path).expect("write screenshot");

        assert_eq!(screenshot.size, iced::Size::new(1100, 680));
        assert!(path.is_file());
    }

    #[test]
    fn headless_screenshots_of_library() {
        use iced_test::emulator::{Emulator, Mode};
        use iced_test::futures::futures::channel::mpsc;

        for (width, height) in [(1100.0, 680.0), (1600.0, 900.0)] {
            let preset = iced_test::program::Preset::new("library", move || {
                let mut app = App::for_tests();
                app.window_size = iced::Size::new(width, height);
                app.tracks = vec![library_track("Hidden Song")];
                (app, Task::none())
            });
            let (sender, _receiver) = mpsc::channel(64);
            let mut emulator = Emulator::with_preset(
                sender,
                &program(),
                Mode::Zen,
                iced::Size::new(width, height),
                Some(&preset),
            );

            let theme = emulator.theme(&program()).expect("theme");
            let screenshot = emulator.screenshot(&program(), &theme, 1.0);
            let rgba = ::image::RgbaImage::from_raw(
                screenshot.size.width,
                screenshot.size.height,
                screenshot.rgba.to_vec(),
            )
            .expect("rgba buffer");
            let path = Path::new("target")
                .join("gui-snapshots")
                .join(format!("library-{}x{}.png", width as u32, height as u32));
            std::fs::create_dir_all(path.parent().expect("folder")).expect("create folder");
            rgba.save(&path).expect("write screenshot");

            assert_eq!(
                screenshot.size,
                iced::Size::new(width as u32, height as u32)
            );
            assert!(path.is_file());
        }
    }

    #[test]
    fn headless_screenshot_of_search() {
        use iced_test::emulator::{Emulator, Mode};
        use iced_test::futures::futures::channel::mpsc;

        let preset = iced_test::program::Preset::new("search", || {
            let mut app = App::for_tests();
            app.search_open = true;
            app.search = String::from("one");
            app.search_results = vec![library_track("One")];
            (app, Task::none())
        });
        let (sender, _receiver) = mpsc::channel(64);
        let mut emulator = Emulator::with_preset(
            sender,
            &program(),
            Mode::Zen,
            iced::Size::new(1100.0, 680.0),
            Some(&preset),
        );

        let theme = emulator.theme(&program()).expect("theme");
        let screenshot = emulator.screenshot(&program(), &theme, 1.0);
        let rgba = ::image::RgbaImage::from_raw(
            screenshot.size.width,
            screenshot.size.height,
            screenshot.rgba.to_vec(),
        )
        .expect("rgba buffer");
        let path = Path::new("target")
            .join("gui-snapshots")
            .join("search-1100x680.png");
        std::fs::create_dir_all(path.parent().expect("folder")).expect("create folder");
        rgba.save(&path).expect("write screenshot");

        assert!(path.is_file());
    }

    fn pending(request: CloseRequest) -> PendingClose {
        PendingClose {
            id: window::Id::unique(),
            request,
            size: None,
            position: None,
            maximized: None,
            minimized: None,
        }
    }

    #[test]
    fn quit_while_collapsing_to_tray_quits_instead() {
        let mut close = pending(CloseRequest::ToTray);

        close.retarget(CloseRequest::Quit);

        assert!(matches!(close.request, CloseRequest::Quit));
    }

    #[test]
    fn collapsing_to_tray_does_not_cancel_a_quit() {
        let mut close = pending(CloseRequest::Quit);

        close.retarget(CloseRequest::ToTray);

        assert!(matches!(close.request, CloseRequest::Quit));
    }

    #[test]
    fn opening_tracks_the_window_before_it_is_created() {
        let mut window = None;

        let _open = open_window(&mut window, &Settings::default());

        // Creating a window is asynchronous: if the id were only recorded in
        // `Message::Opened`, a second tray click during creation would open a
        // duplicate window.
        assert!(window.is_some());
    }

    #[test]
    fn simulator_clicks_icon_buttons_by_id() {
        let app = App::for_tests();
        let window = window::Id::unique();
        let mut simulator = iced_test::Simulator::new(view(&app, window));

        for id in ["player-play", "player-next", "window-minimize"] {
            simulator
                .click(iced_test::selector::id(id))
                .unwrap_or_else(|error| panic!("{id}: {error}"));
        }

        let messages: Vec<Message> = simulator.into_messages().collect();
        assert!(messages.iter().any(|m| matches!(m, Message::PlayPause)));
        assert!(messages.iter().any(|m| matches!(m, Message::Next)));
        assert!(messages.iter().any(|m| matches!(m, Message::Minimize)));
    }

    #[test]
    fn for_tests_renders_main_screens() {
        let window = window::Id::unique();
        let mut app = App::for_tests();

        for screen in [
            Screen::Library,
            Screen::Favorites,
            Screen::Queue,
            Screen::Settings,
        ] {
            app.screen = screen;
            let _element = view(&app, window);
        }
    }

    #[test]
    fn simulator_queue_navigation() {
        let mut app = App::for_tests();
        let window = window::Id::unique();
        let mut simulator = iced_test::Simulator::new(view(&app, window));

        simulator
            .click(String::from("Очередь"))
            .expect("queue navigation item");

        for message in simulator.into_messages() {
            app.screen = match message {
                Message::ScreenSelected(screen) => screen,
                _ => app.screen,
            };
        }

        assert_eq!(app.screen, Screen::Queue);
    }

    #[test]
    fn search_tracks_focus_for_hotkeys() {
        let mut app = App::for_tests();
        assert!(!app.search_focused);
        let _ = update(&mut app, Message::SearchToggled);
        assert!(
            app.search_focused,
            "an open search field must own the keyboard"
        );
        let _ = update(&mut app, Message::SearchClosed);
        assert!(!app.search_focused, "closed search must return hotkeys");
    }
    #[test]
    fn action_log_skips_ticks_and_names_messages() {
        assert!(action_of(&Message::Pump).is_none());
        assert!(action_of(&Message::Spectrum).is_none());
        assert!(
            action_of(&Message::MinimizeDetected(
                window::Id::unique(),
                Some(false)
            ))
            .is_none()
        );
        assert!(action_of(&Message::MinimizeDetected(window::Id::unique(), None)).is_none());

        let detail = action_of(&Message::PlayPause).expect("action");
        assert!(detail.starts_with("PlayPause"), "{detail}");
    }

    #[test]
    fn external_file_search() {
        let mut app = App::for_tests();
        let library_row = Track {
            id: 7,
            path: String::from("/music/Band/Hidden.mp3"),
            title: String::from("Hidden Song"),
            artist: String::from("Band"),
            album: String::from("Album"),
            genre: String::from("Rock"),
            year: Some(2020),
            duration_ms: 180_000,
            added_at: 1,
            cover_kind: String::from("none"),
            cover_ref: None,
            weight: 1.0,
            favorite: true,
            disliked: false,
            lyrics_path: None,
            replay_gain: None,
            replay_peak: None,
            replay_checked: false,
            missing: false,
        };

        app.adopt_resolved_paths(vec![
            (library_row.path.clone(), Some(library_row)),
            (String::from("/music/Band/Ghost.mp3"), None),
        ]);

        assert_eq!(app.queue.len(), 2);
        assert_eq!(app.queue[0].id, 7);
        assert_eq!(app.queue[0].artist, "Band");
        assert_eq!(app.queue[1].title, "Ghost");
        assert!(app.queue[1].artist.is_empty());
    }

    #[test]
    fn snapshot_is_ready_only_with_all_answers() {
        let mut close = pending(CloseRequest::Quit);
        close.size = Some(iced::Size::new(1000.0, 600.0));
        close.position = Some(None);
        close.maximized = Some(false);

        assert!(!close.ready());

        close.minimized = Some(Some(false));

        assert!(close.ready());
    }

    #[test]
    fn system_minimize_collapses_only_with_tray_enabled() {
        assert!(should_collapse_to_tray(true, true, false));
        assert!(!should_collapse_to_tray(false, true, false));
        assert!(!should_collapse_to_tray(true, false, false));
        assert!(!should_collapse_to_tray(true, true, true));
    }

    #[test]
    fn fuzz_actions() {
        let mut app = App::for_tests();
        app.tracks = (0..3)
            .map(|index| Track {
                id: index,
                path: format!("/music/track-{index}.mp3"),
                title: format!("Track {index}"),
                artist: String::from("Band"),
                album: String::from("Album"),
                genre: String::from("Rock"),
                year: Some(2020),
                duration_ms: 180_000,
                added_at: 1,
                cover_kind: String::from("none"),
                cover_ref: None,
                weight: 1.0,
                favorite: false,
                disliked: false,
                lyrics_path: None,
                replay_gain: None,
                replay_peak: None,
                replay_checked: false,
                missing: false,
            })
            .collect();

        let mut seed = 0x0DDB_1A5E_u64;

        for step in 0..2000 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let pick = (seed >> 33) as usize % 14;

            let message = match pick {
                0 => Message::PlayPause,
                1 => Message::Next,
                2 => Message::Previous,
                3 => Message::SeekChanged((seed % 300) as f32),
                4 => Message::SeekCommit,
                5 => Message::VolumeChanged((seed % 200) as f32 / 100.0 - 0.5),
                6 => Message::Shuffle,
                7 => Message::CycleRepeat,
                8 => Message::ScreenSelected(match seed % 6 {
                    0 => Screen::Library,
                    1 => Screen::Favorites,
                    2 => Screen::Playlist(1),
                    3 => Screen::NowPlaying,
                    4 => Screen::Queue,
                    _ => Screen::Settings,
                }),
                9 => Message::SearchChanged(format!("query {}", seed % 10)),
                10 => Message::ToggleMute,
                11 => Message::SortChanged(match seed % 7 {
                    0 => SortKey::Title,
                    1 => SortKey::Artist,
                    2 => SortKey::Album,
                    3 => SortKey::Genre,
                    4 => SortKey::Year,
                    5 => SortKey::Duration,
                    _ => SortKey::AddedAt,
                }),
                12 => Message::TabSelected(match seed % 4 {
                    0 => Tab::All,
                    1 => Tab::Albums,
                    2 => Tab::Artists,
                    _ => Tab::Genres,
                }),
                _ => Message::QueuePressed((seed % 8) as usize),
            };

            let _task = update(&mut app, message);

            assert!(
                (0.0..=1.0).contains(&app.settings.volume),
                "step {step}: volume left the range: {}",
                app.settings.volume
            );
            assert!(
                app.settings.crossfade_secs <= settings::MAX_CROSSFADE_SECS,
                "step {step}: crossfade left the range: {}",
                app.settings.crossfade_secs
            );
            if let Some(playback) = &app.playback {
                assert!(
                    (0.0..=1.0).contains(&playback.volume),
                    "step {step}: playback volume left the range: {}",
                    playback.volume
                );
                if let Some(index) = playback.index {
                    assert!(
                        index < playback.queue_len.max(1),
                        "step {step}: queue index {index} outside {}",
                        playback.queue_len
                    );
                }
                if playback.playing {
                    assert!(
                        app.current.is_some(),
                        "step {step}: playing without a track"
                    );
                }
            }
        }
    }

    #[test]
    fn sidebar_right() {
        let mut app = App::for_tests();
        app.layout.sidebar = String::from("right");
        app.screen = Screen::Favorites;
        let window = window::Id::unique();

        let mut simulator = iced_test::Simulator::new(view(&app, window));
        let sidebar = simulator
            .find(iced_test::selector::id("sidebar"))
            .expect("sidebar");
        let header = simulator
            .find(String::from("треков: 0"))
            .expect("favorites header");

        assert!(
            sidebar.bounds().x > header.bounds().x,
            "the sidebar must be on the right, at {} and the content at {}",
            sidebar.bounds().x,
            header.bounds().x
        );
    }

    #[test]
    fn volume_slider_uses_small_step() {
        let mut app = App::for_tests();
        app.settings.volume = 0.0;
        let window = window::Id::unique();

        let mut simulator = iced_test::Simulator::new(view(&app, window));
        let slider = simulator
            .find(iced_test::selector::id("volume-slider"))
            .expect("the player bar must expose the volume slider");
        simulator.point_at(slider.bounds().center());
        simulator.simulate(iced_test::simulator::click());

        let value = simulator
            .into_messages()
            .find_map(|message| match message {
                Message::VolumeChanged(value) => Some(value),
                _ => None,
            })
            .expect("a click on the slider must change the volume");

        assert!(
            (0.3..=0.7).contains(&value),
            "a click in the middle of the slider must give about 50 %, not {value}"
        );
    }

    #[test]
    fn sort_toggles_direction() {
        let mut app = App::for_tests();

        let _ = update(&mut app, Message::SortBy(SortKey::Title));
        assert_eq!(app.sort, SortKey::Title);
        assert!(!app.descending, "the first click must sort ascending");

        let _ = update(&mut app, Message::SortBy(SortKey::Title));
        assert!(app.descending, "a second click must reverse the direction");

        let _ = update(&mut app, Message::SortBy(SortKey::Artist));
        assert_eq!(app.sort, SortKey::Artist);
        assert!(!app.descending, "another column starts ascending");
    }

    #[test]
    fn sort_headers_are_clickable() {
        let app = App::for_tests();
        let window = window::Id::unique();

        let mut simulator = iced_test::Simulator::new(view(&app, window));
        simulator
            .click(iced_test::selector::id("sort-artist"))
            .expect("the artist header must be clickable");

        let messages: Vec<Message> = simulator.into_messages().collect();
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Message::SortBy(SortKey::Artist))),
            "the header must ask for artist sorting, got {messages:?}"
        );
    }

    #[test]
    fn mute_button_shows_state() {
        let mut app = App::for_tests();
        app.playback = Some(PlaybackState {
            playing: false,
            position: Duration::ZERO,
            duration: None,
            volume: 0.8,
            muted: false,
            index: None,
            queue_len: 0,
            shuffle: false,
            repeat: Repeat::Off,
            device: None,
        });
        let window = window::Id::unique();

        assert_eq!(mute_icon(false), Icon::Volume, "unmuted speaker");
        assert_eq!(mute_icon(true), Icon::Muted, "crossed-out speaker");
        assert_eq!(
            mute_ink(&app, false),
            app.palette.muted,
            "the active speaker stays dimmed"
        );
        assert_eq!(
            mute_ink(&app, true),
            app.palette.accent,
            "muting highlights the button"
        );

        let mut simulator = iced_test::Simulator::new(view(&app, window));
        simulator
            .click(iced_test::selector::id("player-mute"))
            .expect("the mute button must stay clickable");
        let messages: Vec<Message> = simulator.into_messages().collect();
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Message::ToggleMute)),
            "clicking the speaker must mute"
        );
    }

    #[test]
    fn devices_loaded_populates_list() {
        let mut app = App::for_tests();
        let devices = vec![
            crate::audio::device::OutputDevice {
                name: String::from("Speakers"),
                is_default: true,
            },
            crate::audio::device::OutputDevice {
                name: String::from("HDMI"),
                is_default: false,
            },
        ];

        let _ = update(&mut app, Message::DevicesLoaded(Ok(devices)));

        assert_eq!(app.devices.len(), 2);
        assert_eq!(app.devices[0].name, "Speakers");
        assert!(app.devices[0].is_default);
        assert!(app.device_error.is_none());
    }

    #[test]
    fn device_selection_waits_for_the_engine() {
        let mut app = App::for_tests();
        app.screen = Screen::Settings;
        app.devices = vec![crate::audio::device::OutputDevice {
            name: String::from("HDMI"),
            is_default: false,
        }];
        app.playback = Some(PlaybackState {
            playing: false,
            position: Duration::ZERO,
            duration: None,
            volume: 0.8,
            muted: false,
            index: None,
            queue_len: 0,
            shuffle: false,
            repeat: Repeat::Off,
            device: Some(String::from("Speakers")),
        });
        let window = window::Id::unique();

        let _ = update(&mut app, Message::DeviceSelected(String::from("HDMI")));

        let mut simulator = iced_test::Simulator::new(view(&app, window));
        simulator
            .find(String::from("Устройство вывода: Speakers"))
            .expect("the label must keep the device the engine actually uses");
        assert!(
            simulator
                .find(String::from("Устройство вывода: HDMI"))
                .is_err(),
            "the chosen device must not be shown before the engine confirms it"
        );
    }

    #[test]
    fn renderer_changed_keeps_choice() {
        let mut app = App::for_tests();

        let _ = update(
            &mut app,
            Message::RendererChanged(String::from("tiny-skia")),
        );

        assert_eq!(app.settings.renderer, "tiny-skia");
    }

    fn library_track(title: &str) -> Track {
        Track {
            id: 1,
            path: format!("/music/{title}.mp3"),
            title: title.to_owned(),
            artist: String::from("Band"),
            album: String::from("Album"),
            genre: String::new(),
            year: None,
            duration_ms: 1_000,
            added_at: 0,
            cover_kind: String::from("none"),
            cover_ref: None,
            weight: 1.0,
            favorite: false,
            disliked: false,
            lyrics_path: None,
            replay_gain: None,
            replay_peak: None,
            replay_checked: false,
            missing: false,
        }
    }

    #[test]
    fn escape_closes_the_search() {
        use iced::keyboard::key::Named;
        use iced::keyboard::{Event, Key, Location, Modifiers};

        let mut app = App::for_tests();
        app.search_open = true;
        app.search = String::from("one");
        app.search_results = vec![library_track("One")];

        let named = Key::Named(Named::Escape);
        let _ = update(
            &mut app,
            Message::Key(Event::KeyPressed {
                key: named.clone(),
                modified_key: named,
                physical_key: iced::keyboard::key::Physical::Unidentified(
                    iced::keyboard::key::NativeCode::Unidentified,
                ),
                location: Location::Standard,
                modifiers: Modifiers::default(),
                text: None,
                repeat: false,
            }),
        );

        assert!(!app.search_open);
        assert!(app.search.is_empty());
        assert!(app.search_results.is_empty());
    }

    #[test]
    fn queue_removes_entry_without_losing_position() {
        let one = library_track("One");
        let two = library_track("Two");
        let three = library_track("Three");
        let queue = vec![one.clone(), two.clone(), three.clone()];

        let (queue, next) = remove_from_queue(&queue, 0, Some(&two.path));
        let titles: Vec<&str> = queue.iter().map(|track| track.title.as_str()).collect();
        assert_eq!(titles, vec!["Two", "Three"]);
        assert_eq!(next, Some(0), "the current track moved one row up");

        let (queue, next) = remove_from_queue(&queue, 1, Some(&two.path));
        assert_eq!(queue.len(), 1);
        assert_eq!(next, Some(0), "the current track keeps playing");

        let (queue, next) = remove_from_queue(&queue, 0, Some(&two.path));
        assert!(queue.is_empty());
        assert_eq!(next, None, "removing the current track stops playback");

        let (queue, next) = remove_from_queue(std::slice::from_ref(&one), 0, Some(&one.path));
        assert!(queue.is_empty());
        assert_eq!(next, None);
    }

    #[test]
    fn menu_messages_target_the_row() {
        let track = library_track("One");

        assert!(matches!(
            menu_message(MenuAction::ToggleFavorite, &track, 0),
            Message::ToggleFavorite(path) if path == track.path
        ));
        assert!(matches!(
            menu_message(MenuAction::DeleteFromLibrary, &track, 0),
            Message::DeleteFromLibrary(path) if path == track.path
        ));
        assert!(matches!(
            menu_message(MenuAction::RemoveFromQueue, &track, 3),
            Message::QueueRemove(3)
        ));
        assert!(matches!(
            menu_message(MenuAction::AddToPlaylist(5), &track, 0),
            Message::MenuSubmenu(Some(path)) if path == track.path
        ));
    }

    #[test]
    fn menu_height_caps_long_lists() {
        assert_eq!(menu_height(0), 12.0);
        assert!(menu_height(3) < menu_height(10));
        assert_eq!(menu_height(3), 3.0 * 32.0 + 2.0 * 2.0 + 12.0);
        assert_eq!(menu_height(100), MENU_MAX_HEIGHT);
    }

    #[test]
    fn menu_origin_stays_inside_the_window() {
        let window = iced::Size::new(800.0, 600.0);
        let menu = iced::Size::new(300.0, 200.0);

        assert_eq!(
            menu_origin(iced::Point::new(5.0, 5.0), window, menu),
            iced::Point::new(8.0, 8.0)
        );
        assert_eq!(
            menu_origin(iced::Point::new(700.0, 500.0), window, menu),
            iced::Point::new(492.0, 392.0)
        );
    }

    #[test]
    fn playlist_menu_opens_and_closes() {
        let mut app = App::for_tests();
        app.playlists = vec![playlist_summary(7, "Mix")];

        let _ = update(&mut app, Message::OpenPlaylistMenu(7));
        assert_eq!(app.playlist_menu.map(|menu| menu.id), Some(7));

        let _ = update(&mut app, Message::CloseMenus);
        assert!(app.playlist_menu.is_none());
    }

    #[test]
    fn cancelled_create_does_not_reuse_the_track() {
        let mut app = App::for_tests();
        let track = library_track("One");

        let _ = update(&mut app, Message::MenuCreatePlaylist(track.path.clone()));
        let _ = update(&mut app, Message::DialogText(String::from("Road")));
        let _ = update(&mut app, Message::DialogConfirm);
        assert_eq!(app.pending_add.as_deref(), Some(track.path.as_str()));

        // A cancelled dialog must not leave the track queued for a later playlist.
        let _ = update(&mut app, Message::DialogCancel);
        assert!(app.pending_add.is_none());
    }

    #[test]
    fn create_playlist_from_menu_queues_the_track() {
        let mut app = App::for_tests();
        let track = library_track("One");

        let _ = update(
            &mut app,
            Message::OpenTrackMenu {
                kind: ListKind::Library,
                path: track.path.clone(),
                index: 0,
                track: track.clone(),
            },
        );
        let _ = update(&mut app, Message::MenuCreatePlaylist(track.path.clone()));
        assert!(matches!(
            app.dialog,
            Some(Dialog::Create { ref path, .. })
                if path.as_deref() == Some(track.path.as_str())
        ));

        let _ = update(&mut app, Message::DialogText(String::from("Road")));
        let _ = update(&mut app, Message::DialogConfirm);

        assert!(app.dialog.is_none());
        assert_eq!(app.new_playlist, "Road");
        assert_eq!(app.pending_add.as_deref(), Some(track.path.as_str()));
    }

    #[test]
    fn right_click_opens_the_track_menu_with_a_submenu() {
        use iced_test::Simulator;

        let window_id = window::Id::unique();
        let mut app = App::for_tests();
        let track = library_track("One");
        app.tracks = vec![track.clone()];

        let _ = update(
            &mut app,
            Message::OpenTrackMenu {
                kind: ListKind::Library,
                path: track.path.clone(),
                index: 0,
                track: track.clone(),
            },
        );
        assert!(app.track_menu.is_some());

        let _ = update(&mut app, Message::MenuSubmenu(Some(track.path.clone())));
        {
            let mut simulator = Simulator::new(view(&app, window_id));
            assert!(
                simulator.find(String::from("Создать плейлист…")).is_ok(),
                "the add-to-playlist submenu must offer creating a playlist"
            );
        }

        {
            let mut simulator = Simulator::new(view(&app, window_id));
            simulator
                .click(String::from("В плейлист"))
                .expect("the add-to-playlist row must be clickable");
            assert!(
                simulator
                    .into_messages()
                    .any(|message| matches!(message, Message::MenuSubmenu(Some(_)))),
                "clicking the row must ask for the submenu"
            );
        }

        let _ = update(
            &mut app,
            Message::PointerMoved(iced::Point::new(300.0, 300.0)),
        );
        assert!(app.track_menu.is_some(), "moving the cursor keeps the menu");

        let _ = update(&mut app, Message::Pump);
        assert!(app.track_menu.is_some(), "the playback tick keeps the menu");

        let _ = update(&mut app, Message::SearchClosed);
        assert!(app.track_menu.is_none(), "any other action closes the menu");
    }

    fn playlist_summary(id: i64, name: &str) -> PlaylistSummary {
        PlaylistSummary {
            id,
            name: name.to_owned(),
            tracks: 0,
            icon_path: None,
            covers: Vec::new(),
        }
    }

    #[test]
    fn reorder_moves_item() {
        let mut playlists = vec![
            playlist_summary(1, "One"),
            playlist_summary(2, "Two"),
            playlist_summary(3, "Three"),
        ];

        move_playlist(&mut playlists, 0, 2);
        assert_eq!(
            playlists
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            ["Two", "Three", "One"]
        );

        move_playlist(&mut playlists, 2, 2);
        move_playlist(&mut playlists, 5, 0);
        assert_eq!(playlists.len(), 3);
    }

    #[test]
    fn drag_reorders_and_plain_click_opens() {
        let mut app = App::for_tests();
        app.playlists = vec![
            playlist_summary(1, "One"),
            playlist_summary(2, "Two"),
            playlist_summary(3, "Three"),
        ];

        let _ = update(&mut app, Message::PlaylistDragStart(2));
        assert!(app.drag.is_some());

        // A tiny slip is a click, not a drag.
        let _ = update(&mut app, Message::PointerMoved(iced::Point::new(2.0, 0.0)));
        let _ = update(&mut app, Message::PlaylistDragOver(0));
        assert_eq!(app.playlists[0].id, 1);

        let _ = update(&mut app, Message::PointerMoved(iced::Point::new(0.0, 40.0)));
        let _ = update(&mut app, Message::PlaylistDragOver(0));
        assert_eq!(app.playlists[0].id, 2);
        assert!(app.drag.expect("still dragging").moved);
        let _ = update(&mut app, Message::PlaylistReleased);
        assert!(app.drag.is_none());
        assert_eq!(app.screen, Screen::Library);

        let _ = update(&mut app, Message::PlaylistDragStart(3));
        let _ = update(&mut app, Message::PlaylistReleased);
        assert_eq!(app.screen, Screen::Playlist(3));
        assert_eq!(app.active_playlist, Some(3));
    }

    #[test]
    fn playlist_dialogs_open_and_close() {
        let mut app = App::for_tests();
        app.playlists = vec![playlist_summary(7, "Mix")];

        let _ = update(&mut app, Message::DeletePlaylistRequested(7));
        assert_eq!(
            app.dialog,
            Some(Dialog::Delete {
                id: 7,
                name: String::from("Mix")
            })
        );
        let _ = update(&mut app, Message::DialogCancel);
        assert!(app.dialog.is_none());

        let _ = update(
            &mut app,
            Message::MenuCreatePlaylist(String::from("/music/a.mp3")),
        );
        assert!(matches!(
            app.dialog,
            Some(Dialog::Create { path: Some(_), .. })
        ));
        let _ = update(&mut app, Message::DialogText(String::from("  ")));
        assert!(app.dialog.is_some(), "a blank name must keep the dialog");
    }
    #[test]
    fn menu_actions_depend_on_source() {
        let mut track = library_track("One");
        track.favorite = true;

        let library = track_menu(ListKind::Library, &track);
        let actions: Vec<MenuAction> = library.iter().map(|entry| entry.action).collect();
        assert_eq!(
            actions,
            vec![
                MenuAction::ToggleFavorite,
                MenuAction::ToggleDisliked,
                MenuAction::AddToPlaylist(0),
                MenuAction::DeleteFromLibrary,
            ]
        );
        assert_eq!(library[0].label, Key::RemoveFromFavorites);
        assert_eq!(
            library[2].label,
            Key::AddToPlaylist,
            "one item opens the playlist submenu"
        );

        let queue = track_menu(ListKind::Queue, &track);
        assert_eq!(queue.len(), 4);
        assert_eq!(
            queue.last().expect("source action").action,
            MenuAction::RemoveFromQueue
        );

        let playlist = track_menu(ListKind::Playlist, &track);
        assert_eq!(
            playlist.last().expect("source action").action,
            MenuAction::RemoveFromPlaylist
        );
    }

    #[test]
    fn search_does_not_filter_the_library() {
        let mut app = App::for_tests();
        app.tracks = vec![library_track("One"), library_track("Two")];

        let _ = update(&mut app, Message::SearchToggled);
        let _ = update(&mut app, Message::SearchChanged(String::from("о")));

        assert_eq!(app.tracks.len(), 2, "the table must keep every track");
        assert!(app.search_results.is_empty(), "no library, no results yet");
        assert!(app.search_open, "typing keeps the panel open");

        let request = library_request(SortKey::Artist, true);
        assert!(
            request.search.is_empty(),
            "the table query must not carry the search text"
        );
        assert_eq!(request.sort, SortKey::Artist);
        assert!(request.descending);
    }

    #[test]
    fn clicking_content_closes_the_search() {
        let mut app = App::for_tests();
        let window = window::Id::unique();

        let _ = update(&mut app, Message::SearchToggled);
        let mut simulator = iced_test::Simulator::new(view(&app, window));
        simulator.point_at(iced::Point::new(600.0, 430.0));
        let _ = simulator.simulate(iced_test::simulator::click());

        let messages: Vec<Message> = simulator.into_messages().collect();
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, Message::SearchClosed)),
            "a click on empty content closes the search: {messages:?}"
        );
    }

    #[test]
    fn a_content_action_closes_the_search() {
        let mut app = App::for_tests();
        let _ = update(&mut app, Message::SearchToggled);
        let _ = update(&mut app, Message::SearchChanged(String::from("one")));
        assert!(app.search_open);

        let _ = update(&mut app, Message::TabSelected(Tab::Albums));

        assert!(!app.search_open, "content actions dismiss the search");
        assert!(app.search.is_empty());
    }

    #[test]
    fn search_panel_shows_results_and_closes() {
        let mut app = App::for_tests();
        let window = window::Id::unique();

        let _ = update(&mut app, Message::SearchToggled);
        let _ = update(&mut app, Message::SearchChanged(String::from("one")));
        let generation = app.search_generation;
        app.apply_search_results(generation, vec![library_track("One")]);

        let mut simulator = iced_test::Simulator::new(view(&app, window));
        assert!(simulator.find(String::from("One")).is_ok());
        assert!(
            simulator
                .find(iced_test::selector::id("search-toggle"))
                .is_err(),
            "the magnifier is replaced by the field"
        );
        drop(simulator);

        let _ = update(&mut app, Message::SearchClosed);
        let mut simulator = iced_test::Simulator::new(view(&app, window));
        assert!(
            simulator
                .find(iced_test::selector::id("search-toggle"))
                .is_ok(),
            "the magnifier returns after closing"
        );
        assert!(app.search_results.is_empty());
    }

    #[test]
    fn stale_search_results_are_ignored() {
        let mut app = App::for_tests();
        let _ = update(&mut app, Message::SearchChanged(String::from("one")));
        let stale = app.search_generation.wrapping_sub(1);
        app.apply_search_results(stale, vec![library_track("Old")]);

        assert!(app.search_results.is_empty());
    }

    #[test]
    fn search_result_pressed_plays_the_track() {
        let mut app = App::for_tests();
        let track = library_track("One");
        app.search_open = true;
        app.search_results = vec![track.clone(), library_track("Two")];

        let _ = update(&mut app, Message::SearchResultPressed(0));

        assert_eq!(app.current.as_ref().map(|t| t.title.as_str()), Some("One"));
        assert_eq!(app.queue.len(), 2, "the queue becomes the result list");
        assert!(!app.search_open, "picking a result closes the panel");
    }

    #[test]
    fn title_column_visible_at_default_width() {
        let mut app = App::for_tests();
        app.tracks = vec![library_track("Hidden Song")];
        let window = window::Id::unique();

        let mut simulator = iced_test::Simulator::new(view(&app, window));
        let title = simulator
            .find(String::from("Hidden Song"))
            .expect("the track title must be on screen");
        assert!(
            title.bounds().width > 0.0,
            "the title column must have width, got {}",
            title.bounds().width
        );
        simulator
            .find(iced_test::selector::id("sort-title"))
            .expect("the title header must be visible");
    }

    #[test]
    fn right_card_visible() {
        let mut app = App::for_tests();
        app.layout.now_playing_card = true;
        app.layout.equalizer = String::from("hidden");
        let window = window::Id::unique();

        app.window_size = iced::Size::new(1100.0, 680.0);
        {
            let mut narrow = iced_test::Simulator::new(view(&app, window));
            assert!(
                narrow
                    .find(iced_test::selector::id("now-playing-card"))
                    .is_err(),
                "the right card must hide in a narrow window"
            );
        }

        app.window_size = iced::Size::new(1600.0, 680.0);
        let mut wide = iced_test::Simulator::new(view(&app, window));
        assert!(
            wide.find(iced_test::selector::id("now-playing-card"))
                .is_ok(),
            "the right card must appear in a wide window"
        );
    }

    #[test]
    fn sidebar_icons_mode() {
        let mut app = App::for_tests();
        let window = window::Id::unique();

        app.window_size = iced::Size::new(900.0, 680.0);
        {
            let mut narrow = iced_test::Simulator::new(view(&app, window));
            assert!(
                narrow.find(String::from("Плейлисты")).is_err(),
                "labels must collapse into icons in a narrow window"
            );
            let sidebar = narrow
                .find(iced_test::selector::id("sidebar"))
                .expect("sidebar");
            assert_eq!(sidebar.bounds().width, 72.0);
        }

        let _ = update(&mut app, Message::ToggleSidebar);
        assert!(
            app.sidebar_open,
            "the playlist drawer must open from the icon rail"
        );
        {
            let mut drawer = iced_test::Simulator::new(view(&app, window));
            drawer
                .find(String::from("Плейлисты"))
                .expect("the drawer must bring the playlist labels back");
            let sidebar = drawer
                .find(iced_test::selector::id("sidebar"))
                .expect("sidebar");
            assert_eq!(sidebar.bounds().width, 215.0);
        }

        app.sidebar_open = false;
        app.window_size = iced::Size::new(1600.0, 680.0);
        let mut wide = iced_test::Simulator::new(view(&app, window));
        wide.find(String::from("Плейлисты"))
            .expect("the sidebar must show labels in a wide window");
    }
}
