//! Audio engine: owns the output device and the current player on its own
//! thread, so the UI never blocks on the disk or the sound card.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender};
use rodio::mixer::Mixer;
use rodio::source::Source;
use rodio::{MixerDeviceSink, Player};

use crate::audio::crossfade;
use crate::audio::device;
use crate::audio::equalizer::{EqSettings, EqShared, EqualizerSource};
use crate::audio::queue::{Queue, QueueTrack, Repeat};
use crate::audio::source;
use crate::audio::visualizer::{BANDS as SPECTRUM_BANDS, Spectrum};
use crate::smart::weights;

const STATE_INTERVAL: Duration = Duration::from_millis(100);
const DEFAULT_CROSSFADE: Duration = Duration::from_secs(30);

/// Commands accepted by the audio engine thread.
#[derive(Debug, Clone)]
pub enum Command {
    SetQueue {
        tracks: Vec<QueueTrack>,
        start: usize,
    },
    /// Removes every slot with this path without restarting playback.
    RemoveFromQueue {
        path: PathBuf,
    },
    /// Adds tracks to the end without touching the current one.
    Enqueue {
        tracks: Vec<QueueTrack>,
    },
    Play,
    Pause,
    Toggle,
    Stop,
    Next,
    Previous,
    Seek(Duration),
    SetVolume(f32),
    SetMuted(bool),
    SetShuffle(bool),
    SetRepeat(Repeat),
    SetWeight {
        path: PathBuf,
        weight: f64,
    },
    SetDisliked {
        path: PathBuf,
        disliked: bool,
    },
    SetExcludeDisliked(bool),
    SetEq {
        enabled: bool,
        gains: [f32; 10],
    },
    SetCrossfade(Duration),
    /// Game mode pauses background ReplayGain analysis.
    SetGameMode(bool),
    SetReplayGain {
        path: PathBuf,
        gain: f32,
        peak: f32,
    },
    SwitchDevice(String),
    Shutdown,
}

/// Playback snapshot sent by the engine to the interface.
#[derive(Debug, Clone)]
pub struct PlaybackState {
    pub playing: bool,
    pub position: Duration,
    pub duration: Option<Duration>,
    pub volume: f32,
    pub muted: bool,
    pub index: Option<usize>,
    pub queue_len: usize,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub device: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Event {
    State(PlaybackState),
    TrackChanged {
        path: PathBuf,
        duration: Option<Duration>,
    },
    /// The track left playback: `completed` is true after a full listen.
    Played {
        path: PathBuf,
        completed: bool,
    },
    ReplayGain {
        path: PathBuf,
        gain: f32,
        peak: f32,
    },
    Error(String),
}

/// Handle to the background audio engine: command channel and event channel.
pub struct Engine {
    commands: Sender<Command>,
    events: Receiver<Event>,
    spectrum: Arc<Spectrum>,
    handle: Option<JoinHandle<()>>,
}

impl Engine {
    pub fn spawn() -> Self {
        let (commands, command_receiver) = crossbeam_channel::unbounded();
        let (event_sender, events) = crossbeam_channel::unbounded();
        let eq = EqShared::new(&EqSettings::default());
        let spectrum = Spectrum::new();
        let paused = Arc::new(AtomicBool::new(false));

        let (thread_eq, thread_spectrum, thread_paused) =
            (eq.clone(), spectrum.clone(), paused.clone());
        let handle = thread::Builder::new()
            .name(String::from("opsm-audio"))
            .spawn(move || {
                run(
                    command_receiver,
                    event_sender,
                    thread_eq,
                    thread_spectrum,
                    thread_paused,
                )
            })
            .expect("failed to spawn audio thread");

        Self {
            commands,
            events,
            spectrum,
            handle: Some(handle),
        }
    }

    pub fn send(&self, command: Command) {
        let _ = self.commands.send(command);
    }

    pub fn events(&self) -> &Receiver<Event> {
        &self.events
    }

