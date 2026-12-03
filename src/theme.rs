//! Visual theme: colours and widget styles of the built-in «Violet Night».

use std::path::Path;

use serde::{Deserialize, Serialize};

use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Shadow, Vector};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub window: Color,
    pub panel: Color,
    pub popup: Color,
    pub accent: Color,
    pub tab_active: Color,
    pub row_playing: Color,
    pub slider_track: Color,
    pub text: Color,
    pub muted: Color,
    pub border: Color,
    pub bar: Color,
    pub panel_opacity: f32,
    pub radius: f32,
    pub border_width: f32,
    pub border_opacity: f32,
}

pub fn violet_night() -> Palette {
    Palette {
        window: rgb(0x07, 0x03, 0x0D),
        panel: rgb(0x15, 0x10, 0x22),
        popup: rgb(0x1C, 0x16, 0x27),
        accent: rgb(0x94, 0x53, 0xF5),
        tab_active: rgb(0x5D, 0x30, 0xAF),
        row_playing: rgb(0x26, 0x17, 0x48),
        slider_track: rgb(0x24, 0x1F, 0x30),
        text: rgb(0xF2, 0xEF, 0xF8),
        muted: rgb(0xA3, 0x9D, 0xB5),
        border: Color::from_rgba(1.0, 1.0, 1.0, 0.10),
        bar: rgb(0x12, 0x10, 0x1A),
        panel_opacity: 0.86,
        radius: 18.0,
        border_width: 1.0,
        border_opacity: 0.10,
    }
}

pub fn iced_theme(palette: &Palette) -> iced::Theme {
    iced::Theme::custom(
        String::from("Violet Night"),
        iced::theme::Palette {
            background: palette.window,
            text: palette.text,
            primary: palette.accent,
            success: rgb(0x3F, 0xB9, 0x50),
            danger: rgb(0xE5, 0x4B, 0x4B),
            warning: rgb(0xF0, 0xB4, 0x2E),
        },
    )
}

pub fn panel(palette: &Palette) -> impl Fn(&iced::Theme) -> container::Style {
    let palette = *palette;

    move |_| container::Style {
        background: Some(Background::Color(with_alpha(
            palette.panel,
            palette.panel_opacity,
        ))),
        border: Border {
            color: palette.border,
            width: palette.border_width,
            radius: palette.radius.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
            offset: Vector::new(0.0, 10.0),
            blur_radius: 28.0,
        },
        ..container::Style::default()
    }
}

pub fn bar(palette: &Palette) -> impl Fn(&iced::Theme) -> container::Style {
    let palette = *palette;

    move |_| container::Style {
        background: Some(Background::Color(palette.bar)),
        border: Border {
            color: palette.border,
            width: palette.border_width,
            radius: palette.radius.into(),
        },
        ..container::Style::default()
    }
}

pub fn row(palette: &Palette, playing: bool) -> impl Fn(&iced::Theme) -> container::Style {
    let palette = *palette;

    move |_| container::Style {
        background: playing.then_some(Background::Color(palette.row_playing)),
        border: Border {
            color: if playing {
                palette.accent
            } else {
                Color::TRANSPARENT
            },
            width: if playing { 1.0 } else { 0.0 },
            radius: 10.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn ghost_button(palette: &Palette) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let palette = *palette;

    move |_theme, status| button::Style {
        background: match status {
            button::Status::Hovered | button::Status::Pressed => {
                Some(Background::Color(with_alpha(palette.accent, 0.22)))
            }
            _ => None,
        },
        text_color: palette.text,
        border: Border {
            color: palette.border,
            width: 1.0,
            radius: 18.0.into(),
        },
        ..button::Style::default()
    }
}

pub fn accent_button(palette: &Palette) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    accent_button_radius(palette, 22.0)
}

/// Play button with the shape picked by the theme.
pub fn accent_button_radius(
    palette: &Palette,
    radius: f32,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let palette = *palette;

    move |_theme, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => lighten(palette.accent, 0.15),
            button::Status::Pressed => darken(palette.accent, 0.15),
            _ => palette.accent,
        })),
        text_color: palette.text,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        ..button::Style::default()
    }
}

pub fn tab(
    palette: &Palette,
    active: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let palette = *palette;

    move |_theme, status| button::Style {
        background: Some(Background::Color(if active {
            palette.tab_active
        } else if matches!(status, button::Status::Hovered) {
            with_alpha(palette.accent, 0.18)
        } else {
            with_alpha(palette.panel, 0.55)
        })),
        text_color: if active { palette.text } else { palette.muted },
        border: Border {
            color: if active {
                Color::TRANSPARENT
            } else {
                palette.border
            },
            width: 1.0,
            radius: 18.0.into(),
        },
        ..button::Style::default()
    }
}

