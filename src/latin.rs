//! Writes the words of Indian songs in English letters, the way people type them: "dil", "kaadhal", "prema".
//! Sounds only, no translation. Unicode lays these scripts out alike, so one table serves them all.

#[derive(Clone, Copy, PartialEq, Debug)]
enum Script {
    Hindi,
    Bengali,
    Punjabi,
    Gujarati,
    Odia,
    Tamil,
    Telugu,
    Kannada,
}
use Script::*;

/// The script, and the letter's place in its table.
fn place(c: char) -> Option<(Script, u32)> {
    let n = c as u32;
    let s = match n {
        0x0900..=0x0963 | 0x0966..=0x097F => Hindi,
        0x0980..=0x09FF => Bengali,
        0x0A00..=0x0A7F => Punjabi,
        0x0A80..=0x0AFF => Gujarati,
        0x0B00..=0x0B7F => Odia,
        0x0B80..=0x0BFF => Tamil,
        0x0C00..=0x0C7F => Telugu,
        0x0C80..=0x0CFF => Kannada,
        _ => return None,
    };
    Some((s, n & 0x7F))
}
/// Malayalam stays in its own letters.
pub fn malayalam(s: &str) -> bool {
    s.chars().any(|c| ('\u{0D00}'..='\u{0D7F}').contains(&c))
}
/// Can this be written in English letters here?
pub fn indian(s: &str) -> bool {
    s.chars().any(|c| place(c).is_some())
}

/// One consonant, or a vowel on its own, with what is sung after it.
#[derive(Clone, Default, Debug)]
struct Sound {
    /// Place in the table; 0 for a vowel on its own.
    key: u32,
    head: &'static str,
    vowel: &'static str,
    /// The "a" every bare consonant carries.
    own: bool,
    tail: &'static str,
}

fn vowel(o: u32) -> Option<&'static str> {
    Some(match o {
        0x05 => "a",
        0x06 | 0x3E => "aa",
        0x07 | 0x3F => "i",
        0x08 | 0x40 => "ee",
        0x09 | 0x41 => "u",
        0x0A | 0x42 => "oo",
        0x0B | 0x43 => "ri",
        0x0D..=0x0F | 0x45..=0x47 => "e",
        0x10 | 0x48 => "ai",
        0x11..=0x13 | 0x49..=0x4B => "o",
        0x14 | 0x4C | 0x57 => "au",
        _ => return None,
    })
}
fn consonant(o: u32) -> Option<&'static str> {
    const ALL: [&str; 37] = [
        "k", "kh", "g", "gh", "n", "ch", "chh", "j", "jh", "n", "t", "th", "d", "dh", "n", "t", "th", "d", "dh", "n", "n", "p", "ph", "b", "bh", "m", "y", "r", "r", "l", "l", "zh", "v", "sh", "sh", "s", "h",
    ];
    match o {
        0x15..=0x39 => Some(ALL[o as usize - 0x15]),
        0x58 => Some("q"),
        0x59 => Some("kh"),
        0x5A => Some("g"),
        0x5B => Some("z"),
        0x5C => Some("d"),
        0x5D => Some("dh"),
        0x5E => Some("f"),
        0x5F => Some("y"),
        _ => None,
    }
}

fn sounds(word: &[(Script, u32)]) -> Vec<Sound> {
    let mut out: Vec<Sound> = vec![];
    for (i, &(s, o)) in word.iter().enumerate() {
        let last = out.last_mut();
        match o {
            // A dot below makes another letter of it.
            0x3C => {
                if let Some(l) = last {
                    l.head = match l.head {
                        "k" => "q",
                        "j" => "z",
                        "ph" => "f",
                        "y" if s == Bengali => "y",
                        h => h,
                    };
                }
            }
            0x4D => {
                if let Some(l) = last {
                    (l.vowel, l.own) = ("", false);
                }
            }
            0x01 | 0x02 | 0x70 if s != Tamil => {
                if let Some(l) = last {
                    let lips = word.get(i + 1).is_some_and(|n| (0x2A..=0x2E).contains(&n.1));
                    l.tail = if lips || (matches!(s, Telugu | Kannada) && i + 1 == word.len()) { "m" } else { "n" };
                }
            }
            0x03 if s != Tamil => {
                if let Some(l) = last {
                    l.tail = "h";
                }
            }
            // Punjabi writes a doubled letter as a mark before it.
            0x71 if s == Punjabi => {
                if let Some(c) = word.get(i + 1).and_then(|n| consonant(n.1)) {
                    out.push(Sound { key: word[i + 1].1, head: &c[..1], ..Default::default() });
                }
            }
            0x4E if s == Bengali => out.push(Sound { key: 0x24, head: "t", ..Default::default() }),
            _ => {
                if let Some(c) = consonant(o) {
                    out.push(Sound { key: o, head: c, vowel: if matches!(s, Bengali | Odia) { "o" } else { "a" }, own: true, tail: "" });
                } else if let Some(v) = vowel(o) {
                    match last.filter(|_| o >= 0x3E) {
                        Some(l) => (l.vowel, l.own) = (v, false),
                        None => out.push(Sound { vowel: v, ..Default::default() }),
                    }
                } else if (0x66..=0x6F).contains(&o) {
                    const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
                    out.push(Sound { head: DIGITS[o as usize - 0x66], ..Default::default() });
                }
            }
        }
    }
    out
}

