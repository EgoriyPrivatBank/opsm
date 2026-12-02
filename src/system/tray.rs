//! Windows tray icon living on its own thread with its own message loop,
//! so the iced/winit loop is never blocked by the tray.

use std::sync::Arc;
use std::thread;

use crossbeam_channel::Receiver;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    PlayPause,
    Next,
    Previous,
    Quit,
}

/// Handle to the running tray. Dropping it removes the icon.
pub struct Tray {
    pub commands: Receiver<TrayCommand>,
    thread_id: u32,
}

impl Tray {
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

/// Starts the tray thread and returns its handle.
pub fn spawn() -> Tray {
    let (commands, receiver) = crossbeam_channel::unbounded();
    let (id_sender, id_receiver) = std::sync::mpsc::channel();

    thread::Builder::new()
        .name(String::from("opsm-tray"))
        .spawn(move || run(commands, id_sender))
        .expect("failed to spawn tray thread");

    let thread_id = id_receiver.recv().expect("tray thread did not start");

    Tray {
        commands: receiver,
        thread_id,
    }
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

fn run(sender: crossbeam_channel::Sender<TrayCommand>, id_sender: std::sync::mpsc::Sender<u32>) {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, TrayIconBuilder};

    // The message loop must run on the thread that creates the icon.
    let thread_id = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    let _ = id_sender.send(thread_id);

    let menu = Menu::new();
    let play_pause = MenuItem::new("Play / Pause", true, None);
    let next = MenuItem::new("Next", true, None);
    let previous = MenuItem::new("Previous", true, None);
    let quit = MenuItem::new("Quit", true, None);

    let ids = [
        play_pause.id().clone(),
        next.id().clone(),
        previous.id().clone(),
        quit.id().clone(),
    ];

    if let Err(error) = menu.append_items(&[&play_pause, &next, &previous, &quit]) {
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
        } else if event.id == ids[3] {
            Some(TrayCommand::Quit)
        } else {
            None
        };

        if let Some(command) = command {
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
        .build()
    {
        Ok(tray) => tray,
        Err(error) => {
            log::error!("tray: tray build failed: {error}");
            return;
        }
    };

    log::info!("tray: icon is shown, menu is ready");

    pump_messages();

    drop(tray);
    log::info!("tray: removed");
}

#[cfg(windows)]
fn pump_messages() {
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

            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
