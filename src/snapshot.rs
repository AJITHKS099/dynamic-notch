//! `--snapshot <dir>`: draws every tab with sample content to BMP files, without opening a window.
//! Used to compare the look with the reference recording.

use crate::app::*;
use crate::clipboard::{add, Kind};
use crate::gfx::*;
use crate::state::*;
use crate::store::{Config, Snippet, Todo};
use crate::views::{Tab, TABS};
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::time::Instant;

fn sunset() -> Arc<Img> {
    let n = 240i32;
    let mut px = vec![];
    for y in 0..n {
        for x in 0..n {
            let t = y as f32 / n as f32;
            let mut c = if t < 0.55 { hex(0xF2603C).mix(hex(0xE8156B), t / 0.55) } else { hex(0xC0106E).mix(hex(0x2A0A4A), (t - 0.55) / 0.45) };
            if (x - 120).pow(2) + (y - 128).pow(2) < 54 * 54 && y < 128 {
                c = hex(0xFFCF62);
            }
            if y > 132 && y % 14 < 5 {
                c = c.mix(hex(0x1B0838), 0.75);
            }
            px.extend([c.2, c.1, c.0, 1.0].map(|v| (v * 255.0) as u8));
        }
    }
    Img::new(n as u32, n as u32, px)
}

fn save(p: &Path, w: u32, h: u32, px: &[u8], clear: bool) {
    let mut o = b"BM".to_vec();
    let size = px.len() as u32;
    for v in [54 + size, 0, 54, 40, w, (-(h as i32)) as u32, 1 | 32 << 16, 0, size, 0, 0, 0, 0] {
        o.extend(v.to_le_bytes());
    }
    if clear {
        o.extend(px);
        let _ = std::fs::write(p, o);
        return;
    }
    // Flatten onto a sky-like grey, as in the recording.
    for p in px.chunks_exact(4) {
        let k = 255 - p[3] as u32;
        o.extend([p[0] as u32 + 0xB4 * k / 255, p[1] as u32 + 0xAC * k / 255, p[2] as u32 + 0xA4 * k / 255, 255].map(|v| v.min(255) as u8));
    }
    let _ = std::fs::write(p, o);
}

