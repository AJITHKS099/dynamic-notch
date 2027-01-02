# Dynamic Notch

A Dynamic Island for Windows. It is a small notch at the top centre of the screen that opens when you rest the mouse on it. Written in Rust and drawn with Direct2D, with no browser engine running in the background.

**Version 1.9.0** · 64-bit Windows 10 and 11 · one 7 MB setup file

![The widgets tab, with a lake for the time of day and a plain for the weather](docs/images/hero.png)

## What it does

| Tab | What is there |
|---|---|
| Music | What is playing in any app, with controls, seek bar, visualizer and synced lyrics |
| Web | Your favourite sites, one click away in your own browser |
| AI agents | Claude Code, Codex and Antigravity tasks: which need you, which are working, which are done. The closed notch says when one finishes or needs your input |
| Shelf | Park files and whole folders by dropping them or with Browse, drag them out again, send them to a phone or receive from one by QR code, or send them to another PC on the same network |
| Microphone and camera | White when apps may use them, green while one does, red when muted or blocked |
| Clipboard | History of text, links, pictures and files, plus saved snippets |
| Widgets | Clock over a lake lit by the real sun and moon, to-do, weather, battery, PC stats, timer and reminders |
| Weather | An open plain at the city's own time of day, with animals to match: a camel looking for water from 33°, rabbits, sheep, cows, frogs in the rain, a turtle in a storm, penguins in snow, deer in fog, a fox on clear nights |
| Films | The closed notch plays a film: fifty-two of them, each a story of over two minutes in which nothing comes twice. It fills the whole notch behind the clock and the signs, or a small strip beside them; you choose. For every day there are a dragon, a night race, a spinning tire, a rocket to the moon, a steam train, basketball, a coral reef, a campfire, a heartbeat, northern lights, a black hole, jellyfish, a koi pond, clockwork, origami, a sky whale, a cat at the window, four seasons of one tree, hot-air balloons, the planets, a lighthouse, the life of a butterfly, a walk through Hokusai's prints, and a paper plane |
| Rings | Alt+Tab lifts your open windows into a ring that turns in space, and Ctrl+Alt+Tab or four fingers on the touchpad do the same with desktops. Off until you switch them on |
| Rivalries | Eight more films, two against each other: Goku vs Saitama, Sukuna vs Gojo, Naruto vs Sasuke, Luke vs Vader, Ronaldo vs Messi, Senna vs Prost, Federer vs Nadal and Ali vs Frazier. Fan-made drawings; the names belong to their owners |
| Festivals | Twenty films that come by themselves on the festivals of nearly 200 countries: Diwali, Holi, Eid, Lunar New Year, Easter, Halloween, Christmas, Hanukkah, carnival, the Day of the Dead, the water festival, Onam with its snake boats, the Vishu Kani and more. The country follows your weather city, or pick one in Settings |
| Controls | Brightness, volume, Wi-Fi and Bluetooth with a list behind each arrow to join networks and pair or connect devices, night light, Focus, mobile hotspot, black and white screen and power mode |
| Launcher | Screenshot, snip, record and your own app buttons |
| Volume and brightness | The closed notch shows the level while you change it, even from the slit. Windows' own display stays out of the way meanwhile |
| Devices | A word when headphones or a Bluetooth device connect or disconnect, with the battery level if known |
| Calls | Microphone and speaker levels, camera check, mute everywhere with Ctrl+Alt+M, and a switch that turns the camera off for every app |

![The other tabs](docs/images/tabs.png)

The closed notch shows the time, the song or its current lyric line, an OBS recording timer, and a film chosen by you or by the date. With a maximized or split-screen window it shrinks to a thin slit.

![The closed notch](docs/images/notch.png)

These pictures use sample content.

## Install

1. Download `Dynamic-Notch-Setup.exe` from [Releases](../../releases).
2. Run it. No administrator is needed; it installs for the current user.
3. The file is not signed, so Windows may show "Windows protected your PC". Choose **More info**, then **Run anyway**.

It updates itself: once a day it looks for a new version, and installs it while nobody is using the PC. Settings > Automatic updates switches that on or off, and has a button to look right away. Running a newer setup file works too. To remove it, use Windows Settings > Apps. Add `--silent` to skip the questions.

## Good to know