/// In the north the "a" nobody sings is dropped: "kahanaa" is sung "kahnaa".
fn hush(w: &mut [Sound]) {
    let n = w.len();
    if n > 1 && w[n - 1].own && w[n - 1].tail.is_empty() {
        // After two consonants together it can still be heard, but is rarely written.
        w[n - 1].vowel = "";
    }
    for i in (1..n.saturating_sub(1)).rev() {
        let heard = |s: &Sound| !s.vowel.is_empty();
        if w[i].own && w[i].tail.is_empty() && heard(&w[i - 1]) && w[i - 1].tail.is_empty() && heard(&w[i + 1]) && w[i + 1].key != 0 {
            w[i].vowel = "";
        }
    }
}

/// Tamil writes hard and soft sounds with the same letter; its neighbours tell which is meant.
fn soften(w: &mut [Sound]) {
    let old = w.to_vec();
    for i in 0..w.len() {
        let k = old[i].key;
        let before = i.checked_sub(1).map(|j| &old[j]);
        let joined = before.filter(|b| b.key != 0 && b.vowel.is_empty());
        let double = joined.is_some_and(|b| b.key == k) || (old[i].vowel.is_empty() && old.get(i + 1).is_some_and(|n| n.key == k));
        let nasal = joined.is_some_and(|b| matches!(b.key, 0x19 | 0x1E | 0x23 | 0x28 | 0x29 | 0x2E));
        let between = before.is_some_and(|b| !b.vowel.is_empty()) && !old[i].vowel.is_empty();
        let (hard, soft, open) = match k {
            0x15 => ("k", "g", "g"),
            0x1A => (if i == 0 { "s" } else { "ch" }, "j", "s"),
            0x1F => ("t", "d", "d"),
            0x24 => ("th", "dh", "dh"),
            0x2A => ("p", "b", "b"),
            // The two r together are sung "tr", and "ndr" after n.
            0x31 if double => (if old[i].vowel.is_empty() { "t" } else { "r" }, "r", "r"),
            0x31 => ("r", "dr", "r"),
            _ => continue,
        };
        w[i].head = if double { hard } else if nasal { soft } else if between { open } else { hard };
        if double && old[i].vowel.is_empty() && matches!(k, 0x1A | 0x24) {
            w[i].head = if k == 0x24 { "t" } else { "c" };
        }
    }
}

fn write(word: &[(Script, u32)], src: &str) -> String {
    // Little words that everybody writes in one particular way.
    match src {
        "में" => return "mein".into(),
        "यह" => return "yeh".into(),
        "वह" | "वो" => return "woh".into(),
        "और" => return "aur".into(),
        _ => {}
    }
    let script = word[0].0;
    let north = matches!(script, Hindi | Punjabi | Gujarati | Bengali);
    let mut w = sounds(word);
    if north {
        hush(&mut w);
    } else if script == Tamil {
        soften(&mut w);
    }
    let parts = w.iter().filter(|s| !s.vowel.is_empty()).count();
    let mut out = String::new();
    let n = w.len();
    for (i, s) in w.iter().enumerate() {
        out += s.head;
        // Long vowels are written short at the end: "teri", "mera", "tu".
        let end = i + 1 == n && (s.key != 0 || i > 0) && (north || parts > 1) && !(s.vowel == "aa" && s.tail == "n" && parts == 1);
        out += match s.vowel {
            "aa" if end && s.tail.is_empty() => "a",
            "ee" if end => "i",
            "oo" if end && s.tail.is_empty() => "u",
            v => v,
        };
        out += s.tail;
    }
    out
}

