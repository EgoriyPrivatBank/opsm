//! One running instance: a later launch forwards its files to the first one
//! and exits, so double-clicking a track reuses the running player.

use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::thread;

use crossbeam_channel::{Receiver, unbounded};
use interprocess::local_socket::{GenericNamespaced, ListenerOptions, Stream, prelude::*};

const NAME_PREFIX: &str = "opsm.single-instance";

/// Named pipes are machine-wide, so the user name keeps two Windows accounts
/// from fighting over one socket.
fn socket_name() -> String {
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| String::from("local"));
    let user: String = user
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
                character
            } else {
                '_'
            }
        })
        .collect();

    format!("{NAME_PREFIX}-{user}")
}

/// Result of the startup claim: either this process owns the socket and
/// receives forwarded paths, or another instance is already running.
pub enum Role {
    Primary(Receiver<Vec<String>>),
    Secondary,
}

/// Claims the single-instance socket or reports that someone else owns it.
pub fn claim() -> Role {
    // A running instance answers immediately; retries cover a slow start.
    for _ in 0..3 {
        if can_connect() {
            return Role::Secondary;
        }

        thread::sleep(std::time::Duration::from_millis(60));
    }

    let Ok(name) = socket_name().to_ns_name::<GenericNamespaced>() else {
        return Role::Primary(dead_channel());
    };

    let listener = match ListenerOptions::new().name(name).create_sync() {
        Ok(listener) => listener,
        Err(error) if name_is_taken(&error) => return Role::Secondary,
        Err(error) => {
            log::warn!("single instance: cannot listen: {error}");
            return Role::Primary(dead_channel());
        }
    };

    let (sender, receiver) = unbounded();

    let _ = thread::Builder::new()
        .name(String::from("opsm-single-instance"))
        .spawn(move || {
            for connection in listener.incoming().flatten() {
                let mut text = String::new();

                // A client sends paths and closes; empty means "just show up".
                if connection.take(1 << 20).read_to_string(&mut text).is_ok() {
                    let _ = sender.send(parse_paths(&text));
                }
            }
        });

    Role::Primary(receiver)
}

/// Sends the paths to the instance owning the socket.
pub fn forward(paths: &[PathBuf]) -> bool {
    let Ok(name) = socket_name().to_ns_name::<GenericNamespaced>() else {
        return false;
    };
    let Ok(mut stream) = Stream::connect(name) else {
        return false;
    };

    stream.write_all(format_paths(paths).as_bytes()).is_ok()
}

fn format_paths(paths: &[PathBuf]) -> String {
    let mut text = String::new();

    for path in paths {
        text.push_str(&path.to_string_lossy());
        text.push('\n');
    }

    text
}

fn parse_paths(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

fn dead_channel() -> Receiver<Vec<String>> {
    unbounded().1
}

fn can_connect() -> bool {
    let Ok(name) = socket_name().to_ns_name::<GenericNamespaced>() else {
        return false;
    };

    Stream::connect(name).is_ok()
}

/// Windows reports a duplicate named pipe as access denied, not `AddrInUse`.
fn name_is_taken(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::AddrInUse || error.raw_os_error() == Some(5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_round_trip_as_lines() {
        let paths = vec![
            PathBuf::from(r"C:\Music\One Two.mp3"),
            PathBuf::from(r"D:\Альбом\track.flac"),
        ];

        assert_eq!(
            parse_paths(&format_paths(&paths)),
            vec![r"C:\Music\One Two.mp3", r"D:\Альбом\track.flac"]
        );
    }

    #[test]
    fn empty_message_keeps_no_paths() {
        assert!(parse_paths("").is_empty());
        assert!(parse_paths("\n \n").is_empty());
    }

    #[test]
    fn forwarding_reaches_the_listener() {
        let Role::Primary(receiver) = claim() else {
            // A running player owns the socket on this machine.
            return;
        };

        let path = PathBuf::from(r"C:\Music\Forwarded.mp3");
        let sender = std::thread::spawn(move || forward(&[path]));

        let received = receiver
            .recv_timeout(std::time::Duration::from_secs(3))
            .expect("forwarded paths reach the listener");

        assert!(sender.join().expect("forward thread"));
        assert_eq!(received, vec![r"C:\Music\Forwarded.mp3"]);
    }
}
