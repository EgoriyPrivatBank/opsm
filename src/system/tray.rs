//! Windows tray icon living on its own thread with its own message loop,
//! so the iced/winit loop is never blocked by the tray.

use std::sync::{Arc, Mutex};
use std::thread;

use crossbeam_channel::Receiver;

use crate::i18n::{self, Key, Lang};
use crate::system::TrayCommand;

/// Menu labels for one interface language. Kept separate from the tray thread
/// so the wording can be tested without a desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayLabels {
    pub play_pause: &'static str,
    pub next: &'static str,
    pub previous: &'static str,
    pub quit: &'static str,
}

pub fn labels(lang: Lang) -> TrayLabels {
    TrayLabels {
        play_pause: i18n::text(lang, Key::TrayPlayPause),
        next: i18n::text(lang, Key::Next),
        previous: i18n::text(lang, Key::Previous),
        quit: i18n::text(lang, Key::Quit),
    }
}

/// Handle to the running tray. Dropping it removes the icon.
pub struct Tray {
    pub commands: Receiver<TrayCommand>,
    title: Arc<Mutex<String>>,
    lang: Arc<Mutex<Lang>>,
    thread_id: u32,
}

impl Tray {
    /// Updates the track item and the icon tooltip. `MenuItem::set_text` must
    /// run on the tray thread, so the text travels over a message.
    pub fn set_title(&self, title: String) {
        if let Ok(mut current) = self.title.lock() {
            *current = title;
        }

        // SAFETY: posting to the tray thread, which created a message queue.
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                self.thread_id,
                WM_TRAY_UPDATE,
                0,
                0,
            );
        }
    }

    /// Relabels the menu after the interface language changed.
    pub fn set_language(&self, lang: Lang) {
        if let Ok(mut current) = self.lang.lock() {
            *current = lang;
        }

        // SAFETY: posting to the tray thread, which created a message queue.
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                self.thread_id,
                WM_TRAY_LANGUAGE,
                0,
                0,
            );
        }
    }

    pub fn close(&self) {
        // SAFETY: posting a message to a thread that created a message queue.
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                self.thread_id,
                windows_sys::Win32::UI::WindowsAndMessaging::WM_QUIT,
                0,
                0,
            );
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        self.close();
    }
}

const WM_TRAY_UPDATE: u32 = 0x8000 + 1;
const WM_TRAY_LANGUAGE: u32 = 0x8000 + 2;

/// Starts the tray thread and returns its handle.
pub fn spawn(lang: Lang) -> Option<Tray> {
    let (commands, receiver) = crossbeam_channel::unbounded();
    let title = Arc::new(Mutex::new(String::from("—")));
    let language = Arc::new(Mutex::new(lang));
    let (id_sender, id_receiver) = std::sync::mpsc::channel();
    let thread_title = title.clone();
    let thread_language = language.clone();
    let thread_labels = labels(lang);

    thread::Builder::new()
        .name(String::from("opsm-tray"))
        .spawn(move || {
            run(
                commands,
                id_sender,
                thread_title,
                thread_language,
                thread_labels,
            )
        })
        .ok()?;

    let thread_id = id_receiver.recv().ok()?;

    Some(Tray {
        commands: receiver,
        title,
        lang: language,
        thread_id,
    })
}

fn icon_rgba() -> Vec<u8> {
    // 32x32 violet disc on a transparent background.
    const SIZE: i32 = 32;
    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x - SIZE / 2;
            let dy = y - SIZE / 2;

            if dx * dx + dy * dy <= 14 * 14 {
                let index = ((y * SIZE + x) * 4) as usize;
                pixels[index] = 0x94;
                pixels[index + 1] = 0x53;
                pixels[index + 2] = 0xF5;
                pixels[index + 3] = 0xFF;
            }
        }
    }

    pixels
}