    pub fn spectrum(&self) -> [f32; SPECTRUM_BANDS] {
        self.spectrum.levels()
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Shutdown);

        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn run(
    commands: Receiver<Command>,
    events: Sender<Event>,
    eq: Arc<EqShared>,
    spectrum: Arc<Spectrum>,
    paused: Arc<AtomicBool>,
) {
    let mut audio = Audio::new(events, eq, spectrum, paused);

    loop {
        crossbeam_channel::select! {
            recv(commands) -> message => match message {
                Ok(command) => {
                    if !audio.handle(command) {
                        break;
                    }

                    // A stream of commands must not starve the fade ramp.
                    audio.tick();
                }
                Err(_) => break,
            },
            default(Duration::from_millis(50)) => audio.tick(),
        }
    }
}

struct Audio {
    sink: Option<MixerDeviceSink>,
    mixer: Option<Mixer>,
    player: Option<Player>,
    queue: Queue,
    volume: f32,
    muted: bool,
    device: Option<String>,
    playing: bool,
    duration: Option<Duration>,
    last_emit: Instant,
    events: Sender<Event>,
    eq: Arc<EqShared>,
    spectrum: Arc<Spectrum>,
    gain_factor: f32,
    analyzed: HashSet<String>,
    crossfade: Duration,
    fade: Option<Fade>,
    /// One fade attempt per track, so a failed one does not skip the queue.
    fade_attempted: bool,
    /// Track that is currently audible; a failed fade can advance the queue
    /// past unplayable files without changing what is playing.
    current_path: Option<PathBuf>,
    /// Next track opened inside the fade window; the ramp waits for its turn.
    prepared: Option<Prepared>,
    background_paused: Arc<AtomicBool>,
}

/// Next track opened ahead of the ramp so a short track is not silently eaten.
struct Prepared {
    path: PathBuf,
    decoded: Box<dyn Source + Send>,
    next_total: Option<Duration>,
    fade: Duration,
}

/// Two players crossfading: `outgoing` fades out while `incoming` fades in.
struct Fade {
    outgoing: Player,
    incoming: Player,
    outgoing_path: PathBuf,
    incoming_path: PathBuf,
    outgoing_gain: f32,
    incoming_gain: f32,
    total: Duration,
    next_total: Option<Duration>,
    duration: Duration,
}

/// Everything needed to rebuild a running crossfade on another output device.
struct FadeResume {
    outgoing_path: PathBuf,
    incoming_path: PathBuf,
    outgoing_position: Duration,
    incoming_position: Duration,
    outgoing_gain: f32,
    incoming_gain: f32,
    total: Duration,
    next_total: Option<Duration>,
    duration: Duration,
}

impl FadeResume {
    fn remaining(&self) -> Duration {
        self.total.saturating_sub(self.outgoing_position)
    }

    fn progress(&self) -> f32 {
        crossfade::fade_progress(self.remaining(), self.duration)
    }
}

impl Fade {
    /// Both tracks of a transition must react to the same seek, otherwise the
    /// incoming track jumps away from the outgoing one.
    fn players(&self) -> [&Player; 2] {
        [&self.outgoing, &self.incoming]
    }

    fn resume(&self) -> FadeResume {
        FadeResume {
            outgoing_path: self.outgoing_path.clone(),
            incoming_path: self.incoming_path.clone(),
            outgoing_position: self.outgoing.get_pos(),
            incoming_position: self.incoming.get_pos(),
            outgoing_gain: self.outgoing_gain,
            incoming_gain: self.incoming_gain,
            total: self.total,
            next_total: self.next_total,
            duration: self.duration,
        }
    }
}

impl Audio {
    fn new(
        events: Sender<Event>,
        eq: Arc<EqShared>,
        spectrum: Arc<Spectrum>,
        background_paused: Arc<AtomicBool>,
    ) -> Self {
        Self {
            sink: None,
            mixer: None,
            player: None,
            queue: Queue::new(),
            volume: 0.7,
            muted: false,
            device: None,
            playing: false,
            duration: None,
            last_emit: Instant::now(),
            events,
            eq,
            spectrum,
            gain_factor: 1.0,
            analyzed: HashSet::new(),
            crossfade: DEFAULT_CROSSFADE,
            fade: None,
            fade_attempted: false,
            current_path: None,
            prepared: None,
            background_paused,
        }
    }