/// Pictures of everything. Larger than life they keep their clear background, for the README.
pub fn run(dir: &Path, zoom: f32) -> windows::core::Result<()> {
    std::fs::create_dir_all(dir).ok();
    let art = sunset();
    let hub = Hub::new();
    {
        let mut s = hub.lock();
        s.media = Some(Media { title: "Neon Harbor".into(), artist: "Kavi Rao".into(), playing: true, pos: 98.0, at: Instant::now(), len: 213.0, soft: Some(art.shrink(10, 5)), accent: art.accent(), art: Some(art.clone()) });
        s.audio = Audio { volume: 0.7, has_mic: true, out_name: "Speakers".into(), mic_name: "Microphone".into(), out_level: 0.12, mic_level: 0.14, bands: [0.9, 0.7, 0.45, 0.3, 0.1], ..Default::default() };
        s.linked = vec![Linked { name: "WH-1000XM5".into(), what: crate::near::What::Audio, battery: Some(80) }, Linked { name: "Mouse".into(), what: crate::near::What::Mouse, battery: None }];
        s.sys = System { net: Some(("Home Network 5G".into(), 4)), brightness: Some(1.0), wifi: Some(true), bluetooth: Some(true), hotspot: Some(Hotspot::On(2)), battery: Some((100, true)), power: Some(2), focus: Some(false), call: None, mic: Access::Allowed, camera: Some(Access::Allowed), camera_app: None };
        s.stats = Stats { cpu: Some(14.8), cpu_temp: Some(55.0), gpu: Some(19.6), gpu_temp: None, ram: Some(63.4), argus: true, has_argus: true };
        s.weather = Some(Ok(Weather { temp: 20.0, hi: 20.0, lo: 15.0, code: 0, day: true, place: "London".into(), country: "GB".into(), offset: 0, sun: (375, 1110) }));
    }
    let (media, _a) = channel();
    let (audio, _b) = channel();
    let (sys, _c) = channel();
    let (ask, _d) = channel();
    let (bright, _g) = channel();
    let (night, _h) = channel();
    let (near, _i) = channel();
    let (thumb, _e) = channel();
    let (chore, _f) = channel();
    let (update, _j) = channel();
    let (notify, _k) = channel();
    let (fans, _m) = channel();
    let (lan, _n) = channel();
    let files: Vec<PathBuf> = ["Sunset over sea.png", "Launch teaser.mp4", "Night drive.mp3", "Invoice-October.pdf", "Brand kit.zip", "Notes.docx"].iter().map(|n| dir.join("files").join(n)).collect();
    std::fs::create_dir_all(dir.join("files")).ok();
    for f in &files {
        std::fs::write(f, "x").ok();
    }
    hub.lock().thumbs.insert(files[0].clone(), Some(art.clone()));
    {
        use crate::agents::{now_ms, Agent, Kind as Maker, Mood};
        let mk = |id: &str, kind, mood, title: &str, project: &str, icon, detail: &str, secs: u64| Agent { id: id.into(), kind, mood, title: title.into(), project: project.into(), detail: (icon, detail.into()), since: now_ms() - secs * 1000, pid: None };
        hub.lock().agents = vec![
            mk("a", Maker::Codex, Mood::Needs, "Fix tax rounding at checkout", "storefront", crate::icons::BELL, "Allow Bash?", 65),
            mk("e", Maker::Antigravity, Mood::Works, "Build a landing page", "shop", crate::icons::TERMINAL, "Running a command", 40),
            mk("b", Maker::Claude, Mood::Works, "Redesign the agents tab, and make a title long enough to run out of room", "a-project-with-quite-a-long-name", crate::icons::PENCIL, "Editing a file with a long enough name to run out of room.rs", 250),
            mk("c", Maker::Claude, Mood::Done, "Rate limits for the public API", "api", crate::icons::CHECK, "", 20),
            mk("d", Maker::Claude, Mood::Done, "Older", "api", crate::icons::CHECK, "", 9000),
        ];
    }
    let mut cfg = Config { city: "London".into(), shelf: files.clone(), log: Some(false), welcomed: true, ..Default::default() };
    cfg.todos = ["Send the invoice", "Book the dentist"].map(|t| Todo { text: t.into(), done: false }).into();
    cfg.snippets = vec![Snippet { name: "Home address".into(), text: "12 Long Street\nLeeds LS1 4AB".into() }];
    cfg.chats_asked = true;
    // Everything once more in another colour.
    if let Some(i) = std::env::var("SNAP_SURFACE").ok().and_then(|s| s.parse().ok()) {
        cfg.surface = i;
    }
    let g = Gfx::new(None, (WIN_W * zoom) as u32, (WIN_H * zoom) as u32, zoom)?;
    let mut app = App::new(g, hub.clone(), Cmds { media, audio, sys, bright, night, near, ask, thumb, chore, update, notify, fans, lan }, cfg);
    for k in [
        Kind::Image(art.clone(), Arc::new(vec![]), (240, 240)),
        Kind::Colour("#FF2D55".into(), hex(0xFF2D55)),
        Kind::Text("The build is green: 142 tests, 38 s. Ship it after lunch, and tell the team the new notes are up.".into()),
        Kind::Files(vec![files[3].clone()]),
        Kind::Files(files[..3].to_vec()),
    ] {
        add(&mut app.view.clips, k);
    }
    app.ui.now = 10.0;
    app.ui.inp.x = -999.0;
    let shot = |app: &mut App, name: &str| -> windows::core::Result<()> {
        app.settle();
        for i in 0..14 {
            app.ui.dt = 0.1;
            app.ui.g.begin(Frame::Whole)?;
            app.draw();
            if i < 13 {
                app.ui.g.end(false);
            }
        }
        let (w, h, px) = app.ui.g.end_and_read()?;
        save(&dir.join(format!("{name}.bmp")), w, h, &px, zoom > 1.0);
        // Redrawing only the moving part must give the same picture.
        if let Some(p) = app.ui.live {
            app.ui.dt = 0.0;
            app.ui.g.begin(Frame::Part(p))?;
            app.draw();
            let (_, _, again) = app.ui.g.end_and_read()?;
            let off = px.chunks(4).zip(again.chunks(4)).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 2)).count();
            println!("{name}: redrew {p:?}, {off} pixels differ");
        }
        Ok(())
    };
    // Only the question about chat messages, for a quick look.
    if std::env::var_os("SNAP_CHATS").is_some() {
        app.open = true;
        app.cfg.chats_asked = false;
        return shot(&mut app, "19-chats");
    }
    if std::env::var("SNAP_FILMS").is_ok() {
        films(&mut app, &hub, &shot)?;
        // Opening and closing while one plays, picture by picture.
        app.cfg.decor = 43;
        hub.lock().media = None;
        app.ui.g.film_ready(crate::gfx::film(crate::world::Scene::Koi).unwrap(), (290, 52), true);
        app.settle();
        for i in 0..46 {
            if i == 4 || i == 26 {
                app.set_open(i == 4);
            }
            (app.ui.dt, app.ui.now) = (1.0 / 60.0, 76.0 + i as f64 / 60.0);
            app.ui.g.begin(Frame::Whole)?;
            app.draw();
            let (w, h, px) = app.ui.g.end_and_read()?;
            save(&dir.join(format!("f-move-{i:02}.bmp")), w, h, &px, zoom > 1.0);
        }
        return Ok(());
    }
    if std::env::var_os("SNAP_NEW").is_some() {
        return newest(&mut app, &hub, &shot);
    }
    shot(&mut app, "00-idle")?;
    // Every frame of opening and closing at 165 Hz, for measuring how steady the picture is.
    #[cfg(debug_assertions)]
    if let Ok(what) = std::env::var("NOTCH_MOTION") {
        let slit = what.contains("slit");
        app.view.tab = TABS.iter().map(|t| t.0).find(|t| what.starts_with(t.name())).unwrap_or(Tab::Music);
        app.slit = slit;
        app.settle();
        let mut f = std::io::BufWriter::new(std::fs::File::create(dir.join(format!("motion-{what}.raw")))?);
        for i in 0..240 {
            if i == 5 || i == 120 {
                app.set_open(i == 5);
            }
            app.ui.dt = 1.0 / 165.0;
            app.ui.g.begin(Frame::Whole)?;
            app.draw();
            let (w, h, px) = app.ui.g.end_and_read()?;
            if i == 0 {
                println!("{w}x{h}");
            }
            use std::io::Write;
            // Green and coverage are enough.
            f.write_all(&px.chunks_exact(4).flat_map(|p| [p[1], p[3]]).collect::<Vec<_>>())?;
        }
        return Ok(());
    }
    let media = hub.lock().media.take();
    hub.lock().sys.call = None;
    hub.lock().audio.mic_muted = false;
    use Access::*;
    for (n, m, c) in [("allowed", Allowed, Allowed), ("inuse", InUse, InUse), ("blocked", Blocked, Blocked), ("camera", Allowed, InUse)] {
        hub.lock().sys.mic = m;
        hub.lock().sys.camera = Some(c);
        shot(&mut app, &format!("access-{n}"))?;
    }
    hub.lock().sys.mic = InUse;
    hub.lock().sys.call = Some(("Teams".into(), 1));
    shot(&mut app, "access-call")?;
    hub.lock().sys.call = None;
    hub.lock().sys.mic = Allowed;
    hub.lock().media = media;
    hub.lock().audio.mic_muted = false;
    app.slit = true;
    shot(&mut app, "00-slit")?;
    app.slit = false;
    app.open = true;
    for (i, (t, _)) in TABS.iter().enumerate() {
        app.view.tab = *t;
        shot(&mut app, &format!("{:02}-{t:?}", i + 1))?;
    }
    {
        use crate::near::{Found, Nearby, Radio, What};
        app.view.tab = Tab::Controls;
        let f = |name: &str, what, on, known, locked, office| Found { id: name.into(), name: name.into(), what, on, known, locked, office, battery: (on && what == What::Audio).then_some(80) };
        let nets = vec![f("Home", What::Net(3), true, true, true, false), f("Library", What::Net(2), false, true, true, false), f("Neighbours upstairs with a very long network name to cut off", What::Net(2), false, false, true, false), f("Cafe Guest", What::Net(1), false, false, false, false), f("Campus", What::Net(1), false, false, true, true), f("Far away", What::Net(0), false, false, true, false)];
        let devs = vec![f("Headphones", What::Audio, true, true, false, false), f("Mouse", What::Mouse, true, true, false, false), f("Pixel", What::Phone, false, false, false, false), f("Keyboard", What::Keyboard, false, true, false, false), f("Speaker", What::Audio, false, false, false, false)];
        app.view.near = Some(Radio::Wifi);
        hub.lock().near = Nearby { list: nets.clone(), ..Default::default() };
        app.settle();
        shot(&mut app, "near-1-wifi")?;
        hub.lock().near = Nearby { password: Some(nets[2].id.clone()), note: Some((nets[2].id.clone(), "Could not join. Check the password".into())), list: nets, ..Default::default() };
        shot(&mut app, "near-2-ask")?;
        app.ui.focus_buf = "sample-key".into();
        shot(&mut app, "near-2-password")?;
        app.ui.focus = None;
        app.view.near_ask = None;
        app.view.near = Some(Radio::Bluetooth);
        hub.lock().near = Nearby { busy: Some("Pixel".into()), pin: Some(("482913".into(), true)), list: devs, ..Default::default() };
        shot(&mut app, "near-3-pin")?;
        hub.lock().near = Nearby { looking: true, ..Default::default() };
        shot(&mut app, "near-4-looking")?;
        hub.lock().near = Nearby { blocked: true, ..Default::default() };
        shot(&mut app, "near-5-blocked")?;
        hub.lock().sys.bluetooth = Some(false);
        shot(&mut app, "near-6-off")?;
        hub.lock().sys.bluetooth = Some(true);
        app.view.near = None;
    }
    (app.view.tab, app.view.page) = (Tab::Widgets, 1);
    hub.lock().stats = Stats { cpu: Some(14.8), gpu: Some(19.6), ram: Some(63.4), ..Default::default() };
    app.settle();
    shot(&mut app, "18-stats-no-sensor")?;
    app.view.page = 0;
    app.view.tab = Tab::Music;
    app.cfg.log = None;
    app.settle();
    shot(&mut app, "17-consent")?;
    app.cfg.log = Some(true);
    app.view.settings = true;
    app.settle();
    // The first picture finds out how long the list is.
    for _ in 0..2 {
        app.ui.scroll.insert("settings", (1330.0, 1330.0));
        shot(&mut app, "17-consent-settings")?;
    }
    app.view.settings = false;
    app.settle();
    app.cfg.log = Some(false);
    app.view.tab = Tab::Widgets;
    hub.lock().sys.battery = Some((64, true));
    for (n, code) in [("clear", 0), ("partly", 2), ("cloudy", 3), ("fog", 45), ("rain", 63), ("snow", 75), ("storm", 95), ("hot", 1)] {
        for (h, m) in [("1-morning", 385), ("2-noon", 760), ("3-evening", 1100), ("4-night", 1380)] {
            if let Some(Ok(w)) = &mut hub.lock().weather {
                (w.code, w.day) = (code, m < 1110 && m > 375);
                w.temp = match n { "hot" => 41.0, "snow" => -3.0, _ => 20.0 };
            }
            app.view.pretend = Some(m);
            app.ui.now = 13.1;
            shot(&mut app, &format!("sky-{n}-{h}"))?;
        }
    }
    app.view.pretend = None;
    app.ui.now = 10.0;
    app.view.page = 1;
    shot(&mut app, "10-Stats")?;
    app.view.timer = Some((250.0, 300.0));
    shot(&mut app, "10-Timer")?;
    {
        use crate::fans::{Fans, Maker};
        for (n, maker, mode, rpm) in [("curve", Maker::Predator, Some(1), Some(4845)), ("laptop", Maker::Asus, None, None)] {
            hub.lock().fans = Some(Fans { maker, mode, rpm, busy: false, failed: None });
            shot(&mut app, &format!("10-Fans-{n}"))?;
        }
        hub.lock().fans = None;
    }
    app.view.timer = None;
    use crate::remind::{now, Reminder, Repeat};
    let mk = |t: &str, d: i64, repeat| Reminder { text: t.into(), at: now() + d, due: now() + d, repeat };
    app.view.page = 2;
    shot(&mut app, "15-No-reminders")?;
    app.cfg.reminders = vec![mk("Call mum", 3000, Repeat::Never), mk("Stand-up with a rather long name to fit", 60_000, Repeat::Weekdays), mk("Water the plants", 90_000, Repeat::Daily), mk("Bins", 400_000, Repeat::Weekly), mk("Renew passport", 4_000_000, Repeat::Never)];
    shot(&mut app, "15-Reminders")?;
    app.cfg.reminders.insert(0, mk("Take the bread out of the oven before it burns", -30, Repeat::Never));
    shot(&mut app, "15-Ringing")?;
    app.open = false;
    shot(&mut app, "00-idle-bell")?;
    hub.lock().obs.rec = crate::obs::Run::sample(725.0);
    shot(&mut app, "00-idle-rec")?;
    app.cfg.reminders.clear();
    app.slit = true;
    shot(&mut app, "00-slit-rec")?;
    app.slit = false;
    hub.lock().obs = Default::default();
    hub.lock().sys.call = None;
    let song = hub.lock().media.as_ref().map(|m| crate::lyrics::Song { title: m.title.clone(), artist: m.artist.clone(), len: m.len }).unwrap();
    app.view.asked = Some((song.title.clone(), song.artist.clone()));
    let lines = crate::lyrics::parse("[00:10]The first of the sample lines\n[01:30]City lights are humming low\n[01:36]This is the line being sung right now\n[01:45]\n[01:50]A much longer sample line that keeps going on until it has run out of the room it was given here\n[02:00]And one more to finish");
    hub.lock().lyrics = Some(crate::lyrics::Lyrics { song, lines });
    shot(&mut app, "00-idle-lyrics")?;
    app.open = true;
    app.view.tab = Tab::Music;
    shot(&mut app, "16-Lyrics")?;
    hub.lock().lyrics = None;
    app.view.tab = Tab::Shelf;
    app.view.share = crate::net::share(files.clone(), dir.join("in"), Box::new(|_| {}));
    app.view.phone = true;
    shot(&mut app, "11-Phone")?;
    app.view.share = None;
    app.view.phone = false;
    app.view.tab = Tab::Music;
    app.cfg.art_backdrop = true;
    shot(&mut app, "12-Backdrop")?;
    app.view.settings = true;
    app.cfg.art_backdrop = false;
    shot(&mut app, "13-Settings")?;
    let scroll = |app: &mut App, y: f32| app.ui.scroll.insert("settings", (y, y));
    scroll(&mut app, 1290.0);
    app.cfg.notices = crate::notify::CHATS;
    hub.lock().silent = Some(crate::notify::Why::Off);
    app.cfg.tab_order = vec!["Shelf".into(), "Music".into()];
    app.cfg.tab_hidden = vec!["Agents".into(), "Launch".into()];
    shot(&mut app, "13-Settings-tabs")?;
    scroll(&mut app, 0.0);
    hub.lock().update = crate::update::State::Ready("9.9.9".into());
    shot(&mut app, "13-Settings-update")?;
    scroll(&mut app, 99999.0);
    shot(&mut app, "13-Settings-end")?;
    hub.lock().update = Default::default();
    (app.cfg.tab_order, app.cfg.tab_hidden) = Default::default();
    app.view.settings = false;
    app.cfg.welcomed = false;
    for (i, t) in [(0, 9.0), (1, 9.9), (2, 9.0)] {
        app.view.welcome = i;
        app.ui.now = t;
        shot(&mut app, &format!("19-welcome-{}", i + 1))?;
    }
    app.ui.now = 10.0;
    app.cfg.welcomed = true;
    app.cfg.notices = 0;
    app.cfg.chats_asked = false;
    shot(&mut app, "19-chats")?;
    app.cfg.chats_asked = true;
    app.open = false;
    {
        use crate::notify::{tell, Face, Notice};
        let say = |face, title: &str, text: &str| tell(&hub, Notice { face, title: title.into(), text: text.into(), open: None, at: Instant::now() });
        for (n, slit) in [("", false), ("-slit", true)] {
            app.slit = slit;
            for (k, face, a, b) in [
                ("message", Face::App(Some(art.clone())), "Maya", "Lunch at one? The place by the station has a table for four, and Tom is coming too"),
                ("headset", Face::Device(crate::near::What::Audio, Some(80)), "Headphones", "Connected"),
                ("mouse-low", Face::Device(crate::near::What::Mouse, Some(15)), "A mouse with a very long name from a maker who likes words", "Connected"),
                ("gone", Face::Device(crate::near::What::Audio, None), "Headphones", "Disconnected"),
                ("agent-done", Face::Agent(crate::agents::Kind::Claude), "Claude has finished", "Fix tax rounding at checkout"),
                ("agent-asks", Face::Agent(crate::agents::Kind::Antigravity), "Antigravity needs your input", "Build a landing page"),
                ("chat", Face::App(None), "Maya sent you a message", "on WhatsApp"),
                ("updated", Face::Own, "Dynamic Notch is up to date", "Now version 9.9.9"),
            ] {
                say(face, a, b);
                app.end_note();
                app.settle();
                shot(&mut app, &format!("40-note-{k}{n}"))?;
            }
        }
        app.end_note();
        hub.lock().notices.clear();
        app.settle();
        for (n, slit) in [("", false), ("-slit", true)] {
            app.slit = slit;
            for (k, knob, vol, mute) in [("volume", Knob::Volume, 0.64, false), ("mute", Knob::Volume, 0.64, true), ("bright", Knob::Brightness, 0.0, false)] {
                {
                    let mut s = hub.lock();
                    (s.audio.volume, s.audio.muted, s.knob) = (vol, mute, Some(knob));
                }
                shot(&mut app, &format!("41-{k}{n}"))?;
            }
        }
        hub.lock().audio.muted = false;
        app.slit = false;
        app.end_note();
        app.settle();
    }
    app.open = true;
    app.view.settings = false;
    app.cfg.surface = 3;
    app.cfg.progress = 3;
    app.cfg.shape = 0;
    shot(&mut app, "14-Lavender-island")?;
    // Nothing available at all.
    app.cfg = Config { sites: vec![], welcomed: true, chats_asked: true, ..Default::default() };
    *hub.lock() = Shared::default();
    app.view.clips.clear();
    app.view.page = 0;
    for (i, (t, _)) in TABS.iter().enumerate() {
        app.view.tab = *t;
        shot(&mut app, &format!("{:02}-empty-{t:?}", 20 + i))?;
    }
    app.open = false;
    shot(&mut app, "30-empty-idle")
}

