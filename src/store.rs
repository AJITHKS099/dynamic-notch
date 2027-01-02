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

/// Where the notch was left.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct Place {
    pub tab: String,
    /// Of the widgets.
    pub page: usize,
    /// Of the clipboard: history or snippets.
    pub clips: usize,
}

/// Everything on the Customize page that is a matter of taste. The default is the notch as it comes.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Look {
    /// The notch in a colour of one's own: how strong, 0 for the surface's, and which hue.
    pub depth: f32,
    pub hue: f32,
    /// What is switched on or chosen, in a hue of one's own.
    pub accent: Option<f32>,
    /// How see-through the notch is, up to 0.6.
    pub glass: f32,
    /// Roundness of the corners, 1 as it comes.
    pub round: f32,
    /// Extra length of the closed notch, and its size.
    pub long: f32,
    pub tall: f32,
    /// Length of the slit, 1 as it comes, and its thickness.
    pub slit_long: f32,
    pub slit: f32,
    pub speed: f32,
    /// Milliseconds before it opens and closes.
    pub open_after: f32,
    pub close_after: f32,
    /// What the closed notch shows, as indexes into `idle::LEFT`, `MIDDLE` and `RIGHT`.
    pub left: usize,
    pub middle: usize,
    pub right: usize,
    /// Whether these are there at all, whatever each end is set to.
    pub clock: bool,
    pub battery: bool,
    pub mic: bool,
    pub camera: bool,
    /// The song takes the place of the clock.
    pub song: bool,
    /// The decoration fills the whole closed notch, under its words and signs, and not only a strip in its middle.
    pub whole: bool,
}
impl Default for Look {
    fn default() -> Self {
        Look { depth: 0.0, hue: 0.6, accent: None, glass: 0.0, round: 1.0, long: 0.0, tall: 1.0, slit_long: 1.0, slit: 10.0, speed: 1.0, open_after: 70.0, close_after: 200.0, left: 0, middle: 0, right: 0, clock: true, battery: true, mic: true, camera: true, song: true, whole: true }
    }
}
impl Look {
    /// Keeps a file edited by hand from making a notch that cannot be used.
    fn sane(&mut self) {
        let d = Look::default();
        let fix = |v: &mut f32, a: f32, b: f32, d: f32| *v = if v.is_finite() { v.clamp(a, b) } else { d };
        fix(&mut self.depth, 0.0, 1.0, d.depth);
        fix(&mut self.hue, 0.0, 1.0, d.hue);
        fix(&mut self.glass, 0.0, 0.6, d.glass);
        fix(&mut self.round, 0.2, 1.2, d.round);
        fix(&mut self.long, 0.0, 200.0, d.long);
        fix(&mut self.tall, 0.8, 1.3, d.tall);
        fix(&mut self.slit_long, 0.5, 2.0, d.slit_long);
        fix(&mut self.slit, 6.0, 18.0, d.slit);
        fix(&mut self.speed, 0.5, 2.0, d.speed);
        fix(&mut self.open_after, 0.0, 1000.0, d.open_after);
        fix(&mut self.close_after, 0.0, 2000.0, d.close_after);
        if let Some(a) = &mut self.accent {
            fix(a, 0.0, 1.0, d.hue);
        }
    }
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
    /// The same for the panels of the widgets tab.
    pub panel_order: Vec<String>,
    pub panel_hidden: Vec<String>,
    /// Opens where it was left, also after a restart.
    pub keep_place: bool,
    /// Alt+Tab turns a ring of windows, Ctrl+Alt+Tab one of desktops, and four fingers turn that too.
    pub ring_windows: bool,
    pub ring_desktops: bool,
    pub ring_swipes: bool,
    /// 0 slow, 1 normal, 2 fast.
    pub ring_speed: usize,
    pub place: Place,
    /// Lines too long for the notch move along with the song.
    pub slide_words: bool,
    /// Indian languages other than Malayalam in English letters.
    pub latin_words: bool,
    /// Over a browser it is a notch while nothing is behind it, and an island otherwise.
    pub yield_tabs: bool,
    pub look: Look,
    /// Other computers on this network can find this one and offer it files.
    pub lan: bool,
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
            panel_order: vec![],
            panel_hidden: vec![],
            keep_place: true,
            ring_windows: false,
            ring_desktops: false,
            ring_swipes: true,
            ring_speed: 1,
            place: Place::default(),
            slide_words: true,
            latin_words: true,
            yield_tabs: true,
            look: Look::default(),
            lan: false,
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
impl Config {
    pub fn rings(&self) -> crate::rings::Choice {
        crate::rings::Choice { windows: self.ring_windows, desktops: self.ring_desktops, swipes: self.ring_swipes, speed: self.ring_speed }
    }
}
pub fn file() -> PathBuf {
    dir().join("config.json")
}

/// Loads settings. A file that cannot be read as settings is kept beside the new one.
pub fn load(path: &Path) -> Config {
    let Ok(s) = std::fs::read_to_string(path) else { return Config::default() };
    match serde_json::from_str::<Config>(&s) {
        Ok(mut c) => {
            c.look.sane();
            c
        }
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
        c.place = Place { tab: "Widgets".into(), page: 1, clips: 1 };
        c.look = Look { hue: 0.25, accent: Some(0.5), tall: 1.2, left: 2, song: false, ..Default::default() };
        c.panel_hidden.push("Battery".into());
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
        assert!(!c.lan && c.keep_place && c.yield_tabs && c.look == Look::default());
        let mut c: Config = serde_json::from_str(r#"{"look":{"slit":900,"tall":-3,"glass":1}}"#).unwrap();
        c.look.sane();
        assert_eq!((c.look.slit, c.look.tall, c.look.glass, c.look.speed), (18.0, 0.8, 0.6, 1.0));
    }
}