    fn handle(&mut self, command: Command) -> bool {
        match command {
            Command::SetQueue { tracks, start } => {
                let fading = self.fade.is_some();
                let before = self.queue.current_path().map(PathBuf::from);
                self.end_transition();
                self.queue.set_tracks(tracks, start);

                if let Some(path) = before
                    && !fading
                    && self.queue.current_path() != Some(path.as_path())
                {
                    self.count_user_switch(&path);
                }

                self.start_current(Duration::ZERO, true);
            }
            Command::RemoveFromQueue { path } => {
                let (removed, removed_current) = self.queue.remove_path(&path);

                if removed_current {
                    // The playing file is gone: stop instead of silently
                    // starting the next queue entry.
                    self.fade = None;
                    self.prepared = None;
                    self.player = None;
                    self.current_path = None;
                    self.playing = false;
                    self.duration = None;
                }

                if removed > 0 {
                    self.emit_state();
                }
            }
            Command::Enqueue { tracks } => {
                let first = self.queue.append(tracks);

                if self.player.is_none() {
                    // Nothing is loaded (stopped or the queue just ended), so
                    // the opened file starts instead of waiting at the end.
                    if let Some(index) = first {
                        self.queue.select(index);
                    }

                    self.start_current(Duration::ZERO, true);
                } else {
                    self.emit_state();
                }
            }
            Command::Play => {
                if let Some(fade) = &self.fade {
                    fade.outgoing.play();
                    fade.incoming.play();
                    self.playing = true;
                    self.emit_state();
                } else {
                    match &self.player {
                        Some(player) => {
                            player.play();
                            self.playing = true;
                            self.emit_state();
                        }
                        None => {
                            self.start_current(Duration::ZERO, true);
                        }
                    }
                }
            }
            Command::Pause => {
                if let Some(fade) = &self.fade {
                    fade.outgoing.pause();
                    fade.incoming.pause();
                } else if let Some(player) = &self.player {
                    player.pause();
                }

                self.playing = false;
                self.emit_state();
            }
            Command::Toggle => {
                if self.playing {
                    if let Some(fade) = &self.fade {
                        fade.outgoing.pause();
                        fade.incoming.pause();
                    } else if let Some(player) = &self.player {
                        player.pause();
                    }

                    self.playing = false;
                } else if let Some(fade) = &self.fade {
                    fade.outgoing.play();
                    fade.incoming.play();
                    self.playing = true;
                } else if self.player.is_some() {
                    if let Some(player) = &self.player {
                        player.play();
                    }

                    self.playing = true;
                } else {
                    self.start_current(Duration::ZERO, true);
                }

                self.emit_state();
            }
            Command::Stop => {
                self.fade = None;
                self.prepared = None;
                self.player = None;
                self.current_path = None;
                self.playing = false;
                self.duration = None;
                self.emit_state();
            }
            Command::Next => {
                let fading = self.fade.is_some();
                let before = self.queue.current_path().map(PathBuf::from);
                self.end_transition();
                let advanced = self.queue.next(false).is_some();
                let play = self.playback_after_selection();

                if let Some(path) = before
                    && !fading
                    && advanced
                    && self.queue.current_path() != Some(path.as_path())
                {
                    self.count_user_switch(&path);
                }

                if advanced {
                    self.start_current(Duration::ZERO, play);
                } else {
                    self.player = None;
                    self.current_path = None;
                    self.playing = false;
                    self.duration = None;
                    self.emit_state();
                }
            }
            Command::Previous => {
                let fading = self.fade.is_some();
                let before = self.queue.current_path().map(PathBuf::from);
                self.end_transition();
                let changed = self.queue.previous().is_some();
                let play = self.playback_after_selection();

                if let Some(path) = before
                    && !fading
                    && changed
                    && self.queue.current_path() != Some(path.as_path())
                {
                    self.count_user_switch(&path);
                }

                if changed {
                    self.start_current(Duration::ZERO, play);
                }
            }
            Command::Seek(position) => self.seek(position),
            Command::SetVolume(volume) => {
                self.volume = volume.clamp(0.0, 1.0);
                self.apply_volume();
                self.emit_state();
            }
            Command::SetMuted(muted) => {
                self.muted = muted;
                self.apply_volume();
                self.emit_state();
            }
            Command::SetShuffle(shuffle) => {
                self.prepared = None;
                self.queue.set_shuffle(shuffle);
                self.emit_state();
            }
            Command::SetRepeat(repeat) => {
                self.prepared = None;
                self.queue.set_repeat(repeat);
                self.emit_state();
            }
            Command::SetWeight { path, weight } => {
                self.prepared = None;
                self.queue.set_weight(&path, weight);
            }
            Command::SetDisliked { path, disliked } => {
                self.prepared = None;
                self.queue.set_disliked(&path, disliked);
            }
            Command::SetExcludeDisliked(exclude) => {
                self.prepared = None;
                self.queue.set_exclude_disliked(exclude);
            }
            Command::SetEq { enabled, gains } => {
                self.eq.set(&EqSettings { enabled, gains });
            }
            Command::SetCrossfade(duration) => {
                self.crossfade = duration;

                if duration.is_zero() {
                    self.prepared = None;
                    self.end_transition();
                }
            }
            Command::SetGameMode(game_mode) => {
                self.background_paused.store(game_mode, Ordering::Relaxed);

                if !game_mode && let Some(needed) = self.queue.current_needs_gain() {
                    self.spawn_replay_analysis(&needed);
                }
            }
            Command::SetReplayGain { path, gain, peak } => {
                let factor = replay_factor(gain, Some(peak));
                let current = self.queue.current_path() == Some(path.as_path());
                self.queue.set_replay_gain(&path, gain, peak);

                if let Some(fade) = &mut self.fade {
                    if path == fade.outgoing_path {
                        fade.outgoing_gain = factor;
                    }

                    if current {
                        fade.incoming_gain = factor;
                    }

                    self.apply_volume();
                } else if current {
                    self.gain_factor = factor;
                    self.apply_volume();
                    self.emit_state();
                }
            }
            Command::SwitchDevice(name) => {
                self.prepared = None;
                self.end_transition();
                self.switch_device(&name);
            }
            Command::Shutdown => return false,
        }

        true
    }

    fn tick(&mut self) {
        if self.fade.is_some() {
            self.advance_fade();
        }

        if self.playing && self.fade.is_none() {
            let Some(player) = &self.player else {
                self.playing = false;
                return;
            };

            if player.empty() {
                if let Some(path) = self.current_path.clone() {
                    let _ = self.events.send(Event::Played {
                        path,
                        completed: true,
                    });
                }

                if self.queue.next(true).is_some() {
                    self.start_current(Duration::ZERO, true);
                } else {
                    self.player = None;
                    self.current_path = None;
                    self.playing = false;
                    self.duration = None;
                    self.emit_state();
                }

                return;
            }

            self.maybe_start_fade();
        }

        if self.playing && self.last_emit.elapsed() >= STATE_INTERVAL {
            self.emit_state();
        }
    }