type Shot<'a> = &'a dyn Fn(&mut App, &str) -> windows::core::Result<()>;

/// The films, each at a few moments of its story, and one of them in other looks. Alone with SNAP_FILMS set.
fn films(app: &mut App, hub: &Arc<Hub>, shot: Shot) -> windows::core::Result<()> {
    use crate::store::Look;
    let media = hub.lock().media.take();
    let call = hub.lock().sys.call.take();
    let only = std::env::var("FILM").ok();
    for (i, s) in crate::world::SCENES.iter().enumerate() {
        let Some(f) = crate::gfx::film(*s) else { continue };
        if only.as_ref().is_some_and(|n| !n.contains(&format!("{s:?}"))) {
            continue;
        }
        app.cfg.decor = i + 2;
        app.ui.g.film_ready(f, (96, 48), false);
        for k in 0..6 {
            app.cfg.look.whole = k > 2;
            app.ui.now = (f.round * [0.18, 0.52, 0.85][k % 3]) as f64 + std::env::var("AT").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
            shot(app, &format!("f-{}-{k}", crate::views::SCENE_NAMES[i]))?;
        }
    }
    let bare = Look { clock: false, battery: false, mic: false, camera: false, ..Default::default() };
    let looks = [
        ("plain", Look::default()),
        ("tall", Look { tall: 1.3, round: 0.5, ..Default::default() }),
        ("long", Look { long: 160.0, ..Default::default() }),
        ("glass", Look { glass: 0.5, ..Default::default() }),
        ("blue", Look { depth: 0.7, hue: 0.62, ..Default::default() }),
        // The film alone; and without it the notch is only as wide as what is left.
        ("bare", bare.clone()),
        ("bare-strip", Look { whole: false, ..bare }),
    ];
    let koi = crate::gfx::film(crate::world::Scene::Koi).unwrap();
    let number = |s| crate::world::SCENES.iter().position(|o| *o == s).unwrap() + 2;
    app.cfg.decor = number(crate::world::Scene::Koi);
    for (n, l) in looks {
        app.cfg.look = l;
        for shape in [0, 1] {
            app.cfg.shape = shape;
            app.ui.g.film_ready(koi, (96, 48), false);
            shot(app, &format!("f-look-{n}-{shape}"))?;
        }
    }
    (app.cfg.look, app.cfg.shape) = (Look::default(), Config::default().shape);
    // On a white notch, and with music in front of it.
    for (n, white, song) in [("white", true, false), ("white-strip", true, false), ("music", false, true), ("off", false, false)] {
        app.cfg.look.whole = n != "white-strip";
        app.cfg.decor = if n == "off" { 0 } else { number(crate::world::Scene::Koi) };
        app.cfg.surface = if white { crate::views::WHITE } else { Config::default().surface };
        hub.lock().media = media.clone().filter(|_| song);
        app.ui.g.film_ready(koi, (96, 48), false);
        shot(app, &format!("f-look-{n}"))?;
    }
    (app.cfg.surface, app.cfg.look, hub.lock().media) = (Config::default().surface, Look::default(), None);
    // A national day, in the colours of several nations.
    app.cfg.decor = number(crate::world::Scene::Colours);
    for (n, c) in [("us", "RWB"), ("fr", "/BWR"), ("br", "GYB"), ("de", "KRY"), ("za", "RWGYK")] {
        hub.lock().fest.colours = c;
        app.ui.g.film_ready(crate::gfx::film(crate::world::Scene::Colours).unwrap(), (96, 48), false);
        app.ui.now = 32.0;
        shot(app, &format!("f-flag-{n}"))?;
    }
    hub.lock().fest.colours = "";
    app.cfg.decor = number(crate::world::Scene::Koi);
    app.ui.g.film_ready(koi, (96, 48), false);
    (app.cfg.look, app.open, app.view.settings, app.view.custom) = (Look::default(), true, true, true);
    for i in 0..8 {
        app.ui.scroll.insert("customize", (i as f32 * 430.0, i as f32 * 430.0));
        shot(app, &format!("f-customize-{i}"))?;
    }
    (app.open, app.view.settings, app.view.custom, app.cfg.decor, app.cfg.shape, app.ui.now) = (false, false, false, 0, Config::default().shape, 10.0);
    (hub.lock().media, hub.lock().sys.call) = (media, call);
    Ok(())
}

