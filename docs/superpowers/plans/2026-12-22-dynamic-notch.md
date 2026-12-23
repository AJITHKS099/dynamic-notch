# Dynamic Notch Implementation Plan

**Goal:** Stage 1 of the design. **Spec:** ../specs/2026-12-22-dynamic-notch-design.md

**Architecture:** One UI thread owns the window, input queue and renderer. Worker threads (media, audio, system, stats, weather, thumbnails) write to a shared state behind a mutex and receive commands over channels. Views are immediate mode.

## Review focus
1. No media, no battery, no Argus, no city: every tab still draws sensibly.
2. A shelf file was moved or deleted: it is dropped, not shown broken.
3. Hostile file names sent to the phone: escaped in HTML and headers.
4. Malformed clipboard bitmaps: rejected, never a crash.
5. Damaged config file: defaults load, and the bad file is kept as a backup.

## Tasks
- [x] 1. `gfx.rs`, `icons.rs`, `anim.rs`: renderer, icons, springs (tests: spring settles, overshoot bounded)
- [x] 2. `ui.rs`, `main.rs`: window, hit region, input queue, open/close, tab fades
- [x] 3. `store.rs`: config (tests: round trip, damaged file)
- [x] 4. `media.rs`, `audio.rs`: playback, volume, spectrum, microphone (tests: FFT peak, time format)
- [x] 5. `system.rs`, `stats.rs`: brightness, radios, power, calls, Argus (tests: Argus reply parsing)
- [x] 6. `clipboard.rs`, `shell.rs`: history, shelf, drag in/out, thumbnails (tests: classify, bitmap parsing)
- [x] 7. `net.rs`, `drawer.rs`: weather, phone server, web drawer (tests: routing, escaping, chat links)
- [x] 8. `views/`: all tabs and settings
- [x] 9. `snapshot.rs`: `--snapshot <dir>` renders each tab for comparison with the recording; then a live run
