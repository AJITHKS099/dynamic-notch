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
    #[serde(rename = "trackName")]
    name: Option<String>,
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

/// Words that sites for Indian songs put around the title.
fn bare(t: &str) -> String {
    const EXTRA: [&str; 22] = ["full", "video", "audio", "song", "songs", "lyrical", "lyrics", "lyric", "official", "hd", "4k", "8k", "title", "track", "teaser", "promo", "remastered", "original", "with", "best", "new", "latest"];
    let l: Vec<&str> = t.split_whitespace().collect();
    let extra = |w: &str| EXTRA.contains(&w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase().as_str());
    // Only at the ends, so that "Best Song Ever" keeps its middle; a title made of nothing else stays.
    let from = l.iter().position(|w| !extra(w)).unwrap_or(0);
    let to = l.iter().rposition(|w| !extra(w)).map_or(l.len(), |i| i + 1);
    l[from..to].join(" ").trim_matches(|c: char| ":-|~,\"".contains(c) || c.is_whitespace()).to_string()
}

/// What to look for, best guess first. An empty artist means the title alone must do.
fn guesses(s: &Song) -> Vec<(String, String)> {
    let (title, artist) = tidy(s);
    let first = |a: &str| a.split([',', '&', '|', ';', '/']).next().unwrap_or("").trim().to_string();
    let mut l = vec![(title.clone(), artist.clone()), (title, first(&artist))];
    // Video sites: "Song - Film | Singer | Composer", or "Lyrical: Song | Film".
    let head = plain_title(s.title.split(['|', '\u{ff5c}']).next().unwrap_or(""));
    let head = head.strip_prefix("Lyrical:").or(head.strip_prefix("LYRICAL:")).unwrap_or(&head).trim();
    let head = head.split_once(':').map_or(head, |(a, b)| if bare(a).is_empty() || b.trim().is_empty() { b } else { head });
    match head.split_once(" - ") {
        Some((a, b)) => l.extend([(bare(a), String::new()), (bare(b), String::new())]),
        None => l.extend([(bare(head), first(s.artist.trim_end_matches(" - Topic"))), (bare(head), String::new())]),
    }
    let mut out: Vec<(String, String)> = vec![];
    for g in l {
        if !g.0.is_empty() && !out.iter().any(|o| o.0.eq_ignore_ascii_case(&g.0) && o.1.eq_ignore_ascii_case(&g.1)) {
            out.push(g);
        }
    }
    out.truncate(4);
    out
}
/// The same title, but for case and signs?
fn same(a: &str, b: &str) -> bool {
    let k = |s: &str| plain_title(s).to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    k(a) == k(b)
}

/// Of several versions, the timed ones close in length, the closest first. A different length would drift.
fn close(all: Vec<Found>, len: f64, most: f64) -> Vec<String> {
    let off = |f: &Found| if len > 1.0 { f.duration.map_or(99.0, |d| (d - len).abs()) } else { 0.0 };
    let mut l: Vec<_> = all.into_iter().filter(|f| f.synced.as_ref().is_some_and(|s| !s.trim().is_empty()) && off(f) <= most).collect();
    l.sort_by(|a, b| off(a).total_cmp(&off(b)));
    l.into_iter().filter_map(|f| f.synced).collect()
}

/// Which version to show, in which letters. Malayalam keeps its own; other Indian languages are written in
/// English letters if `latin`, best as somebody wrote them down, else letter by letter.
fn choose(l: Vec<String>, latin: bool) -> Vec<Line> {
    use crate::latin;
    let Some(first) = l.first() else { return vec![] };
    if !l.iter().any(|t| latin::indian(t) || latin::malayalam(t)) {
        return parse(first);
    }
    if let Some(t) = l.iter().find(|t| latin::malayalam(t)) {
        return parse(t);
    }
    if !latin {
        return parse(l.iter().find(|t| latin::indian(t)).unwrap_or(first));
    }
    let plain = |t: &str| parse(t).iter().map(|l| latin::line(&l.1)).collect::<Vec<_>>().join(" ");
    let native = l.iter().find(|t| latin::indian(t)).map(|t| (t, plain(t)));
    // A version in English letters may also be a translation, which is not wanted.
    if let Some(t) = l.iter().find(|t| !latin::indian(t) && native.as_ref().is_some_and(|n| latin::alike(&n.1, &plain(t)) > 0.4)) {
        return parse(t);
    }
    native.map_or_else(|| parse(first), |n| parse(n.0).into_iter().map(|(t, s)| (t, latin::line(&s).into())).collect())
}