- **Reminders** are typed in plain words, such as "call mum at 6 pm", "stretch in 20 min" or "stand-up every weekday at 9:30 am". They are in the Widgets tab: press the round middle button twice.
- **OBS timer:** in OBS, turn on Tools > WebSocket Server Settings > Enable WebSocket server. The port and password are read from OBS's own settings on the same PC.
- **PC stats** need no other program: processor, graphics and memory use come from Windows. Temperatures show where the PC shares them. The processor's comes from the mainboard's heat sensor, so it is approximate. If the Argus task manager is installed and open, its more exact values are used.
- **Fans:** the PC stats page can switch the fan mode where the PC offers a way: Acer Predator and Nitro, ASUS, Lenovo Legion, HP Omen and Victus, or the PredatorRS service. Windows may ask for permission at each change. Only the PredatorRS way has been tried on a real PC so far. Other PCs do not show the switch. It is experimental and may not work on every laptop.
- **Drag onto a website or app:** pull a file from the shelf, or copied files and pictures from the clipboard tab, and drop them where they should go. The notch closes by itself on the way. A copied picture is written to the temporary folder as a PNG for this, and removed after an hour.
- **Browse** on the shelf opens a picker in the notch. A double click adds a file or a whole folder, a right click looks inside a folder, and single clicks choose several. The "Windows" button opens Windows' own file window instead.
- **Folders** go to another PC as they are, with everything in them; both need 1.8.1 or later. A phone gets a folder as a ZIP file, made in the temporary folder and removed later.
- **Zip:** the box button on the shelf packs everything there into one ZIP file in Downloads.
- **Over a web browser** the slit is a notch while nothing is behind it. When a tab gets there, it comes off the screen's edge and becomes a floating island, so that the tabs stay in sight. Settings can keep it an island.
- **Customize:** the settings card has a second page for how the notch looks and moves: colours, see-through, roundness, sizes, speed, how soon it opens and closes, and what the closed notch shows. The clock, battery level, camera icon, microphone icon and decoration can each be switched off. With a film on, the notch keeps its size even if nothing else is on it. "Reset the look" puts it all back.
- **Widgets:** in Customize, click a panel to hide or show it and drag it to another place. The others move up and grow to fill the gap.
- **It opens where you left it**, also after a restart. Settings can switch that off.
- **Files between PCs:** press PCs on the shelf and turn it on, on both computers. They have to be on the same Wi-Fi, router or Ethernet hub; no router or internet is needed. Click a computer to send it the files on your shelf. Whoever gets them is asked first, every time.
- **Lyrics in other languages:** Hindi, Tamil, Telugu, Bengali and other Indian songs are shown in English letters, as they sound, not translated. Malayalam stays in Malayalam. Settings can show the others in their own letters too. Lines too long for the notch slide along with the song.
- **Frame rate and moving scenes** are in Settings. Scenes stand still when Windows' animation effects are off or the battery is low, unless you choose "Always move".
- **Tabs:** in Customize, click a tab to hide or show it and drag it to another place.
- **Messages from other apps** can slide out of the closed notch, such as "Anna sent you a message on WhatsApp". The notch asks once whether you want this, and Settings can change it: chats only, only the app's name, or the full message. Click one to open its app, right-click to put it away.
- **What a yes changes in Windows:** apps can only pass messages on while Windows' notifications are on. If yours are off, the notch switches them on together with Do Not Disturb, so Windows' own banners stay away. If yours are on already, nothing in Windows changes. Switching this off in Settings, or removing the app, puts Windows back.
- **The bell** at the top right of the open notch silences messages and agent news.
- **Bluetooth battery:** when a headset, mouse or keyboard connects, the notch shows its battery level, if the device tells Windows. The Bluetooth list shows it too.
- **Quit, or start with Windows:** gear icon, then scroll down.
- **Memory:** about 15 MB when closed and idle, measured on one PC. It rises while in use.

## Privacy

There is no account and no tracking. Chat messages and the state of your coding agents are read on this PC only; they are neither kept nor sent. These are the only things that leave the PC:

- **Lyrics:** the title and artist of what is playing go to [lrclib.net](https://lrclib.net), including videos in a browser. Turn this off on the Music tab or in Settings.
- **Weather:** the city you type and its coordinates go to [Open-Meteo](https://open-meteo.com). Nothing is sent until you enter one.
- **Updates:** once a day the app asks GitHub which version is the newest. Nothing about you or your PC is in that request. A new version is downloaded from there, checked against GitHub's checksum and installed after two minutes without mouse or keyboard, never during a fullscreen app, a timer or a transfer. With "Automatic updates" off in Settings, it neither looks nor installs by itself.
- **Wi-Fi passwords:** what you type goes to Windows, which keeps it with your other networks. The app does not store it.
- **Files between PCs:** off until you turn it on. Then other computers on your network can see this PC's name. Files go straight from one to the other, unencrypted, so use it on networks you trust. Addresses from the internet are refused.
- **The look behind the slit:** over a browser, the app looks at the small strip of screen around the slit about twice a second, to see whether a tab is there. It is forgotten at once, never stored or sent.
- **Phone sharing:** stays on your own network, on a random address that works only while sharing is on. It is plain HTTP, so use it on networks you trust.

**The problem log** takes no personal information, is not sent to third-party companies, and is only used to improve the product. It is kept only if you say yes when the notch asks, the first time you open it. Until then, and after a no, nothing is written. It holds errors and where a crash happened, slow moments, which tabs and features were used, the app and Windows version, and the screen, memory and graphics chip. It never holds names, files, songs, sites, networks, places or messages: the code can only write fixed words and numbers, plus that one line about the PC. It is a plain text file in `%USERPROFILE%\.dynamic-island\log`, at most about 256 KB, and the app never sends it. To share it, use Settings > Problem log > Show the file. Switching it off deletes it.

Messages from other apps are read only if you switch that on. They are shown and then forgotten: never stored, sent or logged.

Clipboard history is kept over a restart in `%USERPROFILE%\.dynamic-island\clipboard`, encrypted for your Windows account. Settings can switch that off. Entries that password managers mark as private are skipped. Settings are in `%USERPROFILE%\.dynamic-island\config.json` (the app's first name).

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
| `src/rings` | The rings of windows and desktops, from MacDock. Its shader is compiled by the same script |
| `src/scenes` | The clock's lake and the weather scenes, as shaders. Run `tools\scenes.ps1` after changing them |
| `src/films` | The films of the closed notch. Each is one shader that works out every pixel, and a small Rust file with its story; there are no pictures or videos in it. The same script compiles and packs the shaders |
| `src/media.rs`, `audio.rs`, `lyrics.rs`, `agents.rs`, `obs.rs`, `stats.rs`, `system.rs`, `net.rs` | Where the information comes from, on background threads |
| `src/install.rs` | Install, update and remove. The setup file is this same program |
| `docs/superpowers/` | Design and plan |

## Known limits

- Not signed, and not yet tried on Windows 10 or on a second PC.
- The OBS timer was tested against a stand-in, not OBS itself.
- Turning the camera off or on needs a yes from Windows each time, since it switches the device itself. It stays off after a restart, until you turn it on again.
- Brightness goes below the screen's own minimum: keep going past the mark on the slider and the picture itself gets darker. It ends when you raise the brightness, and after a restart.
- **Settings > Dim at night** does this by itself, from sunset or at set hours. It darkens over a minute and ends in the morning. It waits while a fullscreen game or film is on, and your own changes stand until the next evening or morning.
- **Settings > Report a problem** opens a GitHub form with the app and Windows version filled in. Nothing is sent until you post it.
- Night light is the notch's own, separate from the one in Windows. Scroll over its tile to change the warmth.
- The hotspot is the one in Windows, with the name and password set there. It needs an internet connection to share.
- **Rings** are under Settings > Customize. Hold Alt and press Tab to turn the ring of windows, let go to switch, Esc to cancel. In the ring of desktops Tab, the arrows, the mouse wheel or dragging turn it; Enter, a click or 1 to 9 go there. Windows keeps these keys for itself, so while a ring is switched on the notch watches key presses to catch them; it stores nothing. In fullscreen apps and in apps that run as administrator, Windows' own Alt+Tab is used. The four-finger swipe switches Windows' own one off and puts it back when you turn it off or close the notch. If MacDock is running, it does all this instead. Only the main screen is covered.
- While Windows' Snipping Tool is open or records, the notch hides, because that tool has its buttons in the same place.
- Focus switches Windows' Do Not Disturb. With "Chats only" notifications that stays on, so that Windows does not show each message a second time; Focus then quiets the notch instead. It has no public interface, so a future Windows update could break it.
- Battery, Balanced and Performance switch the power plans in Control Panel. If a PC has no plan for one of them, a copy of Windows' own is added.
- Brightness of a separate monitor needs DDC/CI, which most have but some keep switched off in their menu.

## Credits

Icons follow [Lucide](https://lucide.dev) ([its licence](THIRD-PARTY.txt)). Lyrics by LRCLIB, weather by Open-Meteo.

## Licence

[MIT](LICENSE). You may use, change and share the code, as long as the copyright and licence text stay with it.
