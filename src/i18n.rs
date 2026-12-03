//! Two UI languages. Keys are shared; values live in one match per language.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ru,
    En,
}

impl Lang {
    pub fn from_code(code: &str) -> Self {
        if code.eq_ignore_ascii_case("en") {
            Self::En
        } else {
            Self::Ru
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Ru => "ru",
            Self::En => "en",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Library,
    Playlists,
    Favorites,
    Queue,
    Settings,
    SearchPlaceholder,
    Refresh,
    Filter,
    TabAll,
    TabAlbums,
    TabArtists,
    TabGenres,
    AddFolder,
    FirstRunTitle,
    FirstRunHint,
    Scanning,
    Tracks,
    NowPlaying,
    UnknownArtist,
    UnknownAlbum,
    NoTracks,
    LyricsNotFound,
    Equalizer,
    Language,
    Hotkeys,
    Folders,
    Theme,
    GameMode,
    Volume,
    Like,
    Dislike,
    Play,
    Pause,
    Next,
    Previous,
    Shuffle,
    Repeat,
    General,
    Appearance,
    Sound,
    EmptyQueue,
    TrackTitle,
    Artist,
    Album,
    Duration,
    QueueHint,
    SettingsHint,
}

pub fn text(lang: Lang, key: Key) -> &'static str {
    match lang {
        Lang::Ru => ru(key),
        Lang::En => en(key),
    }
}

fn ru(key: Key) -> &'static str {
    match key {
        Key::Library => "Библиотека",
        Key::Playlists => "Плейлисты",
        Key::Favorites => "Избранное",
        Key::Queue => "Очередь",
        Key::Settings => "Настройки",
        Key::SearchPlaceholder => "Поиск по музыке...",
        Key::Refresh => "Обновить",
        Key::Filter => "Фильтр",
        Key::TabAll => "Все треки",
        Key::TabAlbums => "Альбомы",
        Key::TabArtists => "Исполнители",
        Key::TabGenres => "Жанры",
        Key::AddFolder => "Добавить папку с музыкой",
        Key::FirstRunTitle => "Добро пожаловать в OPSM",
        Key::FirstRunHint => "Выберите папку с музыкой — библиотека соберётся сама.",
        Key::Scanning => "Сканирование",
        Key::Tracks => "треков",
        Key::NowPlaying => "Сейчас играет",
        Key::UnknownArtist => "Неизвестный исполнитель",
        Key::UnknownAlbum => "Без альбома",
        Key::NoTracks => "Ничего не найдено",
        Key::LyricsNotFound => "Текст не найден",
        Key::Equalizer => "Эквалайзер",
        Key::Language => "Язык",
        Key::Hotkeys => "Горячие клавиши",
        Key::Folders => "Папки с музыкой",
        Key::Theme => "Тема",
        Key::GameMode => "Игровой режим",
        Key::Volume => "Громкость",
        Key::Like => "В избранное",
        Key::Dislike => "Нелюбимый трек",
        Key::Play => "Играть",
        Key::Pause => "Пауза",
        Key::Next => "Следующий",
        Key::Previous => "Предыдущий",
        Key::Shuffle => "Перемешать",
        Key::Repeat => "Повтор",
        Key::General => "Общие",
        Key::Appearance => "Внешний вид",
        Key::Sound => "Звук",
        Key::EmptyQueue => "Очередь пуста",
        Key::TrackTitle => "Название",
        Key::Artist => "Исполнитель",
        Key::Album => "Альбом",
        Key::Duration => "Длительность",
        Key::QueueHint => "Треки добавляются из библиотеки",
        Key::SettingsHint => "Настройки сохраняются автоматически",
    }
}

fn en(key: Key) -> &'static str {
    match key {
        Key::Library => "Library",
        Key::Playlists => "Playlists",
        Key::Favorites => "Favorites",
        Key::Queue => "Queue",
        Key::Settings => "Settings",
        Key::SearchPlaceholder => "Search music...",
        Key::Refresh => "Refresh",
        Key::Filter => "Filter",
        Key::TabAll => "All tracks",
        Key::TabAlbums => "Albums",
        Key::TabArtists => "Artists",
        Key::TabGenres => "Genres",
        Key::AddFolder => "Add music folder",
        Key::FirstRunTitle => "Welcome to OPSM",
        Key::FirstRunHint => "Pick a music folder — the library builds itself.",
        Key::Scanning => "Scanning",
        Key::Tracks => "tracks",
        Key::NowPlaying => "Now playing",
        Key::UnknownArtist => "Unknown artist",
        Key::UnknownAlbum => "No album",
        Key::NoTracks => "Nothing found",
        Key::LyricsNotFound => "Lyrics not found",
        Key::Equalizer => "Equalizer",
        Key::Language => "Language",
        Key::Hotkeys => "Keyboard shortcuts",
        Key::Folders => "Music folders",
        Key::Theme => "Theme",
        Key::GameMode => "Game mode",
        Key::Volume => "Volume",
        Key::Like => "Like",
        Key::Dislike => "Dislike",
        Key::Play => "Play",
        Key::Pause => "Pause",
        Key::Next => "Next",
        Key::Previous => "Previous",
        Key::Shuffle => "Shuffle",
        Key::Repeat => "Repeat",
        Key::General => "General",
        Key::Appearance => "Appearance",
        Key::Sound => "Sound",
        Key::EmptyQueue => "Queue is empty",
        Key::TrackTitle => "Title",
        Key::Artist => "Artist",
        Key::Album => "Album",
        Key::Duration => "Duration",
        Key::QueueHint => "Add tracks from the library",
        Key::SettingsHint => "Settings are saved automatically",
    }
}
