//! Reads tags, duration and cover from a file with lofty.

use std::path::Path;

use lofty::prelude::{Accessor, AudioFile, ItemKey, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::Tag;

use crate::library::covers::CoverStore;

#[derive(Debug, Clone)]
pub struct TagInfo {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub year: Option<u16>,
    pub duration_ms: u64,
    pub cover_kind: String,
    pub cover_ref: Option<String>,
    pub replay_gain: Option<f32>,
    pub replay_peak: Option<f32>,
}

pub fn read(path: &Path, covers: &CoverStore) -> Result<TagInfo, String> {
    let tagged = Probe::open(path)
        .map_err(|error| error.to_string())?
        .read()
        .map_err(|error| error.to_string())?;

    let duration_ms = tagged.properties().duration().as_millis() as u64;

    if duration_ms == 0 {
        return Err(String::from("no audio stream"));
    }

    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());
    let (cover_kind, cover_ref) = covers.resolve(path, tag);

    Ok(TagInfo {
        title: text(tag, |tag| tag.title()).unwrap_or_else(|| file_title(path)),
        artist: text(tag, |tag| tag.artist()).unwrap_or_default(),
        album: text(tag, |tag| tag.album()).unwrap_or_default(),
        genre: text(tag, |tag| tag.genre()).unwrap_or_default(),
        year: year(tag),
        duration_ms,
        cover_kind,
        cover_ref,
        replay_gain: replay_value(tag, ItemKey::ReplayGainTrackGain),
        replay_peak: replay_value(tag, ItemKey::ReplayGainTrackPeak),
    })
}

fn replay_value(tag: Option<&Tag>, key: ItemKey) -> Option<f32> {
    let value = tag?.get_string(key)?.trim();
    let number = value
        .split_whitespace()
        .next()
        .unwrap_or(value)
        .trim_end_matches("dB");

    number.parse().ok()
}

/// Raw lyrics text from a tag: `Lyrics` and `UnsyncLyrics` items.
pub fn lyrics(path: &Path) -> Option<(Option<String>, Option<String>)> {
    let tagged = Probe::open(path).ok()?.read().ok()?;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag())?;
    let lyrics = tag.get_string(ItemKey::Lyrics).map(str::to_owned);
    let unsync = tag.get_string(ItemKey::UnsyncLyrics).map(str::to_owned);

    (lyrics.is_some() || unsync.is_some()).then_some((lyrics, unsync))
}

fn text(
    tag: Option<&Tag>,
    accessor: impl Fn(&Tag) -> Option<std::borrow::Cow<'_, str>>,
) -> Option<String> {
    let tag = tag?;
    let value = accessor(tag)?;
    let trimmed = value.trim();

    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn year(tag: Option<&Tag>) -> Option<u16> {
    let tag = tag?;

    if let Some(date) = tag.date() {
        return Some(date.year);
    }

    tag.get_string(ItemKey::Year)
        .and_then(|year| year.trim().get(..4))
        .and_then(|year| year.parse().ok())
}

fn file_title(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("Unknown")
        .to_owned()
}