/// `Err` means the site could not be reached; no lyrics is an empty list.
pub fn find(s: &Song, latin: bool) -> Result<Vec<Line>, ()> {
    if s.len > 1200.0 {
        return Ok(vec![]);
    }
    for (title, artist) in guesses(s) {
        // A title alone could be anybody's, so its length has to fit well.
        let alone = artist.is_empty();
        if alone && s.len < 30.0 {
            continue;
        }
        let q = if alone { format!("track_name={}", percent(&title)) } else { format!("track_name={}&artist_name={}", percent(&title), percent(&artist)) };
        let b = download("lrclib.net", &format!("/api/search?{q}")).map_err(|_| ())?;
        let mut all: Vec<Found> = serde_json::from_slice(&b).map_err(|_| ())?;
        if alone {
            all.retain(|f| f.name.as_ref().is_some_and(|n| same(n, &title)));
        }
        let l = close(all, s.len, if alone { 2.5 } else { 6.0 });
        if !l.is_empty() {
            return Ok(choose(l, latin));
        }
    }
    Ok(vec![])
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
        let f = |d, s: &str| Found { name: None, duration: Some(d), synced: Some(s.into()) };
        assert_eq!(close(vec![f(230.0, "a"), f(203.0, "b"), f(201.0, "c"), f(200.0, " ")], 200.0, 6.0), ["c", "b"]);
        assert!(close(vec![f(230.0, "a")], 200.0, 6.0).is_empty());
        assert_eq!(close(vec![f(230.0, "a")], 0.0, 6.0), ["a"]);
    }

    #[test]
    fn video_titles_give_the_song() {
        let g = |t: &str, a: &str| guesses(&song(t, a));
        let has = |l: &[(String, String)], t: &str| l.iter().any(|x| x.0 == t);
        assert!(has(&g("Kesariya - Brahmastra | Ranbir Kapoor | Alia Bhatt", "Sony Music India"), "Kesariya"));
        assert!(has(&g("Lyrical: Tum Hi Ho | Aashiqui 2", "T-Series"), "Tum Hi Ho"));
        assert!(has(&g("Malare Full Video Song | Premam", "Anwar Rasheed Entertainments"), "Malare"));
        assert_eq!(g("Yellow", "Coldplay"), [("Yellow".to_string(), "Coldplay".to_string()), ("Yellow".into(), String::new())], "nothing asked twice");
        assert_eq!((bare("Full Video Song").as_str(), bare("Best Song Ever").as_str()), ("Full Video Song", "Ever"));
        assert!(same("Tum Hi Ho (From \"Aashiqui 2\")", "tum hi ho") && !same("Malare", "Malare Ninne"));
    }

    #[test]
    fn the_right_letters_are_shown() {
        let (hindi, by_hand) = ("[00:01]दम मारो दम\n[00:05]मिट जाए ग़म बोलो सुबह शाम", "[00:01]Dum maro dum\n[00:05]Mit jaye gham bolo subah shaam");
        let english = "[00:01]Take one more puff\n[00:05]And let the sorrow fade by morning and evening";
        let one = |l: &[&str], latin| choose(l.iter().map(|s| s.to_string()).collect(), latin).first().map(|l| l.1.to_string()).unwrap_or_default();
        assert_eq!(one(&[hindi, english, by_hand], true), "Dum maro dum", "as people write it");
        assert_eq!(one(&[english, hindi], true), "Dam maaro dam", "never a translation");
        assert_eq!(one(&[by_hand, hindi], false), "दम मारो दम");
        assert_eq!(one(&["[00:01]Malare", "[00:01]മലരേ"], true), "മലരേ", "Malayalam stays as it is");
        assert_eq!(one(&["[00:01]Yellow"], true), "Yellow");
        assert_eq!(one(&["[00:01]사랑"], true), "사랑");
    }

    #[test]
    #[ignore = "uses the network"]
    fn live_lyrics() {
        let l = find(&Song { title: "Yellow".into(), artist: "Coldplay".into(), len: 267.0 }, true).unwrap();
        assert!(l.len() > 10 && l.last().unwrap().0 < 267.0);
        assert!(find(&song("zzqx no such song 81723", "nobody 9912"), true).unwrap().is_empty());
    }

    #[test]
    #[ignore = "uses the network"]
    fn live_songs_from_india() {
        for (t, a, len) in [
            ("Dum Maro Dum", "Asha Bhosle", 156.0),
            ("Kesariya - Brahmastra | Ranbir Kapoor | Alia Bhatt | Pritam", "Sony Music India", 268.0),
            ("Malare Full Video Song | Premam", "Anwar Rasheed", 316.0),
            ("Hukum", "Anirudh Ravichander", 207.0),
            ("Illuminati", "Dabzee", 148.0),
            ("Munbe Vaa", "Shreya Ghoshal", 358.0),
        ] {
            let l = find(&Song { title: t.into(), artist: a.into(), len }, true).unwrap();
            println!("{t}: {} lines, {:?}", l.len(), l.iter().filter(|l| !l.1.is_empty()).skip(3).take(3).map(|l| &l.1).collect::<Vec<_>>());
        }
    }
}
