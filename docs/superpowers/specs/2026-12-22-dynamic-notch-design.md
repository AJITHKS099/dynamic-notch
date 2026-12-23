# Dynamic Notch for Windows: design

**Intent.** A notch at the top centre of the screen that looks and moves like the reference recording and shows real data. The recording is the primary source; the feature screenshot fills in the rest.

**Dropped by the owner:** PC Deck, notifications, FPS. **Decided by the owner:** PC stats come from Argus.

## Approaches
- **Native Rust, Direct2D + DirectComposition (chosen):** true per-pixel transparency, display-rate motion, low memory.
- Tauri: faster to style, but keeps a browser running all the time.
- egui: simple, but cannot reach this level of finish.

## Look (units are pixels of the 926 px wide recording; 1 unit = 0.62 DIP at size Medium)
- Idle 397x66, bottom radius 26. Open 750 wide, bottom radius 62. Flared top corners.
- Heights: music and chat 279, web 434, shelf 290, clipboard 365, widgets 358, controls 370, launcher 297, calls 327.
- Opens on hover in about 0.35 s on a spring with slight overshoot. Tab change: fade out 90 ms, in 160 ms, while height springs.

## Stage 1 (this build): everything in the recording
Music, web drawer, stream chat, shelf with send to phone, clipboard, widgets, quick controls, launcher, calls, settings.

## Rules
- Real data only. Anything unavailable says so or is hidden.
- Clipboard history lives in memory; only pinned snippets are saved. Entries that password managers mark private are skipped.
- The microphone is opened for its level only while the Calls tab is open.
- Weather is off until a city is entered. Only the city name and its coordinates are sent (Open-Meteo).
- The phone server runs only while the QR code is shown, on a random port and random path.
- Clearing the shelf never deletes files.
- Night light and Focus have no public Windows API: those tiles open Settings.
- Argus is read through `argus.exe --mcp`; when it is closed, CPU and RAM come from Windows.
- Settings are stored in `%USERPROFILE%\.dynamic-island\config.json`.

## Added later
AI agents tab, lyrics, reminders, OBS indicator, festive scenes, receiving files from a phone, setup file.

## Not started
Liquid glass, game strip (no FPS), bottom taskbar, desktop widgets.