pub fn search(palette: &Palette) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    let palette = *palette;

    move |_theme, _status| text_input::Style {
        background: Background::Color(with_alpha(palette.panel, 0.72)),
        border: Border {
            color: palette.border,
            width: 1.0,
            radius: 22.0.into(),
        },
        icon: palette.muted,
        placeholder: palette.muted,
        value: palette.text,
        selection: with_alpha(palette.accent, 0.45),
    }
}

fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color::from_rgb8(red, green, blue)
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ThemeFile {
    pub name: String,
    pub colors: ThemeColors,
    pub background: ThemeBackground,
    pub panels: ThemePanels,
    pub layout: ThemeLayout,
    pub player_bar: ThemePlayerBar,
    pub fonts: ThemeFonts,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ThemeColors {
    pub window: String,
    pub panel: String,
    pub popup: String,
    pub accent: String,
    pub tab_active: String,
    pub row_playing: String,
    pub slider_track: String,
    pub text: String,
    pub text_muted: String,
    /// Optional; falls back to `panel`.
    pub bar: String,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            window: String::from("#07030D"),
            panel: String::from("#151022"),
            popup: String::from("#1C1627"),
            accent: String::from("#9453F5"),
            tab_active: String::from("#5D30AF"),
            row_playing: String::from("#261748"),
            slider_track: String::from("#241F30"),
            text: String::from("#F2EFF8"),
            text_muted: String::from("#A39DB5"),
            bar: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ThemeBackground {
    #[serde(rename = "type")]
    pub kind: String,
    pub image: String,
    pub dim: f32,
    pub mode: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ThemePanels {
    pub opacity: f32,
    pub radius: f32,
    pub border_width: f32,
    pub border_opacity: f32,
    pub gap: f32,
}

impl Default for ThemePanels {
    fn default() -> Self {
        Self {
            opacity: 0.86,
            radius: 18.0,
            border_width: 1.0,
            border_opacity: 0.10,
            gap: 24.0,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ThemeLayout {
    pub sidebar: String,
    pub sidebar_mode: String,
    pub now_playing_card: bool,
    pub equalizer: String,
    pub columns: Vec<String>,
    pub density: String,
}

impl Default for ThemeLayout {
    fn default() -> Self {
        Self {
            sidebar: String::from("left"),
            sidebar_mode: String::from("full"),
            now_playing_card: true,
            equalizer: String::from("docked"),
            columns: vec![
                String::from("title"),
                String::from("artist"),
                String::from("album"),
                String::from("duration"),
            ],
            density: String::from("normal"),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ThemePlayerBar {
    pub height: f32,
    pub play_button: String,
    pub progress: bool,
}

impl Default for ThemePlayerBar {
    fn default() -> Self {
        Self {
            height: 96.0,
            play_button: String::from("circle"),
            progress: true,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ThemeFonts {
    pub family: String,
    pub size: f32,
    pub title_size: f32,
}

impl Default for ThemeFonts {
    fn default() -> Self {
        Self {
            family: String::from("Inter"),
            size: 16.0,
            title_size: 40.0,
        }
    }
}

impl Default for ThemeFile {
    fn default() -> Self {
        Self {
            name: String::from("Фиолетовая ночь"),
            colors: ThemeColors::default(),
            background: ThemeBackground::default(),
            panels: ThemePanels::default(),
            layout: ThemeLayout::default(),
            player_bar: ThemePlayerBar::default(),
            fonts: ThemeFonts::default(),
        }
    }
}

impl Palette {
    /// Applies the colours and panel shapes of a theme file.
    pub fn from_theme(theme: &ThemeFile) -> Result<Self, String> {
        let colors = &theme.colors;
        let text = parse_color(&colors.text)?;
        let bar = if colors.bar.trim().is_empty() {
            &colors.panel
        } else {
            &colors.bar
        };

        Ok(Self {
            window: parse_color(&colors.window).map_err(|error| format!("window: {error}"))?,
            panel: parse_color(&colors.panel).map_err(|error| format!("panel: {error}"))?,
            popup: parse_color(&colors.popup).map_err(|error| format!("popup: {error}"))?,
            accent: parse_color(&colors.accent).map_err(|error| format!("accent: {error}"))?,
            tab_active: parse_color(&colors.tab_active)
                .map_err(|error| format!("tab_active: {error}"))?,
            row_playing: parse_color(&colors.row_playing)
                .map_err(|error| format!("row_playing: {error}"))?,
            slider_track: parse_color(&colors.slider_track)
                .map_err(|error| format!("slider_track: {error}"))?,
            text,
            muted: parse_color(&colors.text_muted)
                .map_err(|error| format!("text_muted: {error}"))?,
            border: with_alpha(text, theme.panels.border_opacity),
            bar: parse_color(bar).map_err(|error| format!("bar: {error}"))?,
            panel_opacity: theme.panels.opacity.clamp(0.0, 1.0),
            radius: theme.panels.radius.max(0.0),
            border_width: theme.panels.border_width.max(0.0),
            border_opacity: theme.panels.border_opacity.clamp(0.0, 1.0),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundKind {
    Solid,
    Gradient,
    Image,
    CoverBlur,
    CoverColor,
}

impl BackgroundKind {
    pub fn parse(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "gradient" => Self::Gradient,
            "image" => Self::Image,
            "cover_blur" => Self::CoverBlur,
            "cover_color" => Self::CoverColor,
            _ => Self::Solid,
        }
    }
}

/// Background resolved against the theme folder.
#[derive(Debug, Clone)]
pub struct BackgroundSpec {
    pub kind: BackgroundKind,
    pub image: Option<std::path::PathBuf>,
    pub dim: f32,
    pub stretch: bool,
}

impl BackgroundSpec {
    pub fn solid() -> Self {
        Self {
            kind: BackgroundKind::Solid,
            image: None,
            dim: 0.0,
            stretch: false,
        }
    }
}

impl ThemeFile {
    /// Resolves the background image against the folder the theme came from.
    pub fn background(&self, directory: &Path) -> BackgroundSpec {
        let kind = BackgroundKind::parse(&self.background.kind);
        let image = if kind == BackgroundKind::Image && !self.background.image.trim().is_empty() {
            Some(directory.join(self.background.image.trim()))
        } else {
            None
        };

        BackgroundSpec {
            kind,
            image,
            dim: self.background.dim.clamp(0.0, 1.0),
            stretch: self.background.mode == "stretch",
        }
    }
}

/// Parses `#RRGGBB` or `#RRGGBBAA`.
pub fn parse_color(value: &str) -> Result<Color, String> {
    let hex = value
        .trim()
        .strip_prefix('#')
        .ok_or_else(|| format!("цвет {value}: нужен формат #RRGGBB"))?;

    let channel = |index: usize| {
        u8::from_str_radix(&hex[index..index + 2], 16)
            .map_err(|_| format!("цвет {value}: не число в #RRGGBB"))
    };

    match hex.len() {
        6 => Ok(Color::from_rgb(
            channel(0)? as f32 / 255.0,
            channel(2)? as f32 / 255.0,
            channel(4)? as f32 / 255.0,
        )),
        8 => Ok(Color::from_rgba(
            channel(0)? as f32 / 255.0,
            channel(2)? as f32 / 255.0,
            channel(4)? as f32 / 255.0,
            channel(6)? as f32 / 255.0,
        )),
        _ => Err(format!("цвет {value}: нужен #RRGGBB или #RRGGBBAA")),
    }
}

/// Theme as shown in the settings list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeChoice {
    pub id: String,
    pub name: String,
}

impl std::fmt::Display for ThemeChoice {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.name)
    }
}

const BUILTINS: [(&str, &str); 7] = [
    ("violet-night", include_str!("../themes/violet-night.toml")),
    ("dark", include_str!("../themes/dark.toml")),
    ("light", include_str!("../themes/light.toml")),
    ("amoled", include_str!("../themes/amoled.toml")),
    ("neon", include_str!("../themes/neon.toml")),
    ("warm", include_str!("../themes/warm.toml")),
    ("minimal", include_str!("../themes/minimal.toml")),
];

/// The violet background picture shipped with its theme.
const VIOLET_BACKGROUND: &[u8] = include_bytes!("../themes/violet-night.jpg");

/// Writes missing shipped themes, keeping files the user may have edited.
pub fn ensure_builtin_themes(directory: &Path) {
    if std::fs::create_dir_all(directory).is_err() {
        return;
    }

    for (id, contents) in BUILTINS {
        let file = directory.join(format!("{id}.toml"));

        if !file.is_file() {
            let _ = std::fs::write(file, contents);
        }
    }

    let image = directory.join("violet-night.jpg");

    if !image.is_file() {
        let _ = std::fs::write(image, VIOLET_BACKGROUND);
    }
}

/// All readable theme files, sorted by display name.
pub fn load_choices(directory: &Path) -> Vec<ThemeChoice> {
    let mut choices = Vec::new();

    for entry in std::fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = entry.path();

        if path.extension().and_then(|extension| extension.to_str()) != Some("toml") {
            continue;
        }

        let Some(id) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };

        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };

        match toml::from_str::<ThemeFile>(&raw) {
            Ok(theme) => choices.push(ThemeChoice {
                id: id.to_owned(),
                name: theme.name,
            }),
            Err(error) => log::warn!("theme {}: {error}", path.display()),
        }
    }

    choices.sort_by(|left, right| left.name.cmp(&right.name));
    choices
}

/// Reads one theme file; the error names the file and the broken line.
pub fn load_theme(directory: &Path, id: &str) -> Result<ThemeFile, String> {
    let file = directory.join(format!("{id}.toml"));
    let raw =
        std::fs::read_to_string(&file).map_err(|error| format!("{}: {error}", file.display()))?;

    toml::from_str(&raw).map_err(|error| format!("{}: {error}", file.display()))
}

/// Built-in violet palette, used when the file is missing or broken.
pub fn fallback_palette() -> Palette {
    BUILTINS
        .iter()
        .find(|(id, _)| *id == "violet-night")
        .and_then(|(_, contents)| toml::from_str::<ThemeFile>(contents).ok())
        .and_then(|theme| Palette::from_theme(&theme).ok())
        .unwrap_or_else(violet_night)
}

fn with_alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

fn lighten(color: Color, amount: f32) -> Color {
    Color {
        r: (color.r + amount).min(1.0),
        g: (color.g + amount).min(1.0),
        b: (color.b + amount).min(1.0),
        ..color
    }
}

fn darken(color: Color, amount: f32) -> Color {
    Color {
        r: (color.r - amount).max(0.0),
        g: (color.g - amount).max(0.0),
        b: (color.b - amount).max(0.0),
        ..color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_parse_with_and_without_alpha() {
        assert_eq!(parse_color("#FF0000").expect("red").r, 1.0);
        assert_eq!(parse_color("#00FF0080").expect("green").a, 128.0 / 255.0);
        assert!(parse_color("FF0000").is_err());
        assert!(parse_color("#ZZ0000").is_err());
        assert!(parse_color("#F00").is_err());
    }

    #[test]
    fn every_shipped_theme_parses_and_gives_a_palette() {
        for (id, contents) in BUILTINS {
            let theme: ThemeFile =
                toml::from_str(contents).unwrap_or_else(|error| panic!("{id}: {error}"));
            Palette::from_theme(&theme).unwrap_or_else(|error| panic!("{id}: {error}"));
            assert!(!theme.name.is_empty(), "{id} has no name");
        }
    }

    #[test]
    fn missing_fields_use_defaults() {
        let theme: ThemeFile = toml::from_str("name = \"Только имя\"").expect("minimal theme");
        assert_eq!(theme.panels.radius, 18.0);
        assert_eq!(theme.layout.sidebar, "left");
        assert_eq!(theme.colors.accent, "#9453F5");
    }

    #[test]
    fn broken_theme_error_names_the_line() {
        let error = toml::from_str::<ThemeFile>("name = 1\n[colors]\naccent = \"#FF\"")
            .expect_err("broken theme");
        let text = error.to_string();
        assert!(text.contains("line"), "error was {text}");
    }

    #[test]
    fn background_kind_and_image_resolve() {
        assert_eq!(
            BackgroundKind::parse("cover_blur"),
            BackgroundKind::CoverBlur
        );
        let theme = ThemeFile {
            background: ThemeBackground {
                kind: String::from("image"),
                image: String::from("pic.jpg"),
                ..ThemeBackground::default()
            },
            ..ThemeFile::default()
        };
        let background = theme.background(Path::new("themes"));
        assert_eq!(background.kind, BackgroundKind::Image);
        assert_eq!(
            background.image,
            Some(std::path::PathBuf::from("themes/pic.jpg"))
        );
    }

    #[test]
    fn theme_palette_applies_panels_and_bar() {
        let theme = ThemeFile {
            colors: ThemeColors {
                bar: String::from("#010203"),
                ..ThemeColors::default()
            },
            panels: ThemePanels {
                opacity: 0.5,
                radius: 4.0,
                ..ThemePanels::default()
            },
            ..ThemeFile::default()
        };
        let palette = Palette::from_theme(&theme).expect("palette");

        assert_eq!(palette.panel_opacity, 0.5);
        assert_eq!(palette.radius, 4.0);
        assert_eq!(palette.bar.r, 1.0 / 255.0);
    }
}
