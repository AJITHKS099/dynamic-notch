//! Words that follow the song, from lrclib.net. Only the current song's are kept.

use crate::net::{download, percent};
use serde::Deserialize;

#[derive(Clone, PartialEq, Debug)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub len: f64,
}
/// Seconds into the song, and the words sung from then on. Empty for a pause.
pub type Line = (f32, Box<str>);

pub struct Lyrics {
    pub song: Song,
    pub lines: Vec<Line>,
}
impl Lyrics {
    /// The line being sung, if the first one has begun.
    pub fn at(&self, secs: f32) -> Option<usize> {
        self.lines.partition_point(|l| l.0 <= secs).checked_sub(1)
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Found {
    duration: Option<f64>,
    #[serde(rename = "syncedLyrics")]
    synced: Option<String>,
}

/// Players add notes that no lyrics site knows: "(Official Video)", "- 2011 Remaster", "feat. X".
fn plain_title(t: &str) -> String {
    const NOISE: [&str; 14] = ["official", "video", "audio", "lyric", "remaster", "feat", "ft.", "with ", "visuali", "explicit", "hd", "4k", "version", "from \""];
    let noisy = |s: &str| {
        let s = s.to_lowercase();
        NOISE.iter().any(|n| s.contains(n))
    };
    let mut out = String::new();
    let mut rest = t;
    while let Some(i) = rest.find(['(', '[']) {
        let Some(n) = rest[i..].find([')', ']']) else { break };
        out += &rest[..i];
        if !noisy(&rest[i..i + n]) {
            out += &rest[i..=i + n];
        }
        rest = &rest[i + n + 1..];
    }
    out += rest;
    if let Some((a, b)) = out.split_once(" - ") {
        if noisy(b) {
            out = a.to_string();
        }
    }
    if let Some(i) = out.to_lowercase().find(" feat. ").filter(|i| out.is_char_boundary(*i)) {
        out.truncate(i);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The song as a lyrics site would list it. Video sites put "Artist - Title" in the title.
fn tidy(s: &Song) -> (String, String) {
    let artist = s.artist.trim_end_matches(" - Topic").trim_end_matches("VEVO").trim();
    let title = plain_title(&s.title);
    match title.split_once(" - ") {
        Some((a, b)) if !a.trim().is_empty() && !b.trim().is_empty() => (b.trim().into(), a.trim().into()),
        _ => (title, artist.into()),
    }
}

pub fn parse(lrc: &str) -> Vec<Line> {
    let mut out: Vec<Line> = vec![];
    let mut shift = 0.0;
    for l in lrc.lines() {
        let (mut rest, mut times) = (l.trim(), vec![]);
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            let Some((a, b)) = tag.split_once(':') else { break };
            if let (Ok(m), Ok(s)) = (a.trim().parse::<u32>(), b.trim().parse::<f32>()) {
                times.push(m as f32 * 60.0 + s);
            } else if a.trim() == "offset" {
                shift = b.trim().parse::<f32>().unwrap_or(0.0) / 1000.0;
            }
            rest = after.trim_start();
        }
        out.extend(times.into_iter().map(|t| (t, rest.into())));
    }
    for l in &mut out {
        l.0 = (l.0 - shift).max(0.0);
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.shrink_to_fit();
    out
}

/// Of several versions, the timed one closest in length. A different length would drift.
fn best(all: Vec<Found>, len: f64) -> Option<String> {
    let off = |f: &Found| if len > 1.0 { f.duration.map_or(99.0, |d| (d - len).abs()) } else { 0.0 };
    all.into_iter().filter(|f| f.synced.as_ref().is_some_and(|s| !s.trim().is_empty()) && off(f) <= 6.0).min_by(|a, b| off(a).total_cmp(&off(b)))?.synced
}

/// `Err` means the site could not be reached; no lyrics is an empty list.
pub fn find(s: &Song) -> Result<Vec<Line>, ()> {
    let (title, artist) = tidy(s);
    if title.is_empty() || artist.is_empty() || s.len > 1200.0 {
        return Ok(vec![]);
    }
    let q = format!("track_name={}&artist_name={}", percent(&title), percent(&artist));
    let b = download("lrclib.net", &format!("/api/search?{q}")).map_err(|_| ())?;
    let all: Vec<Found> = serde_json::from_slice(&b).map_err(|_| ())?;
    Ok(best(all, s.len).map(|t| parse(&t)).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn song(t: &str, a: &str) -> Song {
        Song { title: t.into(), artist: a.into(), len: 200.0 }
    }

    #[test]
    fn titles_are_tidied() {
        for (t, a, want) in [
            ("Yellow", "Coldplay", ("Yellow", "Coldplay")),
            ("Coldplay - Yellow (Official Video)", "Coldplay", ("Yellow", "Coldplay")),
            ("Heroes - 2017 Remaster", "David Bowie", ("Heroes", "David Bowie")),
            ("Stay (feat. Someone) [HD]", "ABCVEVO", ("Stay", "ABC")),
            ("(I Can't Get No) Satisfaction", "The Rolling Stones - Topic", ("(I Can't Get No) Satisfaction", "The Rolling Stones")),
            ("Żółć (", "X", ("Żółć (", "X")),
        ] {
            let (x, y) = tidy(&song(t, a));
            assert_eq!((x.as_str(), y.as_str()), want, "{t}");
        }
    }

    #[test]
    fn lrc_is_parsed_in_order() {
        let l = parse("[ar:Someone]\n[offset:+500]\n[00:10.50]Second\n[00:01.00][01:02.5]Twice\n[00:20.00]\nno time\n[broken");
        let l: Vec<_> = l.iter().map(|(t, s)| (*t, &**s)).collect();
        assert_eq!(l, [(0.5, "Twice"), (10.0, "Second"), (19.5, ""), (62.0, "Twice")]);
        assert!(parse("").is_empty());
    }

    #[test]
    fn current_line() {
        let l = Lyrics { song: song("a", "b"), lines: parse("[00:05]A\n[00:09]B") };
        assert_eq!([0.0, 5.0, 8.9, 9.0, 99.0].map(|t| l.at(t)), [None, Some(0), Some(0), Some(1), Some(1)]);
    }

    #[test]
    fn the_version_of_the_right_length_wins() {
        let f = |d, s: &str| Found { duration: Some(d), synced: Some(s.into()) };
        assert_eq!(best(vec![f(230.0, "a"), f(203.0, "b"), f(201.0, "c"), f(200.0, " ")], 200.0).as_deref(), Some("c"));
        assert_eq!(best(vec![f(230.0, "a")], 200.0), None);
        assert_eq!(best(vec![f(230.0, "a")], 0.0).as_deref(), Some("a"));
    }

    #[test]
    #[ignore = "uses the network"]
    fn live_lyrics() {
        let l = find(&Song { title: "Yellow".into(), artist: "Coldplay".into(), len: 267.0 }).unwrap();
        assert!(l.len() > 10 && l.last().unwrap().0 < 267.0);
        assert!(find(&song("zzqx no such song 81723", "nobody 9912")).unwrap().is_empty());
    }
}
