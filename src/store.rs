//! Settings and saved items, kept in one JSON file in the user's profile.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Site {
    pub name: String,
    pub url: String,
}
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Snippet {
    pub name: String,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Config {
    pub shape: usize,
    pub surface: usize,
    pub progress: usize,
    pub visualizer: usize,
    /// Scene in the closed notch: 0 off, 1 by date, then a fixed one.
    pub decor: usize,
    pub size: usize,
    pub clock24: bool,
    pub art_backdrop: bool,
    pub sites: Vec<Site>,
    pub todos: Vec<Todo>,
    pub snippets: Vec<Snippet>,
    pub shelf: Vec<PathBuf>,
    pub apps: Vec<PathBuf>,
    pub city: String,
    /// Country picked for the festivals; empty follows the weather city.
    pub country: String,
    /// The weather city's country.
    pub near: String,
    pub world: usize,
    /// Keep the clipboard history over a restart.
    pub keep_clips: bool,
    pub night: bool,
    /// The whole screen in black and white.
    pub mono: bool,
    /// This app switched the camera off.
    pub camera_off: bool,
    /// How warm the night light is, 0 to 1.
    pub warmth: f32,
    /// How often moving things are redrawn: 0 with the screen, 1 the same but 60 a second on battery, 2 always 60, 3 always 30.
    pub fps: usize,
    /// Scenes move even when Windows' animations are off or the battery is low.
    pub always_move: bool,
    /// Words that follow the song: 0 off, 1 in the panel, 2 on the closed notch too.
    pub lyrics: usize,
    /// Dim the screen at night: 0 off, 1 from sunset to sunrise, then the hours in `widgets::NIGHTS`.
    pub dim_at: usize,
    /// How far, as an index into `widgets::DIMS`.
    pub dim_by: usize,
    /// May a log be kept? None until the person has answered.
    pub log: Option<bool>,
    /// May that log be sent to the developer? None until answered.
    pub send: Option<bool>,
    /// Look for a new version once a day.
    pub auto_update: bool,
    /// Messages from other apps in the notch: 0 off, 1 only which app, 2 the message too.
    pub notices: usize,
    /// The question about chat messages was answered.
    pub chats_asked: bool,
    /// What was changed in Windows for them: notifications on, Do Not Disturb on.
    pub banners: (bool, bool),
    /// Show volume and brightness in the closed notch while they change.
    pub knob_note: bool,
    /// Says when a coding agent is done or needs an answer.
    pub agent_note: bool,
    /// Nothing slides out by itself, except the volume and brightness.
    pub quiet: bool,
    /// Say so when headphones or a Bluetooth device connect or disconnect.
    pub device_note: bool,
    /// Tabs in the person's own order; any not named follow in the usual one.
    pub tab_order: Vec<String>,
    pub tab_hidden: Vec<String>,
    /// The welcome cards are done with. Settings from before they existed count as yes.
    #[serde(default = "yes")]
    pub welcomed: bool,
    pub reminders: Vec<crate::remind::Reminder>,
}

fn yes() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        let site = |n: &str, u: &str| Site { name: n.into(), url: u.into() };
        Config {
            shape: 1,
            surface: 0,
            progress: 0,
            visualizer: 0,
            decor: 1,
            size: 1,
            clock24: false,
            art_backdrop: false,
            sites: vec![site("YT Music", "https://music.youtube.com"), site("YouTube", "https://www.youtube.com"), site("Spotify", "https://open.spotify.com")],
            todos: vec![],
            snippets: vec![],
            shelf: vec![],
            apps: vec![],
            city: String::new(),
            country: String::new(),
            near: String::new(),
            world: 0,
            keep_clips: true,
            night: false,
            mono: false,
            camera_off: false,
            warmth: 0.5,
            fps: 0,
            always_move: false,
            lyrics: 2,
            dim_at: 0,
            dim_by: 1,
            log: None,
            send: None,
            auto_update: true,
            notices: 0,
            chats_asked: false,
            banners: (false, false),
            knob_note: true,
            agent_note: true,
            quiet: false,
            device_note: true,
            tab_order: vec![],
            tab_hidden: vec![],
            welcomed: false,
            reminders: vec![],
        }
    }
}

pub fn dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    // The app's first name. Kept so that nobody's settings go missing.
    home.join(".dynamic-island")
}
pub fn file() -> PathBuf {
    dir().join("config.json")
}

/// Loads settings. A file that cannot be read as settings is kept beside the new one.
pub fn load(path: &Path) -> Config {
    let Ok(s) = std::fs::read_to_string(path) else { return Config::default() };
    match serde_json::from_str(&s) {
        Ok(c) => c,
        Err(_) => {
            let _ = std::fs::copy(path, path.with_extension("broken.json"));
            Config::default()
        }
    }
}

/// Writes to a temporary file first, so a crash cannot leave half a config.
pub fn save(path: &Path, c: &Config) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(c)?)?;
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("island-test-{}-{name}", std::process::id())).join("config.json")
    }

    #[test]
    fn round_trip() {
        let p = temp("rt");
        let mut c = Config::default();
        c.todos.push(Todo { text: "Zażółć \"quotes\"".into(), done: true });
        c.shelf.push(PathBuf::from(r"C:\a b\c.png"));
        save(&p, &c).unwrap();
        save(&p, &c).unwrap();
        assert_eq!(load(&p), c);
    }

    #[test]
    fn damaged_file_gives_defaults_and_keeps_a_backup() {
        let p = temp("bad");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "{ nope").unwrap();
        assert_eq!(load(&p), Config::default());
        assert_eq!(std::fs::read_to_string(p.with_extension("broken.json")).unwrap(), "{ nope");
    }

    #[test]
    fn missing_fields_use_defaults() {
        let c: Config = serde_json::from_str(r#"{"city":"Oslo"}"#).unwrap();
        assert_eq!((c.city.as_str(), c.shape, c.sites.len()), ("Oslo", 1, 3));
        assert!(c.welcomed && !Config::default().welcomed, "only newcomers are welcomed");
        assert!(c.auto_update && c.notices == 0 && c.tab_hidden.is_empty());
    }
}