fn run(
    sender: crossbeam_channel::Sender<TrayCommand>,
    id_sender: std::sync::mpsc::Sender<u32>,
    title: Arc<Mutex<String>>,
    lang: Arc<Mutex<Lang>>,
    labels: TrayLabels,
) {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, TrayIconBuilder};

    // The message queue must exist before the app can post an update.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MSG, PM_NOREMOVE, PeekMessageW};
        let mut message: MSG = std::mem::zeroed();
        PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
    }

    let thread_id = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };

    let menu = Menu::new();
    let play_pause = MenuItem::new(labels.play_pause, true, None);
    let next = MenuItem::new(labels.next, true, None);
    let previous = MenuItem::new(labels.previous, true, None);
    let title_item = MenuItem::new("—", false, None);
    let quit = MenuItem::new(labels.quit, true, None);

    let ids = [
        play_pause.id().clone(),
        next.id().clone(),
        previous.id().clone(),
        title_item.id().clone(),
        quit.id().clone(),
    ];
    if let Err(error) = menu.append_items(&[&play_pause, &next, &previous, &title_item, &quit]) {
        log::error!("tray: menu append failed: {error}");
        return;
    }

    let menu_sender = sender.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let command = if event.id == ids[0] {
            Some(TrayCommand::PlayPause)
        } else if event.id == ids[1] {
            Some(TrayCommand::Next)
        } else if event.id == ids[2] {
            Some(TrayCommand::Previous)
        } else if event.id == ids[4] {
            Some(TrayCommand::Quit)
        } else {
            None
        };

        if let Some(command) = command {
            log::info!("tray: menu {command:?}");
            let _ = menu_sender.send(command);

            if command == TrayCommand::Quit {
                // Leave the blocking message loop after this event is dispatched.
                unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                        thread_id,
                        windows_sys::Win32::UI::WindowsAndMessaging::WM_QUIT,
                        0,
                        0,
                    );
                }
            }
        }
    })));

    let click_sender = sender.clone();
    tray_icon::TrayIconEvent::set_event_handler(Some(move |event| {
        use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};

        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let _ = click_sender.send(TrayCommand::Show);
        }
    }));

    let icon = match Icon::from_rgba(icon_rgba(), 32, 32) {
        Ok(icon) => icon,
        Err(error) => {
            log::error!("tray: icon build failed: {error}");
            return;
        }
    };

    let tray = match TrayIconBuilder::new()
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_tooltip("OPSM")
        .with_menu_on_left_click(false)
        .build()
    {
        Ok(tray) => tray,
        Err(error) => {
            log::error!("tray: tray build failed: {error}");
            return;
        }
    };

    // The shell registers the icon asynchronously; give it a moment, but do
    // not treat a slow shell as a hard failure (tray-icon re-adds it later).
    let mut waited = 0;

    while tray.rect().is_none() && waited < 100 {
        thread::sleep(std::time::Duration::from_millis(10));
        waited += 1;
    }

    if tray.rect().is_none() {
        log::warn!("tray: shell has not registered the icon yet");
    }

    // The handle is only reported once the icon exists.
    let _ = id_sender.send(thread_id);

    log::info!("tray: icon is shown, menu is ready");

    pump_messages(
        &title,
        &lang,
        Items {
            play_pause: &play_pause,
            next: &next,
            previous: &previous,
            quit: &quit,
            title: &title_item,
        },
        &tray,
    );

    drop(tray);
    log::info!("tray: removed");
}

/// Menu items whose text depends on the interface language.
struct Items<'a> {
    play_pause: &'a tray_icon::menu::MenuItem,
    next: &'a tray_icon::menu::MenuItem,
    previous: &'a tray_icon::menu::MenuItem,
    quit: &'a tray_icon::menu::MenuItem,
    title: &'a tray_icon::menu::MenuItem,
}

/// Runs the tray message loop and applies title and language updates on this
/// thread.
fn pump_messages(
    title: &Arc<Mutex<String>>,
    lang: &Arc<Mutex<Lang>>,
    items: Items<'_>,
    tray: &tray_icon::TrayIcon,
) {
    use std::mem::zeroed;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, MSG, TranslateMessage,
    };

    loop {
        // SAFETY: `message` is a plain C struct owned by this stack frame.
        unsafe {
            let mut message: MSG = zeroed();
            let result = GetMessageW(&mut message, std::ptr::null_mut(), 0, 0);

            if result <= 0 {
                break;
            }

            if message.message == WM_TRAY_LANGUAGE {
                let current = lang.lock().map(|lang| *lang).unwrap_or(Lang::Ru);
                let labels = labels(current);
                log::info!("tray: language {}", current.code());
                items.play_pause.set_text(labels.play_pause);
                items.next.set_text(labels.next);
                items.previous.set_text(labels.previous);
                items.quit.set_text(labels.quit);
                continue;
            }

            if message.message == WM_TRAY_UPDATE {
                let current = title.lock().map(|title| title.clone()).unwrap_or_default();

                if !current.is_empty() {
                    log::info!("tray: title {current}");
                    items.title.set_text(&current);
                    let tooltip = if current == "—" {
                        String::from("OPSM")
                    } else {
                        format!("OPSM — {current}")
                    };
                    let _ = tray.set_tooltip(Some(tooltip));
                }

                continue;
            }

            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_spawn_never_panics_without_a_desktop() {
        drop(spawn(crate::i18n::Lang::Ru));
    }

    #[test]
    fn tray_language() {
        let ru = labels(crate::i18n::Lang::Ru);
        let en = labels(crate::i18n::Lang::En);

        assert_eq!(ru.play_pause, "Играть / Пауза");
        assert_eq!(en.play_pause, "Play / Pause");
        assert_eq!(ru.next, "Следующий");
        assert_eq!(en.next, "Next");
        assert_eq!(ru.previous, "Предыдущий");
        assert_eq!(en.previous, "Previous");
        assert_eq!(ru.quit, "Выход");
        assert_eq!(en.quit, "Exit");
    }
}
