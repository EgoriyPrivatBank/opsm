//! Playback queue: order, repeat and shuffle. No I/O, so it is fully tested.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Repeat {
    #[default]
    Off,
    One,
    All,
}

#[derive(Debug, Default)]
pub struct Queue {
    tracks: Vec<PathBuf>,
    current: Option<usize>,
    shuffle: bool,
    repeat: Repeat,
    /// Visit order. With shuffle enabled it is a permutation whose first
    /// element is the current track, so "next" never repeats it immediately.
    order: Vec<usize>,
    cursor: usize,
    seed: u64,
}

impl Queue {
    pub fn new() -> Self {
        Self {
            seed: seed_from_clock(),
            ..Self::default()
        }
    }

    pub fn set_tracks(&mut self, tracks: Vec<PathBuf>, start: usize) {
        self.tracks = tracks;
        self.current = if self.tracks.is_empty() {
            None
        } else {
            Some(start.min(self.tracks.len() - 1))
        };

        self.rebuild_order();
    }

    pub fn set_shuffle(&mut self, shuffle: bool) {
        self.shuffle = shuffle;
        self.rebuild_order();
    }

    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.repeat = repeat;
    }

    pub fn repeat(&self) -> Repeat {
        self.repeat
    }

    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    pub fn current_path(&self) -> Option<&Path> {
        self.tracks.get(self.current?).map(PathBuf::as_path)
    }

    pub fn next(&mut self, auto_advance: bool) -> Option<usize> {
        let current = self.current?;

        if auto_advance && self.repeat == Repeat::One {
            return Some(current);
        }

        if self.shuffle {
            if self.cursor + 1 < self.order.len() {
                self.cursor += 1;
                self.current = Some(self.order[self.cursor]);
                return self.current;
            }

            if self.repeat != Repeat::All || self.order.is_empty() {
                return None;
            }

            if self.order.len() == 1 {
                return Some(current);
            }

            self.reshuffle_around(current);
            self.cursor = 1;
            self.current = Some(self.order[self.cursor]);

            return self.current;
        }

        if current + 1 < self.tracks.len() {
            self.current = Some(current + 1);
        } else if self.repeat == Repeat::All {
            self.current = Some(0);
        } else {
            return None;
        }

        self.current
    }

    pub fn previous(&mut self) -> Option<usize> {
        let current = self.current?;

        if self.shuffle {
            if self.cursor > 0 {
                self.cursor -= 1;
            } else if self.repeat == Repeat::All && !self.order.is_empty() {
                self.cursor = self.order.len() - 1;
            }

            self.current = Some(self.order[self.cursor]);

            return self.current;
        }

        if current > 0 {
            self.current = Some(current - 1);
        } else if self.repeat == Repeat::All {
            self.current = Some(self.tracks.len() - 1);
        }

        self.current
    }

    fn rebuild_order(&mut self) {
        self.order = (0..self.tracks.len()).collect();

        if self.shuffle {
            self.shuffle_order();

            if let Some(current) = self.current
                && let Some(position) = self.order.iter().position(|&index| index == current)
            {
                self.order.rotate_left(position);
            }

            self.cursor = 0;
        } else {
            self.cursor = self.current.unwrap_or(0);
        }
    }

    /// Fresh permutation that starts with the current track.
    fn reshuffle_around(&mut self, current: usize) {
        self.order = (0..self.tracks.len()).collect();
        self.shuffle_order();

        if let Some(position) = self.order.iter().position(|&index| index == current) {
            self.order.swap(0, position);
        }
    }

    fn shuffle_order(&mut self) {
        for index in (1..self.order.len()).rev() {
            let other = (self.next_random() as usize) % (index + 1);
            self.order.swap(index, other);
        }
    }

    fn next_random(&mut self) -> u64 {
        if self.seed == 0 {
            self.seed = 0x9E37_79B9_7F4A_7C15;
        }

        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;

        self.seed
    }
}

fn seed_from_clock() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u64)
        .unwrap_or(0x5DEE_CE66_D1CE_4E5B)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn tracks(count: usize) -> Vec<PathBuf> {
        (0..count)
            .map(|index| PathBuf::from(format!("track{index}.mp3")))
            .collect()
    }

    #[test]
    fn next_moves_to_following_track() {
        let mut queue = Queue::new();
        queue.set_tracks(tracks(3), 0);

        assert_eq!(queue.next(false), Some(1));
        assert_eq!(queue.current_index(), Some(1));
    }

    #[test]
    fn next_at_end_stops_when_repeat_off() {
        let mut queue = Queue::new();
        queue.set_tracks(tracks(3), 2);

        assert_eq!(queue.next(false), None);
        assert_eq!(queue.current_index(), Some(2));
    }

    #[test]
    fn next_at_end_wraps_when_repeat_all() {
        let mut queue = Queue::new();
        queue.set_repeat(Repeat::All);
        queue.set_tracks(tracks(3), 2);

        assert_eq!(queue.next(false), Some(0));
        assert_eq!(queue.current_index(), Some(0));
    }

    #[test]
    fn auto_advance_repeats_current_with_repeat_one() {
        let mut queue = Queue::new();
        queue.set_repeat(Repeat::One);
        queue.set_tracks(tracks(3), 1);

        assert_eq!(queue.next(true), Some(1));
        assert_eq!(queue.next(false), Some(2));
    }

    #[test]
    fn previous_at_start_wraps_only_with_repeat_all() {
        let mut queue = Queue::new();
        queue.set_tracks(tracks(3), 0);

        assert_eq!(queue.previous(), Some(0));

        queue.set_repeat(Repeat::All);
        assert_eq!(queue.previous(), Some(2));
    }

    #[test]
    fn shuffle_does_not_repeat_current_first() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_tracks(tracks(5), 0);

        assert_ne!(queue.next(false), Some(0));
    }

    #[test]
    fn shuffle_covers_every_track_once() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_tracks(tracks(5), 3);

        let mut seen = HashSet::new();
        seen.insert(queue.current_index().unwrap());

        while let Some(index) = queue.next(false) {
            seen.insert(index);
        }

        assert_eq!(seen.len(), 5);
    }

    #[test]
    fn shuffle_repeat_all_replays_a_single_track() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);
        queue.set_tracks(tracks(1), 0);

        assert_eq!(queue.next(false), Some(0));
        assert_eq!(queue.next(true), Some(0));
    }

    #[test]
    fn reshuffle_does_not_repeat_the_finished_track() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);
        queue.set_tracks(tracks(2), 0);

        assert_eq!(queue.next(false), Some(1));
        assert_eq!(queue.next(false), Some(0));
    }
}
