//! Visual theme: colours and widget styles of the built-in «Violet Night».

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
        background: Some(Background::Color(with_alpha(palette.panel, 0.86))),
        border: Border {
            color: palette.border,
            width: 1.0,
            radius: 18.0.into(),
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
        background: Some(Background::Color(rgb(0x12, 0x10, 0x1A))),
        border: Border {
            color: palette.border,
            width: 1.0,
            radius: 18.0.into(),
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
            radius: 22.0.into(),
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
