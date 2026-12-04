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
    SearchHint,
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
    RemoveFromFavorites,
    ClearDislike,
    RemoveFromPlaylist,
    RemoveFromQueue,
    DeleteFromLibrary,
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
    NewPlaylist,
    Create,
    Rename,
    Delete,
    AddToPlaylist,
    PlaylistName,
    ChangeIcon,
    ResetIcon,
    CreatePlaylistFromMenu,
    Cancel,
    DeletePlaylistTitle,
    DeletePlaylistNote,
    DislikeMode,
    PlayLess,
    ExcludeDisliked,
    EmptyPlaylist,
    LoadLyrics,
    FileMissing,
    PlaylistNameRequired,
    LyricsHint,
    EqPreset,
    EqPresetName,
    EqBypass,
    Crossfade,
    MinimizeToTray,
    WhiteList,
    BlackList,
    Notifications,
    ReloadTheme,
    TrayAndGames,
    TrayPlayPause,
    Quit,
    On,
    Off,
    Seconds,
    OutputDevice,
    Renderer,
    RendererRestart,
    RendererCpuUnavailable,
}
impl Key {
    /// Every key, for completeness tests. A new key must be added here too.
    pub const ALL: [Key; 92] = [
        Key::Library,
        Key::Playlists,
        Key::Favorites,
        Key::Queue,
        Key::Settings,
        Key::SearchPlaceholder,
        Key::SearchHint,
        Key::Refresh,
        Key::Filter,
        Key::TabAll,
        Key::TabAlbums,
        Key::TabArtists,
        Key::TabGenres,
        Key::AddFolder,
        Key::FirstRunTitle,
        Key::FirstRunHint,
        Key::Scanning,
        Key::Tracks,
        Key::NowPlaying,
        Key::UnknownArtist,
        Key::UnknownAlbum,
        Key::NoTracks,
        Key::LyricsNotFound,
        Key::Equalizer,
        Key::Language,
        Key::Hotkeys,
        Key::Folders,
        Key::Theme,
        Key::GameMode,
        Key::Volume,
        Key::Like,
        Key::Dislike,
        Key::RemoveFromFavorites,
        Key::ClearDislike,
        Key::RemoveFromPlaylist,
        Key::RemoveFromQueue,
        Key::DeleteFromLibrary,
        Key::Play,
        Key::Pause,
        Key::Next,
        Key::Previous,
        Key::Shuffle,
        Key::Repeat,
        Key::General,
        Key::Appearance,
        Key::Sound,
        Key::EmptyQueue,
        Key::TrackTitle,
        Key::Artist,
        Key::Album,
        Key::Duration,
        Key::QueueHint,
        Key::SettingsHint,
        Key::NewPlaylist,
        Key::Create,
        Key::Rename,
        Key::Delete,
        Key::AddToPlaylist,
        Key::PlaylistName,
        Key::ChangeIcon,
        Key::ResetIcon,
        Key::CreatePlaylistFromMenu,
        Key::Cancel,
        Key::DeletePlaylistTitle,
        Key::DeletePlaylistNote,
        Key::DislikeMode,
        Key::PlayLess,
        Key::ExcludeDisliked,
        Key::EmptyPlaylist,
        Key::LoadLyrics,
        Key::FileMissing,
        Key::PlaylistNameRequired,
        Key::LyricsHint,
        Key::EqPreset,
        Key::EqPresetName,
        Key::EqBypass,
        Key::Crossfade,
        Key::MinimizeToTray,
        Key::WhiteList,
        Key::BlackList,
        Key::Notifications,
        Key::ReloadTheme,
        Key::TrayAndGames,
        Key::TrayPlayPause,
        Key::Quit,
        Key::On,
        Key::Off,
        Key::Seconds,
        Key::OutputDevice,
        Key::Renderer,
        Key::RendererRestart,
        Key::RendererCpuUnavailable,
    ];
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
        Key::SearchHint => "Введите название или исполнителя…",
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
        Key::RemoveFromFavorites => "Убрать из избранного",
        Key::ClearDislike => "Убрать отметку",
        Key::RemoveFromPlaylist => "Убрать из плейлиста",
        Key::RemoveFromQueue => "Убрать из очереди",
        Key::DeleteFromLibrary => "Удалить из библиотеки",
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
        Key::NewPlaylist => "Новый плейлист",
        Key::Create => "Создать",
        Key::Rename => "Переименовать",
        Key::Delete => "Удалить",
        Key::AddToPlaylist => "В плейлист",
        Key::PlaylistName => "Название плейлиста",
        Key::ChangeIcon => "Сменить иконку…",
        Key::ResetIcon => "Сбросить иконку",
        Key::CreatePlaylistFromMenu => "Создать плейлист…",
        Key::Cancel => "Отмена",
        Key::DeletePlaylistTitle => "Удалить плейлист",
        Key::DeletePlaylistNote => "Треки и файлы останутся в библиотеке.",
        Key::DislikeMode => "Нелюбимые треки",
        Key::PlayLess => "играть реже",
        Key::ExcludeDisliked => "исключить",
        Key::EmptyPlaylist => "Плейлист пуст",
        Key::LoadLyrics => "Загрузить текст вручную",
        Key::FileMissing => "Файл не найден",
        Key::PlaylistNameRequired => "Введите название плейлиста",
        Key::LyricsHint => "Положите .lrc рядом с треком или загрузите вручную",
        Key::EqPreset => "Пресет",
        Key::EqPresetName => "Название пресета",
        Key::EqBypass => "Вкл/выкл",
        Key::Crossfade => "Кроссфейд",
        Key::MinimizeToTray => "Сворачивать в трей",
        Key::WhiteList => "Белый список игр (через запятую)",
        Key::BlackList => "Чёрный список игр (через запятую)",
        Key::Notifications => "Уведомления",
        Key::ReloadTheme => "Перезагрузить тему",
        Key::TrayAndGames => "Трей и игры",
        Key::TrayPlayPause => "Играть / Пауза",
        Key::Quit => "Выход",
        Key::On => "вкл",
        Key::Off => "выкл",
        Key::Seconds => "с",
        Key::OutputDevice => "Устройство вывода",
        Key::Renderer => "Рендер",
        Key::RendererRestart => "Перезапустите приложение, чтобы применить рендер.",
        Key::RendererCpuUnavailable => {
            "CPU-рендер недоступен на Windows: кадры замирают после первого."
        }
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
        Key::SearchHint => "Type a title or artist…",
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
        Key::RemoveFromFavorites => "Remove from favorites",
        Key::ClearDislike => "Clear dislike",
        Key::RemoveFromPlaylist => "Remove from playlist",
        Key::RemoveFromQueue => "Remove from queue",
        Key::DeleteFromLibrary => "Delete from library",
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
        Key::NewPlaylist => "New playlist",
        Key::Create => "Create",
        Key::Rename => "Rename",
        Key::Delete => "Delete",
        Key::AddToPlaylist => "To playlist",
        Key::PlaylistName => "Playlist name",
        Key::ChangeIcon => "Change icon…",
        Key::ResetIcon => "Reset icon",
        Key::CreatePlaylistFromMenu => "Create playlist…",
        Key::Cancel => "Cancel",
        Key::DeletePlaylistTitle => "Delete playlist",
        Key::DeletePlaylistNote => "Tracks and files stay in the library.",
        Key::DislikeMode => "Disliked tracks",
        Key::PlayLess => "play less",
        Key::ExcludeDisliked => "exclude",
        Key::EmptyPlaylist => "Playlist is empty",
        Key::LoadLyrics => "Load lyrics manually",
        Key::FileMissing => "File not found",
        Key::PlaylistNameRequired => "Enter a playlist name",
        Key::LyricsHint => "Put an .lrc next to the track or load one manually",
        Key::EqPreset => "Preset",
        Key::EqPresetName => "Preset name",
        Key::EqBypass => "On/off",
        Key::Crossfade => "Crossfade",
        Key::MinimizeToTray => "Minimize to tray",
        Key::WhiteList => "Game whitelist (comma-separated)",
        Key::BlackList => "Game blacklist (comma-separated)",
        Key::Notifications => "Notifications",
        Key::ReloadTheme => "Reload theme",
        Key::TrayAndGames => "Tray and games",
        Key::TrayPlayPause => "Play / Pause",
        Key::Quit => "Exit",
        Key::On => "on",
        Key::Off => "off",
        Key::Seconds => "s",
        Key::OutputDevice => "Output device",
        Key::Renderer => "Renderer",
        Key::RendererRestart => "Restart the app to apply the renderer.",
        Key::RendererCpuUnavailable => {
            "CPU rendering is unavailable on Windows: frames freeze after the first one."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key must be translated in both languages, the English dictionary
    /// must not contain Russian leftovers, and `Key::ALL` must list every key
    /// that the dictionaries match on.
    #[test]
    fn i18n_complete() {
        let source = include_str!("i18n.rs");
        let dictionaries = source.split("#[cfg(test)]").next().expect("source");

        let mut declared = std::collections::BTreeSet::new();
        let mut rest = dictionaries;
        while let Some(start) = rest.find("Key::") {
            rest = &rest[start + "Key::".len()..];
            let name: String = rest
                .chars()
                .take_while(|character| character.is_ascii_alphanumeric())
                .collect();
            if !name.is_empty() {
                declared.insert(name);
            }
        }

        let listed: std::collections::BTreeSet<String> =
            Key::ALL.iter().map(|key| format!("{key:?}")).collect();

        assert_eq!(
            listed, declared,
            "Key::ALL must match the keys used in the dictionaries"
        );

        for key in Key::ALL {
            let ru = text(Lang::Ru, key);
            let en = text(Lang::En, key);

            assert!(!ru.trim().is_empty(), "empty ru text for {key:?}");
            assert!(!en.trim().is_empty(), "empty en text for {key:?}");
            assert!(
                !en.chars()
                    .any(|character| character.is_alphabetic() && !character.is_ascii()),
                "en text for {key:?} is not translated: {en}"
            );
            assert_ne!(ru, en, "en text for {key:?} repeats the russian one");
        }
    }
}
