//! Playback queue: order, repeat and shuffle. No I/O, so it is fully tested.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Repeat {
    #[default]
    Off,
    One,
    All,
}

/// One queue slot: path plus what smart shuffle needs to know about it.
#[derive(Debug, Clone, PartialEq)]
pub struct QueueTrack {
    pub path: PathBuf,
    pub weight: f64,
    pub disliked: bool,
    pub replay_gain: Option<f32>,
    pub replay_peak: Option<f32>,
    pub replay_checked: bool,
}

impl QueueTrack {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            weight: 1.0,
            disliked: false,
            replay_gain: None,
            replay_peak: None,
            replay_checked: false,
        }
    }
}

/// Playback queue with history, repeat/shuffle mode and weighting.
#[derive(Debug, Default, Clone)]
pub struct Queue {
    tracks: Vec<QueueTrack>,
    current: Option<usize>,
    shuffle: bool,
    repeat: Repeat,
    exclude_disliked: bool,
    /// Shuffle visit order; the last element is the current track.
    history: Vec<usize>,
    visited: Vec<bool>,
    seed: u64,
}

impl Queue {
    pub fn new() -> Self {
        Self {
            seed: seed_from_clock(),
            ..Self::default()
        }
    }

    pub fn set_tracks(&mut self, tracks: Vec<QueueTrack>, start: usize) {
        self.tracks = tracks;
        self.current = if self.tracks.is_empty() {
            None
        } else {
            Some(start.min(self.tracks.len() - 1))
        };
        self.history = self.current.into_iter().collect();
        self.visited = vec![false; self.tracks.len()];

        if let Some(current) = self.current {
            self.visited[current] = true;
        }
    }

    /// Adds tracks to the end and returns the first new index. An empty queue
    /// starts at that index.
    pub fn append(&mut self, tracks: Vec<QueueTrack>) -> Option<usize> {
        if tracks.is_empty() {
            return None;
        }

        let first_new = self.tracks.len();
        let was_empty = self.current.is_none();
        self.tracks.extend(tracks);
        self.visited.resize(self.tracks.len(), false);

        if was_empty {
            self.current = Some(first_new);
            self.visited[first_new] = true;
            self.history = vec![first_new];
        }

        Some(first_new)
    }

    /// Removes every slot holding this path. Returns how many slots went and
    /// whether the current slot was one of them.
    pub fn remove_path(&mut self, path: &Path) -> (usize, bool) {
        let mut removed = 0;
        let mut removed_current = false;
        let mut current = self.current;
        let mut tracks = Vec::with_capacity(self.tracks.len());

        for (index, track) in self.tracks.drain(..).enumerate() {
            if track.path == path {
                removed += 1;

                if Some(index) == current {
                    removed_current = true;
                    current = None;
                } else if let Some(value) = current
                    && index < value
                {
                    current = Some(value - 1);
                }

                continue;
            }

            tracks.push(track);
        }

        self.tracks = tracks;
        self.current = if removed_current { None } else { current };
        self.history = self.current.into_iter().collect();
        self.visited = vec![false; self.tracks.len()];

        if let Some(current) = self.current {
            self.visited[current] = true;
        }

        (removed, removed_current)
    }

    /// Selects a track by index, used when a fresh queue starts playing.
    pub fn select(&mut self, index: usize) {
        if index >= self.tracks.len() {
            return;
        }

        self.visited.resize(self.tracks.len(), false);
        self.current = Some(index);
        self.visited[index] = true;

        if self.shuffle {
            self.history.push(index);
        }
    }

    pub fn set_shuffle(&mut self, shuffle: bool) {
        self.shuffle = shuffle;
        self.history = self.current.into_iter().collect();
        self.visited = vec![false; self.tracks.len()];

        if let Some(current) = self.current {
            self.visited[current] = true;
        }
    }