    /// Prepares the next track inside the fade window and starts the ramp only
    /// once the shortened fade fits: a short next track must not lose its
    /// opening seconds while it plays at zero volume.
    fn maybe_start_fade(&mut self) {
        if self.crossfade.is_zero() {
            return;
        }

        if let Some(prepared_fade) = self.prepared.as_ref().map(|prepared| prepared.fade) {
            let (Some(total), Some(player)) = (self.duration, &self.player) else {
                return;
            };

            if total.saturating_sub(player.get_pos()) <= prepared_fade {
                self.commit_fade();
            }

            return;
        }

        if self.fade_attempted {
            return;
        }

        let (Some(total), Some(player)) = (self.duration, &self.player) else {
            return;
        };

        let remaining = total.saturating_sub(player.get_pos());
        if !crossfade::in_window(remaining, self.crossfade, total) {
            return;
        }

        self.fade_attempted = true;
        self.prepare_fade(total, remaining);
    }

    /// Opens the next file and keeps its source ready without moving the queue,
    /// so a fade that never starts leaves playback and the queue untouched.
    fn prepare_fade(&mut self, total: Duration, remaining: Duration) {
        let Some(next_path) = self.queue.peek_next(true) else {
            return;
        };
        let Ok(decoded) = source::open(&next_path) else {
            return;
        };

        let next_total = decoded.total_duration();
        let fade = crossfade::fade_duration(total, next_total.unwrap_or(total), self.crossfade);

        if fade.is_zero() {
            return;
        }

        self.prepared = Some(Prepared {
            path: next_path,
            decoded,
            next_total,
            fade,
        });

        if remaining <= fade {
            self.commit_fade();
        }
    }

    /// Advances the queue and runs both players for the fade. The outgoing
    /// track is reported as fully played when the ramp ends.
    fn commit_fade(&mut self) {
        let Some(prepared) = self.prepared.take() else {
            return;
        };
        let Some(total) = self.duration else {
            return;
        };
        if !self.ensure_sink() {
            return;
        }
        if self.queue.next(true).is_none() {
            return;
        }
        let Some(path) = self.queue.current_path().map(PathBuf::from) else {
            return;
        };

        // The peek and the real pick can differ if the queue changed while the
        // window was open; the fetched file wins.
        let (decoded, next_total, fade) = if path == prepared.path {
            (prepared.decoded, prepared.next_total, prepared.fade)
        } else {
            let Ok(decoded) = source::open(&path) else {
                return;
            };
            let next_total = decoded.total_duration();
            let fade = crossfade::fade_duration(total, next_total.unwrap_or(total), self.crossfade);
            (decoded, next_total, fade)
        };

        if fade.is_zero() {
            return;
        }

        log::info!(
            "crossfade: {} -> {} over {:.1} s",
            self.current_path
                .as_deref()
                .map_or_else(|| String::from("?"), file_name),
            file_name(&path),
            fade.as_secs_f32()
        );

        if let Some(needed) = self.queue.current_needs_gain() {
            self.spawn_replay_analysis(&needed);
        }

        let incoming_gain = self
            .queue
            .current_replay_gain()
            .map(|(gain, peak)| replay_factor(gain, peak))
            .unwrap_or(1.0);

        let Some(outgoing) = self.player.take() else {
            return;
        };
        let Some(mixer) = self.mixer.clone() else {
            self.player = Some(outgoing);
            return;
        };

        let incoming = Player::connect_new(&mixer);
        incoming.set_volume(0.0);
        incoming.append(EqualizerSource::new(
            decoded,
            self.eq.clone(),
            self.spectrum.clone(),
        ));
        incoming.play();

        let Some(outgoing_path) = self.current_path.clone() else {
            return;
        };
        self.duration = next_total;
        self.current_path = Some(path.clone());
        self.fade = Some(Fade {
            outgoing,
            incoming,
            outgoing_path,
            incoming_path: path.clone(),
            outgoing_gain: self.gain_factor,
            incoming_gain,
            total,
            next_total,
            duration: fade,
        });

        let _ = self.events.send(Event::TrackChanged {
            path,
            duration: next_total,
        });
        self.emit_state();
    }

    /// Resets the fade attempt flag and adopts the incoming player.
    fn adopt_incoming(&mut self, finished: bool) {
        let Some(fade) = self.fade.take() else {
            return;
        };

        self.player = Some(fade.incoming);
        self.duration = fade.next_total;
        self.current_path = Some(fade.incoming_path);
        self.gain_factor = fade.incoming_gain;
        self.fade_attempted = false;
        self.apply_volume();

        if finished {
            let _ = self.events.send(Event::Played {
                path: fade.outgoing_path,
                completed: true,
            });
        }

        self.emit_state();
    }

    /// Drops the transition without a weight event, keeping the incoming track.
    fn end_transition(&mut self) {
        self.adopt_incoming(false);
    }

    fn advance_fade(&mut self) {
        let Some(fade) = &self.fade else {
            return;
        };

        let remaining = fade.total.saturating_sub(fade.outgoing.get_pos());
        let progress = crossfade::fade_progress(remaining, fade.duration);

        if fade.incoming.empty() && progress < 1.0 {
            // Unknown-length next track ran out under the fade. Keep the
            // outgoing until its own end instead of adopting a dead player.
            let fade = self.fade.take().expect("fade is present");
            self.player = Some(fade.outgoing);
            self.duration = Some(fade.total);
            self.current_path = Some(fade.outgoing_path);
            self.gain_factor = fade.outgoing_gain;
            self.fade_attempted = false;
            self.apply_volume();
            return;
        }

        self.set_fade_volumes(progress);

        if progress >= 1.0 || fade.outgoing.empty() {
            self.adopt_incoming(true);
        }
    }

