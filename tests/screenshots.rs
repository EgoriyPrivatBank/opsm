//! Snapshot tests for the main screens.
//!
//! A baseline lives in `tests/snapshots/<name>.png` and is never written by the
//! test: when it is missing, the candidate is saved to
//! `target/gui-snapshots/new/<name>.png` for a human to review and approve.

use std::path::{Path, PathBuf};

use iced_test::emulator::{Emulator, Mode};
use iced_test::futures::futures::channel::mpsc;
use opsm::app::{App, Screen, program};

const WIDTH: f32 = 1100.0;
const HEIGHT: f32 = 680.0;

fn render(screen: Screen) -> image::RgbaImage {
    let preset = iced_test::program::Preset::new("snapshot", move || {
        (App::for_tests_screen(screen), iced::Task::none())
    });
    let (sender, _receiver) = mpsc::channel(64);
    let mut emulator = Emulator::with_preset(
        sender,
        &program(),
        Mode::Zen,
        iced::Size::new(WIDTH, HEIGHT),
        Some(&preset),
    );
    let theme = emulator.theme(&program()).expect("theme");
    let screenshot = emulator.screenshot(&program(), &theme, 1.0);
    image::RgbaImage::from_raw(
        screenshot.size.width,
        screenshot.size.height,
        screenshot.rgba.to_vec(),
    )
    .expect("rgba buffer")
}

fn candidate_path(name: &str) -> PathBuf {
    Path::new("target")
        .join("gui-snapshots")
        .join("new")
        .join(format!("{name}.png"))
}

fn baseline_path(name: &str) -> PathBuf {
    Path::new("tests")
        .join("snapshots")
        .join(format!("{name}.png"))
}

fn save(path: &Path, image: &image::RgbaImage) {
    std::fs::create_dir_all(path.parent().expect("folder")).expect("create folder");
    image.save(path).expect("write png");
}

/// Returns `None` when the images are identical, otherwise the percentage of
/// differing pixels and their bounding rectangle.
fn difference(
    actual: &image::RgbaImage,
    expected: &image::RgbaImage,
) -> Option<(f64, (u32, u32, u32, u32))> {
    if actual.dimensions() != expected.dimensions() {
        return Some((100.0, (0, 0, actual.width(), actual.height())));
    }

    let (width, height) = actual.dimensions();
    let mut differing = 0u64;
    let mut left = width;
    let mut top = height;
    let mut right = 0;
    let mut bottom = 0;

    for y in 0..height {
        for x in 0..width {
            let a = actual.get_pixel(x, y);
            let b = expected.get_pixel(x, y);
            if a.0 != b.0 {
                differing += 1;
                left = left.min(x);
                top = top.min(y);
                right = right.max(x);
                bottom = bottom.max(y);
            }
        }
    }

    if differing == 0 {
        None
    } else {
        let percent = differing as f64 * 100.0 / f64::from(width * height);
        Some((percent, (left, top, right - left + 1, bottom - top + 1)))
    }
}

fn check(name: &str, screen: Screen) {
    let actual = render(screen);
    let candidate = candidate_path(name);
    save(&candidate, &actual);

    let baseline = baseline_path(name);
    if !baseline.is_file() {
        println!("{name}: нет эталона, кандидат {}", candidate.display());
        panic!("baseline {} is missing", baseline.display());
    }

    let expected = image::open(&baseline).expect("read baseline").to_rgba8();
    match difference(&actual, &expected) {
        None => println!("{name}: OK"),
        Some((percent, (x, y, width, height))) => {
            println!(
                "{name}: {percent:.2}% отличие, прямоугольник ({x},{y},{width},{height}); кандидат {}",
                candidate.display()
            );
            panic!("{name} differs from the baseline");
        }
    }
}

#[test]
fn queue_screen_matches_baseline() {
    check("queue-1100x680", Screen::Queue);
}