    pub fn set_disliked(&mut self, path: &Path, disliked: bool) {
        if let Some(track) = self.tracks.iter_mut().find(|track| track.path == path) {
            track.disliked = disliked;
        }
    }

    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.repeat = repeat;
    }

    pub fn set_exclude_disliked(&mut self, exclude: bool) {
        self.exclude_disliked = exclude;
    }

    pub fn set_weight(&mut self, path: &Path, weight: f64) {
        if let Some(track) = self.tracks.iter_mut().find(|track| track.path == path) {
            track.weight = weight;
        }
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
        self.tracks
            .get(self.current?)
            .map(|track| track.path.as_path())
    }

    pub fn current_replay_gain(&self) -> Option<(f32, Option<f32>)> {
        let track = self.tracks.get(self.current?)?;

        track.replay_gain.map(|gain| (gain, track.replay_peak))
    }

    /// Path that still needs a background ReplayGain calculation.
    pub fn current_needs_gain(&self) -> Option<PathBuf> {
        let track = self.tracks.get(self.current?)?;

        (track.replay_gain.is_none() && !track.replay_checked).then(|| track.path.clone())
    }

    pub fn set_replay_gain(&mut self, path: &Path, gain: f32, peak: f32) {
        if let Some(track) = self.tracks.iter_mut().find(|track| track.path == path) {
            track.replay_gain = Some(gain);
            track.replay_peak = Some(peak);
            track.replay_checked = true;
        }
    }

    /// Next track without advancing the queue, for opening a crossfade target
    /// early. The real `next` repeats the same pick because it starts from the
    /// same state.
    pub fn peek_next(&mut self, auto_advance: bool) -> Option<PathBuf> {
        let mut probe = self.clone();
        probe.next(auto_advance)?;
        probe.current_path().map(Path::to_path_buf)
    }

    pub fn next(&mut self, auto_advance: bool) -> Option<usize> {
        let current = self.current?;

        if auto_advance && self.repeat == Repeat::One {
            return Some(current);
        }

        if self.shuffle {
            if self.tracks.len() == 1 {
                return (self.repeat == Repeat::All).then_some(current);
            }

            let mut candidates: Vec<usize> = (0..self.tracks.len())
                .filter(|&index| self.is_candidate(index))
                .collect();

            if candidates.len() > 2 {
                // Do not play the same track twice in a row. With only two
                // candidates this would erase weights from the draw.
                candidates.retain(|&index| index != current);
            }

            if candidates.is_empty() {
                return None;
            }

            if self.repeat != Repeat::All && candidates.iter().all(|&index| self.visited[index]) {
                return None;
            }

            if self.repeat == Repeat::All && candidates.iter().all(|&index| self.visited[index]) {
                self.visited.fill(false);
            }

            let index = self.pick_weighted(&candidates);
            self.current = Some(index);
            self.visited[index] = true;
            self.history.push(index);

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
            if self.history.len() > 1 {
                self.history.pop();
                self.current = self.history.last().copied();
            }

            return self.current;
        }

        if current > 0 {
            self.current = Some(current - 1);
        } else if self.repeat == Repeat::All {
            self.current = Some(self.tracks.len() - 1);
        }

        self.current
    }

    fn is_candidate(&self, index: usize) -> bool {
        !(self.exclude_disliked && self.tracks[index].disliked)
    }

    fn pick_weighted(&mut self, candidates: &[usize]) -> usize {
        let total: f64 = candidates
            .iter()
            .map(|&index| self.tracks[index].weight.max(0.0))
            .sum();

        if total <= 0.0 {
            return candidates[(self.next_random() as usize) % candidates.len()];
        }

        let mut point = (self.next_random() as f64 / u64::MAX as f64) * total;

        for &index in candidates {
            point -= self.tracks[index].weight.max(0.0);

            if point <= 0.0 {
                return index;
            }
        }

        *candidates.last().expect("candidates is not empty")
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

    fn tracks(count: usize) -> Vec<QueueTrack> {
        (0..count)
            .map(|index| QueueTrack::new(PathBuf::from(format!("track{index}.mp3"))))
            .collect()
    }

    #[test]
    fn append_keeps_current_and_adds_to_the_end() {
        let mut queue = Queue::new();
        queue.set_tracks(tracks(2), 0);
        queue.append(vec![QueueTrack::new(PathBuf::from("new.mp3"))]);

        assert_eq!(queue.len(), 3);
        assert_eq!(queue.current_index(), Some(0));
        assert_eq!(queue.next(false), Some(1));
        assert_eq!(queue.next(false), Some(2));
        assert_eq!(queue.current_path(), Some(Path::new("new.mp3")));
    }

    #[test]
    fn append_to_empty_queue_selects_the_first_new_track() {
        let mut queue = Queue::new();
        queue.append(tracks(2));

        assert_eq!(queue.current_index(), Some(0));
        assert_eq!(queue.current_path(), Some(Path::new("track0.mp3")));
    }

    #[test]
    fn append_after_the_queue_ended_can_start_the_new_track() {
        let mut queue = Queue::new();
        queue.set_tracks(tracks(1), 0);
        assert_eq!(queue.next(false), None);

        assert_eq!(
            queue.append(vec![QueueTrack::new(PathBuf::from("opened.mp3"))]),
            Some(1)
        );
        queue.select(1);
        assert_eq!(queue.current_path(), Some(Path::new("opened.mp3")));
    }

    #[test]
    fn peek_next_does_not_advance_the_queue() {
        let mut queue = Queue::new();
        queue.set_tracks(tracks(3), 0);

        assert_eq!(queue.peek_next(false), Some(PathBuf::from("track1.mp3")));
        assert_eq!(queue.current_index(), Some(0));
        assert_eq!(queue.next(false), Some(1));
    }

    #[test]
    fn peek_matches_the_real_pick_in_shuffle() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);
        queue.set_tracks(tracks(5), 2);

        let peeked = queue.peek_next(false).expect("shuffle picks a track");
        assert!(queue.next(false).is_some());
        assert_eq!(queue.current_path(), Some(peeked.as_path()));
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
    fn shuffle_is_not_fixed_to_list_order() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);
        queue.set_tracks(tracks(5), 0);

        let mut first_picks = HashSet::new();

        for _ in 0..100 {
            first_picks.insert(queue.next(false).unwrap());
        }

        assert!(first_picks.len() > 1);
    }

    #[test]
    fn shuffle_visits_every_track() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);
        queue.set_tracks(tracks(5), 3);

        let mut seen = HashSet::new();
        seen.insert(queue.current_index().unwrap());

        for _ in 0..100 {
            seen.insert(queue.next(false).unwrap());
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
    fn shuffle_no_repeat() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);

        let mut tracks = tracks(3);
        tracks[0].weight = 1000.0;
        queue.set_tracks(tracks, 0);

        let mut previous = queue.current_index().unwrap();

        for _ in 0..500 {
            let index = queue.next(false).expect("shuffle picks a track");
            assert_ne!(
                index, previous,
                "the track that just played must not be picked again"
            );
            previous = index;
        }
    }

    #[test]
    fn shuffle_follows_weights() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);

        let mut heavy = QueueTrack::new(PathBuf::from("heavy.mp3"));
        heavy.weight = 3.0;
        let light = QueueTrack::new(PathBuf::from("light.mp3"));
        queue.set_tracks(vec![heavy, light], 0);

        let mut heavy_picks = 0;
        let draws = 4000;

        for _ in 0..draws {
            if queue.next(false) == Some(0) {
                heavy_picks += 1;
            }
        }

        let share = heavy_picks as f64 / draws as f64;
        assert!((0.70..=0.80).contains(&share), "share was {share}");
    }

    #[test]
    fn shuffle_with_zero_weights_is_uniform() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);

        let zero: Vec<QueueTrack> = (0..5)
            .map(|index| QueueTrack {
                path: PathBuf::from(format!("track{index}.mp3")),
                weight: 0.0,
                disliked: false,
                replay_gain: None,
                replay_peak: None,
                replay_checked: false,
            })
            .collect();
        queue.set_tracks(zero, 0);

        let mut seen = HashSet::new();

        for _ in 0..200 {
            seen.insert(queue.next(false).unwrap());
        }

        assert!(seen.len() > 1);
    }

    #[test]
    fn excluded_tracks_are_never_picked() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_exclude_disliked(true);

        let mut tracks = tracks(3);
        tracks[1].disliked = true;
        tracks[2].disliked = true;
        queue.set_tracks(tracks, 0);

        for _ in 0..100 {
            assert_ne!(queue.next(false), Some(1));
            assert_ne!(queue.next(false), Some(2));
        }
    }

    #[test]
    fn all_excluded_stops_without_looping() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);
        queue.set_exclude_disliked(true);

        let mut tracks = tracks(3);
        for track in &mut tracks {
            track.disliked = true;
        }
        queue.set_tracks(tracks, 0);

        assert_eq!(queue.next(false), None);
        assert_eq!(queue.next(true), None);
    }

    #[test]
    fn removing_a_path_keeps_the_current_track() {
        let mut queue = Queue::new();
        queue.set_tracks(tracks(3), 1);

        assert_eq!(
            queue.remove_path(Path::new("track0.mp3")),
            (1, false),
            "a track before the current one only shifts the index"
        );
        assert_eq!(queue.current_path(), Some(Path::new("track1.mp3")));
        assert_eq!(queue.current_index(), Some(0));
        assert_eq!(queue.len(), 2);

        assert_eq!(
            queue.remove_path(Path::new("track1.mp3")),
            (1, true),
            "removing the current track clears playback"
        );
        assert_eq!(queue.current_path(), None);
        assert_eq!(queue.len(), 1);

        assert_eq!(queue.remove_path(Path::new("missing.mp3")), (0, false));
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn removing_a_path_drops_duplicates() {
        let mut queue = Queue::new();
        let mut tracks = tracks(2);
        tracks.push(QueueTrack::new(PathBuf::from("track0.mp3")));
        queue.set_tracks(tracks, 0);

        assert_eq!(queue.remove_path(Path::new("track0.mp3")), (2, true));
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.current_path(), None);
    }

    #[test]
    fn shuffle_stops_after_every_track_when_repeat_off() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_tracks(tracks(3), 0);

        let mut draws = 0;
        while queue.next(false).is_some() {
            draws += 1;
            assert!(draws < 1000, "shuffle never stopped");
        }

        assert!(draws >= 1);
        assert_eq!(queue.next(false), None);
    }

    #[test]
    fn dislike_update_reaches_shuffle() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);
        queue.set_exclude_disliked(true);
        queue.set_tracks(tracks(2), 0);
        queue.set_disliked(Path::new("track1.mp3"), true);

        for _ in 0..100 {
            assert_eq!(queue.next(false), Some(0));
        }
    }

    #[test]
    fn weight_update_is_used_by_next_pick() {
        let mut queue = Queue::new();
        queue.set_shuffle(true);
        queue.set_repeat(Repeat::All);

        let mut tracks = tracks(2);
        tracks[1].weight = 0.0;
        queue.set_tracks(tracks, 0);
        queue.set_weight(Path::new("track1.mp3"), 1000.0);

        let mut heavy = 0;

        for _ in 0..200 {
            if queue.next(false) == Some(1) {
                heavy += 1;
            }
        }

        assert!(heavy > 190);
    }
}