    fn set_fade_volumes(&self, progress: f32) {
        let Some(fade) = &self.fade else {
            return;
        };

        let base = self.base_volume();
        let (outgoing, incoming) = crossfade::gains(progress);
        fade.outgoing
            .set_volume(base * fade.outgoing_gain * outgoing);
        fade.incoming
            .set_volume(base * fade.incoming_gain * incoming);
    }

    /// Selection keeps the paused state; with no track loaded it starts playing.
    fn playback_after_selection(&self) -> bool {
        if self.player.is_some() {
            self.playing
        } else {
            true
        }
    }

    /// A user switch inside the first 30 seconds lowers the weight.
    fn count_user_switch(&self, path: &Path) {
        let Some(player) = self.player.as_ref() else {
            return;
        };

        let duration = self.duration.unwrap_or_default();
        let position = player.get_pos();

        if weights::is_skip(position, duration) {
            let _ = self.events.send(Event::Played {
                path: path.to_path_buf(),
                completed: false,
            });
        }
    }

    /// ReplayGain analysis runs at most once per path in this session; the
    /// database remembers finished results for later runs.
    fn spawn_replay_analysis(&mut self, path: &Path) {
        // While game mode is on, a new decoder would only sit paused with an
        // open file; the current track is started when the mode ends.
        if self.background_paused.load(Ordering::Relaxed) {
            return;
        }

        let key = path.to_string_lossy().into_owned();

        if !self.analyzed.insert(key) {
            return;
        }

        let events = self.events.clone();
        let paused = self.background_paused.clone();
        let needed = path.to_path_buf();
        let _ = thread::Builder::new()
            .name(String::from("opsm-replaygain"))
            .spawn(move || {
                if let Some((gain, peak)) = analyze_replay_gain(&needed, &paused) {
                    let _ = events.send(Event::ReplayGain {
                        path: needed,
                        gain,
                        peak,
                    });
                }
            });
    }

    fn start_current(&mut self, position: Duration, play: bool) -> bool {
        if !self.ensure_sink() {
            return false;
        }

        self.fade = None;
        self.prepared = None;
        self.fade_attempted = false;
        let mut attempts = 0;

        loop {
            attempts += 1;

            let Some(path) = self.queue.current_path().map(PathBuf::from) else {
                self.player = None;
                self.current_path = None;
                self.playing = false;
                self.emit_state();
                return false;
            };

            match source::open(&path) {
                Ok(decoded) => {
                    if let Some(needed) = self.queue.current_needs_gain() {
                        self.spawn_replay_analysis(&needed);
                    }

                    let duration = decoded.total_duration();
                    let Some(mixer) = self.mixer.clone() else {
                        return false;
                    };

                    let player = Player::connect_new(&mixer);
                    self.gain_factor = self
                        .queue
                        .current_replay_gain()
                        .map(|(gain, peak)| replay_factor(gain, peak))
                        .unwrap_or(1.0);
                    player.set_volume(self.effective_volume());
                    player.append(EqualizerSource::new(
                        decoded,
                        self.eq.clone(),
                        self.spectrum.clone(),
                    ));

                    if position > Duration::ZERO {
                        let _ = player.try_seek(position);
                    }

                    if !play {
                        player.pause();
                    }

                    self.player = Some(player);
                    self.playing = play;
                    self.duration = duration;
                    self.current_path = Some(path.clone());
                    self.last_emit = Instant::now();

                    let _ = self.events.send(Event::TrackChanged { path, duration });
                    self.emit_state();

                    return true;
                }
                Err(error) => {
                    self.error(format!("{}: {error}", path.display()));

                    if attempts > self.queue.len() || self.queue.next(false).is_none() {
                        self.player = None;
                        self.playing = false;
                        self.duration = None;
                        self.current_path = None;
                        self.emit_state();
                        return false;
                    }
                }
            }
        }
    }

    fn ensure_sink(&mut self) -> bool {
        if self.sink.is_some() || self.mixer.is_some() {
            return true;
        }

        match device::open_default() {
            Ok(sink) => {
                self.mixer = Some(sink.mixer().clone());
                self.sink = Some(sink);
                self.device = device::default_name();
                true
            }
            Err(error) => {
                self.error(error);
                false
            }
        }
    }