/// What can be customized, and the computers on the shelf page. Alone with SNAP_NEW set.
fn newest(app: &mut App, hub: &Arc<Hub>, shot: Shot) -> windows::core::Result<()> {
    use crate::lan::{Offer, Peer};
    use crate::net::Move;
    use crate::store::Look;
    use crate::views::board::Panel;
    let media = hub.lock().media.take();
    hub.lock().sys.call = None;
    app.ui.now = 10.0;
    app.cfg.decor = 20;
    // Closed, in other shapes.
    let looks = [
        ("tall", Look { tall: 1.3, round: 0.5, ..Default::default() }),
        ("small", Look { tall: 0.8, long: 60.0, ..Default::default() }),
        ("dates", Look { left: 1, middle: 1, right: 0, mic: false, ..Default::default() }),
        ("noclock", Look { clock: false, mic: false, camera: false, ..Default::default() }),
        ("bare", Look { clock: false, battery: false, middle: 2, mic: false, camera: false, ..Default::default() }),
        ("glass", Look { glass: 0.5, ..Default::default() }),
        ("blue", Look { depth: 0.7, hue: 0.62, ..Default::default() }),
    ];
    for (n, l) in looks {
        app.cfg.look = l;
        for shape in [0, 1] {
            app.cfg.shape = shape;
            app.slit = false;
            shot(app, &format!("n-look-{n}-{shape}"))?;
        }
        app.slit = true;
        app.cfg.look.slit = 16.0;
        shot(app, &format!("n-look-{n}-slit"))?;
        app.slit = false;
    }
    app.cfg.look = Look::default();
    app.cfg.decor = 0;
    hub.lock().media = media;
    app.open = true;
    // Widgets with some panels gone.
    app.view.tab = Tab::Widgets;
    let all = [Panel::Clock, Panel::Todo, Panel::Weather, Panel::Battery, Panel::Stats, Panel::Timer, Panel::Reminders];
    for (n, keep) in [
        ("example", &[Panel::Clock, Panel::Weather, Panel::Stats, Panel::Timer, Panel::Reminders][..]),
        ("three", &[Panel::Clock, Panel::Todo, Panel::Battery, Panel::Reminders]),
        ("two", &[Panel::Weather, Panel::Battery, Panel::Reminders]),
        ("one-big", &[Panel::Todo, Panel::Timer]),
        ("timer", &[Panel::Timer]),
        ("stats", &[Panel::Stats]),
        ("clock", &[Panel::Clock]),
        ("weather", &[Panel::Weather]),
        ("glass", &[Panel::Clock, Panel::Todo, Panel::Weather, Panel::Battery, Panel::Reminders]),
    ] {
        app.cfg.look.glass = if n == "glass" { 0.5 } else { 0.0 };
        app.cfg.panel_hidden = all.iter().filter(|p| !keep.contains(p)).map(|p| format!("{p:?}")).collect();
        for page in 0..if n == "example" { 3 } else { 1 } {
            app.view.page = page;
            shot(app, &format!("n-panels-{n}-{page}"))?;
        }
    }
    app.cfg.panel_hidden.clear();
    app.view.page = 0;
    // The colours of the look on an open page.
    app.view.tab = Tab::Music;
    app.cfg.look = Look { depth: 0.6, hue: 0.8, accent: Some(0.13), round: 0.4, ..Default::default() };
    shot(app, "n-open-colours")?;
    app.cfg.look = Look::default();
    app.view.settings = true;
    shot(app, "n-settings")?;
    app.view.custom = true;
    app.cfg.decor = 21;
    app.cfg.look = Look { depth: 0.6, accent: Some(0.3), ..Default::default() };
    for i in 0..10 {
        app.ui.scroll.insert("customize", (i as f32 * 430.0, i as f32 * 430.0));
        shot(app, &format!("n-customize-{i}"))?;
    }
    app.cfg.look = Look::default();
    app.cfg.decor = 0;
    app.view.settings = false;
    // Other computers.
    app.view.tab = Tab::Shelf;
    shot(app, "n-shelf")?;
    let it = |n: &str, dir| crate::views::browse::Item { path: format!("C:\\Pictures\\{n}").into(), name: n.into(), dir };
    let all = [("Birthday", true), ("Camera uploads", true), ("Holiday in the mountains with everyone", true), ("Screenshots", true), ("Wallpapers", true), ("beach.jpg", false), ("clip.mp4", false), ("notes.txt", false), ("song.mp3", false)];
    app.view.browse.open = true;
    app.view.browse.dir = Some("C:\\Pictures".into());
    app.view.browse.taken = vec!["C:\\Pictures\\Camera uploads".into(), "C:\\Pictures\\beach.jpg".into()];
    let many = (1..30).map(|i| format!("IMG_{i}.jpg"));
    let list: Vec<_> = all.iter().map(|(n, d)| it(n, *d)).chain(many.map(|n| it(&n, false))).collect();
    hub.lock().listing = crate::views::browse::Listing { dir: app.view.browse.dir.clone(), items: Some(Ok(Arc::new(list))) };
    shot(app, "n-browse")?;
    app.view.browse.dir = None;
    app.view.browse.taken.clear();
    hub.lock().listing = crate::views::browse::Listing { dir: None, items: Some(Ok(Arc::new(crate::views::browse::places()))) };
    shot(app, "n-browse-places")?;
    app.view.browse.open = false;
    app.view.lan = true;
    shot(app, "n-pcs-off")?;
    app.cfg.lan = true;
    hub.lock().lan.me = "DESK-PC".into();
    shot(app, "n-pcs-none")?;
    hub.lock().lan.peers = ["ANNA-LAPTOP", "DESKTOP-9K2LQ7TTX3"].iter().map(|n| Peer::new(n.to_string(), n.to_string(), ([192, 168, 0, 2], 1).into())).collect();
    shot(app, "n-pcs")?;
    hub.lock().lan.offer = Some(Offer { n: 1, from: "ANNA-LAPTOP".into(), folders: 0, names: ["Holiday pictures from the summer.zip", "a.pdf", "b.pdf", "c.pdf", "d.pdf"].map(String::from).to_vec(), size: 48_200_000 });
    shot(app, "n-pcs-offer")?;
    hub.lock().lan.offer = None;
    hub.lock().lan.with = "ANNA-LAPTOP".into();
    hub.lock().lan.moves = [("Holiday.zip", 60, None), ("a.pdf", 100, Some(true))].map(|(n, done, ok)| Move { name: n.into(), incoming: true, done, total: 100, ok }).to_vec();
    shot(app, "n-pcs-moving")
}
