# Dynamic Notch

A Dynamic Island for Windows. It is a small notch at the top centre of the screen that opens when you rest the mouse on it. Written in Rust and drawn with Direct2D, with no browser engine running in the background.

**Version 1.0.0** · 64-bit Windows 10 and 11 · one 2.2 MB setup file

![The music tab with lyrics](docs/images/music.png)

## What it does

| Tab | What is there |
|---|---|
| Music | What is playing in any app, with controls, seek bar, visualizer and synced lyrics |
| Web and stream chat | Opens a page or a chat in a small window that stays on top |
| AI agents | Claude Code and Codex sessions: which need you, which are working, which are done |
| Shelf | Park files, drag them out again, send them to a phone or receive from one by QR code |
| Clipboard | History of text, links, pictures and files, plus saved snippets |
| Widgets | Clock, to-do, weather, battery, PC stats, timer and reminders |
| Controls | Brightness, volume, Wi-Fi, Bluetooth and power mode |
| Launcher | Screenshot, snip, record and your own app buttons |
| Calls | Microphone and speaker levels, camera check, mute everywhere with Ctrl+Alt+M |

![The other tabs](docs/images/tabs.png)

The closed notch shows the time, the song or its current lyric line, an OBS recording timer, and small festive scenes chosen by the date. With a maximized or split-screen window it shrinks to a thin slit.

![The closed notch](docs/images/notch.png)

These pictures use sample content.

## Install

1. Download `Dynamic-Notch-Setup.exe` from [Releases](../../releases).
2. Run it. No administrator is needed; it installs for the current user.
3. The file is not signed, so Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**.

To update, run a newer setup file. To remove it, use Windows Settings > Apps. Add `--silent` to skip the questions.

## Good to know

- **Reminders** are typed in plain words, such as "call mum at 6 pm", "stretch in 20 min" or "stand-up every weekday at 9:30 am". They are in the Widgets tab: press the round middle button twice.
- **OBS timer:** in OBS, turn on Tools > WebSocket Server Settings > Enable WebSocket server. The port and password are read from OBS's own settings on the same PC.
- **PC stats** come from Argus while it is open, otherwise from Windows (CPU and RAM only).
- **Quit, or start with Windows:** gear icon, then scroll down.
- **Memory:** about 12 MB when closed and idle, measured on one PC. It rises while in use.

## Privacy

There is no account and no tracking. These are the only things that leave the PC:

- **Lyrics:** the title and artist of what is playing go to [lrclib.net](https://lrclib.net), including videos in a browser. Turn this off on the Music tab or in Settings.
- **Weather:** the city you type and its coordinates go to [Open-Meteo](https://open-meteo.com). Nothing is sent until you enter one.
- **Web and stream chat:** pages you open there load as in any browser.
- **Phone sharing:** stays on your own network, on a random address that works only while sharing is on. It is plain HTTP, so use it on networks you trust.

Clipboard history is kept in memory only. Entries that password managers mark as private are skipped. Settings are in `%USERPROFILE%\.dynamic-island\config.json` (the app's first name).

## Build it

You need [Rust](https://rustup.rs) (1.94 or newer) with the Visual Studio C++ build tools and the Windows SDK.

```powershell
cargo run --release     # build and start
cargo test              # tests
.\make-setup.ps1        # tests, then writes dist\Dynamic-Notch-Setup.exe
```

- **New version:** raise `version` in `Cargo.toml`, then run `make-setup.ps1`.
- **Another build folder:** set it in `.cargo/local.toml`, which git ignores.
- **Preview every tab without opening a window:** `dynamic-notch.exe --snapshot <folder>`
- **Measure smoothness:** `cargo build --profile perf` adds the frame timing in `src/perf.rs`.

### Where things are

| Path | What |
|---|---|
| `src/main.rs`, `src/app.rs` | Window, frame loop, and what ties the state to the views |
| `src/gfx.rs`, `src/ui.rs`, `src/anim.rs` | Drawing, controls and springs |
| `src/views/` | One file per tab, plus the closed notch, settings and festive scenes |
| `src/media.rs`, `audio.rs`, `lyrics.rs`, `agents.rs`, `obs.rs`, `stats.rs`, `system.rs`, `net.rs` | Where the information comes from, on background threads |
| `src/install.rs` | Install, update and remove. The setup file is this same program |
| `docs/superpowers/` | Design and plan |

## Known limits

- Not signed, and not yet tried on Windows 10 or on a second PC.
- The OBS timer was tested against a stand-in, not OBS itself.
- Night light and Focus have no public Windows interface, so those tiles open Windows Settings.

## Credits

Icons follow [Lucide](https://lucide.dev) (ISC licence). Lyrics by LRCLIB, weather by Open-Meteo.