    fn switch_device(&mut self, name: &str) {
        let has_track = self.player.is_some() && self.queue.current_path().is_some();
        let position = self
            .player
            .as_ref()
            .map(Player::get_pos)
            .unwrap_or_default();
        let was_playing = self.playing;

        let device = match device::find(name) {
            Ok(device) => device,
            Err(error) => {
                self.error(error);
                // The interface labels the device from this state, so it must
                // learn that the switch did not happen.
                self.emit_state();
                return;
            }
        };

        let opened =
            rodio::DeviceSinkBuilder::from_device(device).and_then(|builder| builder.open_stream());

        let sink = match opened {
            Ok(sink) => {
                self.device = Some(name.to_owned());
                Some(sink)
            }
            Err(error) => {
                self.error(format!("device {name}: {error}"));

                // Fall back to the default device and report it honestly.
                match device::open_default() {
                    Ok(sink) => {
                        self.device = device::default_name();
                        Some(sink)
                    }
                    Err(default_error) => {
                        self.error(default_error);
                        None
                    }
                }
            }
        };

        let Some(sink) = sink else {
            self.sink = None;
            self.mixer = None;
            self.player = None;
            self.emit_state();
            return;
        };

        self.mixer = Some(sink.mixer().clone());
        self.sink = Some(sink);

        if self.resume_fade_after_output_change() {
            self.emit_state();
            return;
        }

        self.player = None;
        self.end_transition();

        if has_track {
            self.start_current(position, was_playing);
        } else {
            self.emit_state();
        }
    }

    /// Reconnects both players of a running crossfade to the current mixer.
    /// Returns false when there is no fade, or when neither side could be
    /// reopened (the caller then starts the current track from scratch).
    fn resume_fade_after_output_change(&mut self) -> bool {
        let Some(fade) = self.fade.take() else {
            return false;
        };
        let resume = fade.resume();
        drop(fade);

        let outgoing = self.reopen_player(&resume.outgoing_path, resume.outgoing_position);
        let incoming = self.reopen_player(&resume.incoming_path, resume.incoming_position);

        match (outgoing, incoming) {
            (Some(outgoing), Some(incoming)) => {
                let progress = resume.progress();
                log::info!(
                    "crossfade: resumed on the new device, outgoing at {:.1} s, {:.1} s left",
                    resume.outgoing_position.as_secs_f32(),
                    resume.remaining().as_secs_f32()
                );
                self.fade = Some(Fade {
                    outgoing,
                    incoming,
                    outgoing_path: resume.outgoing_path.clone(),
                    incoming_path: resume.incoming_path.clone(),
                    outgoing_gain: resume.outgoing_gain,
                    incoming_gain: resume.incoming_gain,
                    total: resume.total,
                    next_total: resume.next_total,
                    duration: resume.duration,
                });
                self.set_fade_volumes(progress);
                self.current_path = Some(resume.incoming_path);
                self.duration = resume.next_total;
                self.gain_factor = resume.incoming_gain;

                match (&self.fade, self.playing) {
                    (Some(fade), true) => {
                        fade.outgoing.play();
                        fade.incoming.play();
                    }
                    (Some(fade), false) => {
                        fade.outgoing.pause();
                        fade.incoming.pause();
                    }
                    (None, _) => {}
                }

                true
            }
            (outgoing, incoming) => {
                // The fade cannot continue, but at least one track survived.
                self.error(String::from("crossfade: не удалось переоткрыть треки"));

                if let Some(incoming) = incoming {
                    self.player = Some(incoming);
                    self.duration = resume.next_total;
                    self.current_path = Some(resume.incoming_path.clone());
                    self.gain_factor = resume.incoming_gain;
                } else if let Some(outgoing) = outgoing {
                    self.player = Some(outgoing);
                    self.duration = Some(resume.total);
                    self.current_path = Some(resume.outgoing_path.clone());
                    self.gain_factor = resume.outgoing_gain;
                } else {
                    return false;
                }

                if !self.playing
                    && let Some(player) = &self.player
                {
                    player.pause();
                }

                self.fade_attempted = false;
                self.apply_volume();
                true
            }
        }
    }

    fn reopen_player(&self, path: &Path, position: Duration) -> Option<Player> {
        let decoded = match source::open(path) {
            Ok(decoded) => decoded,
            Err(error) => {
                self.error(format!("{}: {error}", path.display()));
                return None;
            }
        };
        let mixer = self.mixer.as_ref()?;
        let player = Player::connect_new(mixer);
        player.set_volume(0.0);
        player.append(EqualizerSource::new(
            decoded,
            self.eq.clone(),
            self.spectrum.clone(),
        ));

        if position > Duration::ZERO {
            let _ = player.try_seek(position);
        }

        Some(player)
    }

    /// Moves the whole transition, not only the track that is already sounding.
    fn seek(&mut self, position: Duration) {
        let mut failure = None;
        if let Some(fade) = &self.fade {
            for player in fade.players() {
                if let Err(error) = player.try_seek(position) {
                    failure = failure.or(Some(error));
                }
            }
        } else if let Some(player) = &self.player
            && let Err(error) = player.try_seek(position)
        {
            failure = Some(error);
        }

        match failure {
            Some(error) => self.error(format!("seek failed: {error}")),
            None => self.emit_state(),
        }
    }

    fn apply_volume(&mut self) {
        if let Some(fade) = &self.fade {
            let remaining = fade.total.saturating_sub(fade.outgoing.get_pos());
            let progress = crossfade::fade_progress(remaining, fade.duration);
            self.set_fade_volumes(progress);
        } else if let Some(player) = &self.player {
            player.set_volume(self.effective_volume());
        }
    }

    fn base_volume(&self) -> f32 {
        if self.muted { 0.0 } else { self.volume }
    }

    fn effective_volume(&self) -> f32 {
        self.base_volume() * self.gain_factor
    }