/// The line in English letters. Anything already in them, or in a script not known here, stays as it is.
pub fn line(s: &str) -> String {
    let mut out = String::new();
    let (mut word, mut src): (Vec<(Script, u32)>, String) = Default::default();
    for c in s.chars().chain(['\0']) {
        match place(c) {
            Some(p) if word.first().is_none_or(|f| f.0 == p.0) => {
                word.push(p);
                src.push(c);
            }
            // Joiners only shape the letters.
            None if matches!(c, '\u{200C}' | '\u{200D}') => {}
            p => {
                if !word.is_empty() {
                    out += &write(&word, &src);
                    word.clear();
                    src.clear();
                }
                match p {
                    Some(p) => {
                        word.push(p);
                        src.push(c);
                    }
                    None if c == '\u{0964}' || c == '\u{0965}' || c == '\0' => {}
                    None => out.push(c),
                }
            }
        }
    }
    let out = out.trim_end();
    if !indian(s) {
        return s.into();
    }
    // Lines start with a capital, like other lyrics.
    let mut it = out.chars();
    it.next().map_or(String::new(), |f| f.to_uppercase().chain(it).collect())
}

/// How alike two texts sound, 0 to 1. Tells the same words in English letters from a translation.
pub fn alike(a: &str, b: &str) -> f32 {
    let bones = |s: &str| {
        let l: Vec<char> = s
            .to_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphabetic() && !"aeiouhy".contains(*c))
            .map(|c| match c {
                'w' => 'v',
                'q' | 'c' => 'k',
                'z' => 'j',
                'f' => 'p',
                c => c,
            })
            .take(600)
            .collect();
        let mut m = std::collections::HashMap::new();
        for p in l.windows(3) {
            *m.entry([p[0], p[1], p[2]]).or_insert(0u32) += 1;
        }
        m
    };
    let (a, b) = (bones(a), bones(b));
    let both: u32 = a.iter().map(|(k, n)| b.get(k).map_or(0, |m| *m.min(n))).sum();
    let all = a.values().sum::<u32>().min(b.values().sum());
    if all == 0 { 0.0 } else { both as f32 / all as f32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indian_words_in_english_letters() {
        for (src, want) in [
            ("दम मारो दम", "Dam maaro dam"),
            ("मिट जाए ग़म", "Mit jaae gam"),
            ("कहना", "Kahna"),
            ("सपना मेरी जान", "Sapna meri jaan"),
            ("बचपन", "Bachpan"),
            ("मोहब्बत", "Mohabbat"),
            ("तू है, मैं हूँ।", "Tu hai, main hoon"),
            ("नहीं", "Nahin"),
            ("ज़िंदगी", "Zindagi"),
            ("आ", "Aa"),
            ("காதல்", "Kaadhal"),
            ("என்ன", "Enna"),
            ("நான் நீ", "Naan nee"),
            ("வெற்றி", "Vetri"),
            ("தங்கம்", "Thangam"),
            ("కళ్ళు ప్రేమ", "Kallu prema"),
            ("ಪ್ರೀತಿ", "Preeti"),
            ("ਪਿਆਰ", "Piaar"),
            ("Hello दिल (x2)", "Hello dil (x2)"),
        ] {
            assert_eq!(line(src), want, "{src}");
        }
    }

    #[test]
    fn other_scripts_are_left_alone() {
        for s in ["മലയാളം പാട്ട്", "Żółć and yellow", "사랑", "", "دل"] {
            assert_eq!(line(s), s);
        }
        assert!(malayalam("a മ") && !malayalam("தமிழ்") && indian("தமிழ்") && !indian("മ"));
    }

    #[test]
    fn a_translation_does_not_sound_alike() {
        let ours = line("दम मारो दम मिट जाए ग़म बोलो सुबह शाम हरे कृष्णा हरे राम");
        assert!(alike(&ours, "Dum maro dum mit jaye gham bolo subah shaam hare krishna hare raam") > 0.6);
        assert!(alike(&ours, "Take another puff and let the sorrows fade away, say it morning and evening") < 0.3);
    }
}