    fn emit_state(&mut self) {
        self.last_emit = Instant::now();

        let position = self
            .fade
            .as_ref()
            .map(|fade| fade.incoming.get_pos())
            .or_else(|| self.player.as_ref().map(Player::get_pos))
            .unwrap_or_default();

        let _ = self.events.send(Event::State(PlaybackState {
            playing: self.playing,
            position,
            duration: self.duration,
            volume: self.volume,
            muted: self.muted,
            index: self.queue.current_index(),
            queue_len: self.queue.len(),
            shuffle: self.queue.shuffle(),
            repeat: self.queue.repeat(),
            device: self.device.clone(),
        }));
    }

    fn error(&self, message: String) {
        let _ = self.events.send(Event::Error(message));
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// ReplayGain in dB with an optional peak limit, never boosting a clip.
pub fn replay_factor(gain_db: f32, peak: Option<f32>) -> f32 {
    let linear = 10f32.powf(gain_db.clamp(-24.0, 12.0) / 20.0);

    match peak {
        Some(peak) if peak > 0.0 => linear.min(1.0 / peak),
        _ => linear,
    }
}

fn analyze_replay_gain(path: &Path, paused: &AtomicBool) -> Option<(f32, f32)> {
    let decoded = source::open(path).ok()?;
    let mut sum = 0.0f64;
    let mut peak = 0.0f32;
    let mut count = 0u64;

    for (index, sample) in decoded.enumerate() {
        if index % 8192 == 0 && paused.load(Ordering::Relaxed) {
            // Game mode: hold the analysis and resume from the same place.
            while paused.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(100));
            }
        }

        peak = peak.max(sample.abs());
        sum += (sample as f64) * (sample as f64);
        count += 1;
    }

    if count == 0 {
        return None;
    }

    let rms = (sum / count as f64).sqrt() as f32;

    Some((gain_from_rms(rms), peak))
}

/// Target -18 dBFS, clamped to a sane ±12 dB.
fn gain_from_rms(rms: f32) -> f32 {
    if rms <= 1e-4 {
        0.0
    } else {
        (-18.0 - 20.0 * rms.log10()).clamp(-12.0, 12.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The plan a device switch uses to rebuild a crossfade must keep the
    /// outgoing track and the remaining part of its fade.
    #[test]
    fn crossfade_device() {
        let resume = FadeResume {
            outgoing_path: PathBuf::from("outgoing.flac"),
            incoming_path: PathBuf::from("incoming.flac"),
            outgoing_position: Duration::from_secs(225),
            incoming_position: Duration::from_secs(3),
            outgoing_gain: 0.8,
            incoming_gain: 1.1,
            total: Duration::from_secs(240),
            next_total: Some(Duration::from_secs(200)),
            duration: Duration::from_secs(30),
        };

        assert_eq!(resume.remaining(), Duration::from_secs(15));
        assert_eq!(resume.outgoing_path, PathBuf::from("outgoing.flac"));

        let progress = resume.progress();
        assert!(progress > 0.0 && progress < 1.0, "progress {progress}");

        // The rebuild path must keep both players instead of dropping the
        // outgoing track. Players run on in-memory mixers, so no device is
        // touched here.
        let outgoing_path = write_test_wav_named("resume-outgoing");
        let incoming_path = write_test_wav_named("resume-incoming");
        let (sender, _receiver) = crossbeam_channel::unbounded();
        let eq = EqShared::new(&EqSettings::default());
        let spectrum = Spectrum::new();
        let mut audio = Audio::new(
            sender,
            eq.clone(),
            spectrum.clone(),
            Arc::new(AtomicBool::new(false)),
        );
        let (first_mixer, _first_sink) = test_mixer();
        let (second_mixer, _second_sink) = test_mixer();
        audio.mixer = Some(first_mixer.clone());

        let player = |path: &PathBuf| {
            let player = Player::connect_new(&first_mixer);
            player.append(EqualizerSource::new(
                source::open(path).expect("open test wav"),
                eq.clone(),
                spectrum.clone(),
            ));
            player
        };
        audio.fade = Some(Fade {
            outgoing: player(&outgoing_path),
            incoming: player(&incoming_path),
            outgoing_path: outgoing_path.clone(),
            incoming_path: incoming_path.clone(),
            outgoing_gain: 0.8,
            incoming_gain: 1.1,
            total: Duration::from_secs(2),
            next_total: Some(Duration::from_secs(2)),
            duration: Duration::from_secs(1),
        });
        audio.mixer = Some(second_mixer);

        assert!(audio.resume_fade_after_output_change());

        let fade = audio
            .fade
            .as_ref()
            .expect("fade continues on the new mixer");
        assert_eq!(fade.outgoing_path, outgoing_path);
        assert_eq!(fade.incoming_path, incoming_path);
        assert!(!fade.outgoing.empty(), "outgoing track survives");
        assert!(!fade.incoming.empty(), "incoming track survives");

        let _ = std::fs::remove_file(outgoing_path);
        let _ = std::fs::remove_file(incoming_path);
    }

    #[test]
    fn removing_a_queue_path_does_not_restart_playback() {
        let (sender, _receiver) = crossbeam_channel::unbounded();
        let mut audio = Audio::new(
            sender,
            EqShared::new(&EqSettings::default()),
            Spectrum::new(),
            Arc::new(AtomicBool::new(false)),
        );
        audio.queue.set_tracks(
            vec![
                QueueTrack::new(PathBuf::from("a.mp3")),
                QueueTrack::new(PathBuf::from("b.mp3")),
                QueueTrack::new(PathBuf::from("c.mp3")),
            ],
            1,
        );

        audio.handle(Command::RemoveFromQueue {
            path: PathBuf::from("a.mp3"),
        });

        assert_eq!(audio.queue.current_path(), Some(Path::new("b.mp3")));
        assert_eq!(audio.queue.current_index(), Some(0));
        assert_eq!(audio.queue.len(), 2);

        audio.handle(Command::RemoveFromQueue {
            path: PathBuf::from("b.mp3"),
        });

        assert_eq!(audio.queue.current_path(), None);
        assert_eq!(audio.queue.len(), 1);
        assert_eq!(audio.current_path, None);
        assert!(!audio.playing);
    }

    fn test_mixer() -> (Mixer, rodio::mixer::MixerSource) {
        rodio::mixer::mixer(
            rodio::ChannelCount::new(2).expect("two channels"),
            rodio::SampleRate::new(48_000).expect("sample rate"),
        )
    }

    #[test]
    fn crossfade_seek_targets_both_players() {
        // rodio cannot seek a player whose output is not consumed, so this only
        // checks that the seek is routed to both tracks; the decoder itself is
        // covered by `audio::equalizer::tests::wrapped_source_seeks`.
        let outgoing_path = write_test_wav_named("seek-outgoing");
        let incoming_path = write_test_wav_named("seek-incoming");
        let (mixer, _sink) = test_mixer();
        let eq = EqShared::new(&EqSettings::default());
        let spectrum = Spectrum::new();
        let player = |path: &PathBuf| {
            let player = Player::connect_new(&mixer);
            player.append(EqualizerSource::new(
                source::open(path).expect("open test wav"),
                eq.clone(),
                spectrum.clone(),
            ));
            player
        };
        let fade = Fade {
            outgoing: player(&outgoing_path),
            incoming: player(&incoming_path),
            outgoing_path: outgoing_path.clone(),
            incoming_path: incoming_path.clone(),
            outgoing_gain: 0.6,
            incoming_gain: 0.4,
            total: Duration::from_secs(3),
            next_total: Some(Duration::from_secs(2)),
            duration: Duration::from_secs(1),
        };

        let players = fade.players();
        assert_eq!(players.len(), 2, "the seek must move both tracks");
        assert!(std::ptr::eq(players[0], &fade.outgoing));
        assert!(std::ptr::eq(players[1], &fade.incoming));

        let _ = std::fs::remove_file(outgoing_path);
        let _ = std::fs::remove_file(incoming_path);
    }

    #[test]
    fn negative_gain_lowers_volume() {
        assert!(replay_factor(-6.0, None) < 0.51);
        assert!(replay_factor(-6.0, None) > 0.49);
    }

    #[test]
    fn peak_limits_boost() {
        assert_eq!(replay_factor(12.0, Some(0.5)), 2.0);
        assert!(replay_factor(6.0, Some(0.9)) <= 1.0 / 0.9);
    }

    #[test]
    fn zero_gain_is_neutral() {
        assert_eq!(replay_factor(0.0, None), 1.0);
    }

    #[test]
    fn rms_gain_targets_minus_eighteen_db() {
        assert_eq!(gain_from_rms(1.0), -12.0);
        assert!((gain_from_rms(0.5) + 11.98).abs() < 0.1);
        assert_eq!(gain_from_rms(0.0), 0.0);
    }

    /// 8-bit-free 16-bit PCM mono WAV: one second of silence at 8 kHz.
    fn write_test_wav() -> PathBuf {
        write_test_wav_named("pause")
    }

    fn write_test_wav_named(name: &str) -> PathBuf {
        use std::io::Write;

        let rate = 8_000u32;
        let samples = rate;
        let data_size = samples * 2;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&rate.to_le_bytes());
        bytes.extend_from_slice(&(rate * 2).to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_size.to_le_bytes());
        bytes.extend_from_slice(&vec![0u8; data_size as usize]);

        let path = std::env::temp_dir().join(format!("opsm-{name}-{}.wav", std::process::id()));
        let mut file = std::fs::File::create(&path).expect("create test wav");
        file.write_all(&bytes).expect("write test wav");
        path
    }

    #[test]
    fn replay_gain_analysis_waits_while_paused() {
        let path = write_test_wav();
        let paused = Arc::new(AtomicBool::new(true));
        let (sender, receiver) = std::sync::mpsc::channel();
        let flag = paused.clone();
        let file = path.clone();

        std::thread::spawn(move || {
            let _ = sender.send(analyze_replay_gain(&file, &flag));
        });

        assert!(
            receiver.recv_timeout(Duration::from_millis(300)).is_err(),
            "analysis finished while paused"
        );

        paused.store(false, Ordering::Relaxed);
        let result = receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("analysis resumes and finishes");
        assert!(result.is_some());

        let _ = std::fs::remove_file(path);
    }
}
