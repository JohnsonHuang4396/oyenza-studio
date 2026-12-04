<p align="center"><img src="docs/brand/oyen-poni-logo.svg" width="96" alt="Oyenza Studio logo: an orange tile with the black island at the top playing music, and a white Oyen below"></p>

<h1 align="center">Oyenza Studio</h1>

<h3 align="center">A local-first living notch for macOS</h3>

<p align="center">Like the Dynamic Island on a phone, for your Mac. A small island wraps your MacBook's notch or hangs from the top of your screen, shows what's playing, counting down, and arriving, and opens into quick pages when you point at it — completely free, local-first, with no accounts and no paid tiers.</p>

<p align="center">
  <a href="#features">Features</a>
  &nbsp;·&nbsp;
  <a href="#build-and-install">Build &amp; Install</a>
  &nbsp;·&nbsp;
  <a href="#faq">FAQ</a>
  &nbsp;·&nbsp;
  <a href="#guides">Guides</a>
  &nbsp;·&nbsp;
  <a href="PRIVACY.md">Privacy</a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-555555" height="20" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/platform-macOS_14%2B-333333?logo=apple&logoColor=white" height="20" alt="macOS 14 or later">
  <img src="https://img.shields.io/badge/built_with-Rust-555555?logo=rust" height="20" alt="Built with Rust">
</p>

<p align="center"><img src="docs/brand/readme/mac.webp" width="880" alt="On a MacBook: music playing and a focus timer either side of the notch, and the Music page opening below it"></p>

<p align="center"><sub>Personal local-first macOS fork &nbsp;·&nbsp; macOS 14 or later (Apple silicon &amp; Intel) &nbsp;·&nbsp; No account &nbsp;·&nbsp; No paid tiers &nbsp;·&nbsp; No auto-update checks</sub></p>

## Features

### Built for the Mac notch

On a MacBook with a camera notch, the island lives around it: album art on the left, the equalizer or focus timer on the right, opening downward when you point at it. On a Mac without a notch or on an external display, it hangs cleanly from the top edge of the screen.

### Music, word by word

Controls for whatever is playing: Apple Music, Spotify, YouTube in your browser, or any player in macOS Now Playing. Lyrics scroll in time with the song, and Korean, Japanese, and Chinese lines get pronunciation readings underneath. The current lyric line also appears on the closed island in every theme, with its Latin reading underneath, so you can sing along without opening it. Drag the progress bar to jump anywhere in a song.

<p align="center"><img src="docs/brand/readme/music.webp" width="880" alt="The open island on the Music page: the song, its controls and a Korean lyric line with its reading underneath"></p>

Lyrics come free from [LRCLIB](https://lrclib.net), or from Apple Music itself with [your Apple Music token](#apple-music-lyrics).

### What's happening, at a glance

While it rests, the island is a small pill that shows what's going on, then stays out of the way: album art, the line being sung and an equalizer while music plays, your focus timer, volume and charging pop-ups, Bluetooth headphone connections, desktop notifications, and the countdown to the next prayer.

### From your phone to your Mac, no app needed

Open the **Shelf**, scan the QR code with your phone's camera, pick photos or files, and tap **Send**. The island asks first, then accepted files land on the Shelf and in `~/Downloads/Oyenza Studio/`. **Phone drop** works with iPhones and Android phones over your local Wi-Fi, and **Paired drop** lets a paired phone send from any network over an encrypted WebRTC link without requiring any account.

<p align="center"><img src="docs/brand/readme/phone.webp" width="880" alt="The Shelf with three files, and a request from an iPhone to send three more, with Decline and Accept"></p>

[How Phone drop works](#phone-drop) &nbsp;·&nbsp; [Paired drop: send from any network](#paired-drop-send-from-any-network)

### Your Mac on one page

CPU, GPU, memory, drives, network, and battery (or whole-Mac power draw on Apple silicon desktops): rings and gauges, per-core load, a minute of rolling history, and top processes. Read straight from macOS system counters with no drivers and no data leaving your Mac. **System** is a free built-in [add-on](#add-ons): its tab appears once you switch it on, and until then nothing polls system counters.

<p align="center"><img src="docs/brand/readme/system.webp" width="880" alt="The System page: CPU temperature, load and clock rings, usage history, each core's load and the top processes"></p>

### Everyday pages, one hover away

- **Today** shows the current date, a five-week local calendar grid, and local system status tiles — completely offline, with no cloud sync or account required.
- **Focus** is a timer for timed work and break sessions that keeps counting in the resting island.
- **Tasks** is a lightweight personal checklist stored locally on your Mac.
- **Shelf** keeps files and snippets you drag onto the island or receive from your phone.
- **Notifications** surfaces recent desktop alerts and reminders right on the island.

Scroll over the top of the island to switch pages, or hide tabs you don't use under **Tabs** in **Settings**.

<p align="center"><img src="docs/brand/readme/pages.webp" width="880" alt="Four open pages, in the order of the tabs: Today, the Shelf, Tasks and the Focus timer"></p>

### Five themes: Classic, Oyen, Glass, Pill, and Diorama

The island is black by default (**Classic**). **Oyen** brings warm cream, orange accents, and Oyen the cat (who peeks over the edge, follows your pointer, and sleeps from midnight to five; around a MacBook notch, it stays black like the notch with cream type and orange accents). **Glass** uses macOS's own native Liquid Glass (macOS 26) or dark blur (macOS 14–15). **Pill** floats just below the top edge as a capsule and rounded card. **Diorama** turns the resting pill into a pixel-art scene — a house, a tree, a cat, and a sky that follows your clock from dawn to night, with a draggable glass ball that scrubs between day and night.

<p align="center"><img src="docs/brand/readme/themes.webp" width="880" alt="The Music page in Classic, Oyen, Glass, Pill, and Diorama themes"></p>

[The Oyen theme](#the-oyen-theme) &nbsp;·&nbsp; [The Glass theme](#the-glass-theme) &nbsp;·&nbsp; [The Pill theme](#the-pill-theme) &nbsp;·&nbsp; [The Diorama theme](#the-diorama-theme)

### Prayer times for your city

Today's times for your kab/kota as Kemenag RI or Muhammadiyah (KHGT) publishes them, or for 33,000 cities worldwide, with a live countdown in the ten minutes before each prayer, the adzan, and the qibla. It's a free 959 KB add-on downloaded only when you switch it on.

<p align="center"><img src="docs/brand/readme/prayer.webp" width="880" alt="Eight minutes to Ashar on the resting island, and the Prayer tab with today's times for Kota Jakarta"></p>

[All 7 free Add-ons](#add-ons)

## Light by design

<table>
<tr>
<td align="center" width="33%"><h3>Rust</h3>native AppKit &amp; Core Graphics, no web view</td>
<td align="center" width="33%"><h3>Local-first</h3>tasks, Shelf, Focus &amp; Caffeine stay on your Mac</td>
<td align="center" width="33%"><h3>0</h3>accounts, paid tiers, ads, or analytics</td>
</tr>
</table>

Features you don't use stay dormant: add-ons download or activate only when you switch them on, and System history rests automatically when your Mac is locked or asleep.

## Your data stays on your Mac

- **No account, no tracking, no auto-update checks.** Settings, Tasks, Shelf, Focus history, and Caffeine logs live in `~/Library/Application Support/Poni/`. There are no ads, no analytics, and no background update checks.
- **Your files stay yours.** Phone drop asks before accepting anything and stays on your local Wi-Fi. Paired drop encrypts files end-to-end with WebRTC keys generated on the two devices, and the signaling server never sees your files or secrets.
- **Optional free network features only.** LRCLIB lyrics lookups run only while synced lyrics are enabled; Apple Music lyrics, Paired drop, Prayer times city lookups, Stocks (`oyenza.trade`), and downloadable Add-ons connect only after you turn them on. [PRIVACY.md](PRIVACY.md) lists every request.

## Build and Install

<img src="docs/brand/art/oyen-poni-peek.webp" width="260" align="right" alt="Oyen peeking over the island while it plays music">

Requires **macOS 14 or later** (Apple silicon or Intel) and Rust stable.

### Build from source

```bash
cargo test
cargo build -p poni --release          # target/release/poni
```

To package a macOS `.app` bundle and `.dmg` installer locally:

```bash
tools/make_mac_app.sh
```

To render every island state as screenshots with a simulated MacBook notch:

```bash
target/release/poni --render shots --notch
```

Your data lives in `~/Library/Application Support/Poni/`, caches in `~/Library/Caches/Poni/`, and logs in `~/Library/Logs/Poni/`.

## FAQ

<details>
<summary><b>Is it free?</b></summary>
<br>

Yes. This fork is completely free and open source under the [MIT license](LICENSE), with no paid tiers and no cloud account required.

</details>

<details>
<summary><b>Will it slow my Mac down?</b></summary>
<br>

It's built not to. It's native Rust with AppKit, Core Graphics, and Core Text — no web view, no Electron runtime, and unused add-ons stay completely off.

</details>

<details>
<summary><b>Can it hide during full-screen apps and videos?</b></summary>
<br>

Yes. In the menu bar under Oyen's mark (or in **Settings**), pick **In full-screen apps › Hide** to keep the island off full-screen Spaces until you leave them, or **Stay on top** to keep it visible.

</details>

<details>
<summary><b>Does it cover my browser tabs?</b></summary>
<br>

On a MacBook with a camera notch, Classic, Oyen, and Glass live in the menu bar around the camera, above your browser tabs. On a Mac without a notch or on an external display (and in Pill and Diorama), you can press the closed island and drag it left or right along the top edge. To reset its position, choose **Move island to the centre** from the menu bar or right-click menu. You can also choose **Idle look › Hidden until hover** to keep the top edge clear until you point at it.

</details>

<details>
<summary><b>Where are my files and settings?</b></summary>
<br>

Settings and data live in `~/Library/Application Support/Poni/`, caches and downloaded add-on files in `~/Library/Caches/Poni/`, and logs in `~/Library/Logs/Poni/`. Removing the app keeps your data until you delete those folders.

</details>

## Guides

### Settings and options

Click the gear icon at the top right of the open island for quick **Settings** (theme, idle look, core switches, and **Advanced settings**), or click Oyen's mark in the macOS menu bar for **Advanced settings…** (`⌘,`) and quick toggles:

- **Theme**: Classic, Oyen, Glass, Pill, or Diorama
- **Idle look**: clock, eyes (Oyen in his theme), minimal, hidden until hover, or status bar (in Pill)
- **Music & lyrics**: synced lyrics, pronunciation readings under Japanese/Korean/Chinese lines, and Apple Music token
- **In full-screen apps**: hide or stay on top
- **Tabs & Add-ons**: toggle core tabs and any of the 7 free add-ons
- **Start at login**, sounds, 24-hour clock, and **About Oyenza Studio**

### The Oyen theme

Switch to **Theme › Oyen** for warm cream surfaces, dark brown text, Oyen's orange controls, the Outfit typeface, and Oyen peeking over the island (sleeping from midnight to five). Around a MacBook's notch, the theme stays black like the notch itself with cream text, orange accents, and Oyen's face.

![Classic and the Oyen theme side by side: resting, with the clock, and playing music](docs/screenshots/oyen-theme.png)

### The Glass theme

On macOS, **Glass** uses macOS's native glass material — Liquid Glass on macOS 26 and a dark blur on macOS 14 and 15 — with a black strip where it meets the camera notch. macOS renders the material natively without capturing your screen. If Glass looks flat, turn off **Reduce transparency** in System Settings › Accessibility › Display.

### The Pill theme

**Pill** floats as a black capsule at rest and a rounded card when open. On a MacBook with a notch, it docks into the notch at rest and floats just below the notch when music plays, a timer runs, or the card opens. On displays without a notch, it floats just below the top edge.

### The Diorama theme

**Diorama** turns the resting pill into a pixel-art landscape — a house, a tree, a cat, and a sky that follows your clock (or your chosen city's sunrise and sunset when **Prayer times** is enabled). Press and slide the glass ball across the pill to scrub between day and night; the entire island's frame switches between cream by day and indigo at night.

### Apple Music lyrics

Lyrics come from LRCLIB by default. With an Apple Music subscription, Oyenza Studio can fetch Apple Music's synced lyrics instead, with LRCLIB as fallback:

1. Open [music.apple.com](https://music.apple.com) in your browser and sign in.
2. Open Developer Tools → **Storage / Application** → **Cookies** → `https://music.apple.com`, and copy the value of `media-user-token`.
3. From the menu bar or right-click menu, choose **Apple Music lyrics › Use token from clipboard**.

Oyenza Studio verifies the token with Apple, stores it in `~/Library/Application Support/Poni/` readable only by your macOS user account, and clears it from the clipboard. Choose **Remove token** in the same menu to turn it off.

### Phone drop

Send photos and files from your phone to the Shelf, or save Shelf files to your phone, over your local Wi-Fi with nothing installed on the phone:

1. Open the **Shelf** and click **Phone** (or **Phone drop** on an empty shelf) to show a QR code.
2. Scan it with your phone's camera to open the local page served by your Mac.
3. Pick photos or files and tap **Send**. Click **Accept** or **Decline** on the island. Accepted files are saved to `~/Downloads/Oyenza Studio/` and added to the Shelf.
4. Tap **Save** next to any file listed on the page to download it to your phone.

| | |
|---|---|
| ![Phone drop open: the QR code waits for a phone](docs/screenshots/page-shelf-phone.png) | ![An iPhone asks to send three files](docs/screenshots/page-shelf-phone-ask.png) |

Each session uses a fresh secret link carried only by the QR code and expires when you click **Done** or after 10 minutes of inactivity. Everything stays on your local Wi-Fi.

#### Paired drop: send from any network

Pair a phone once to send files from any Wi-Fi network or mobile data without an account:

1. In the Phone panel, click **Pair a phone** and scan the QR code.
2. Add the page to your phone's Home Screen (iOS) or install it as a web app (Android).
3. Send files directly to your Mac's Shelf over an end-to-end encrypted WebRTC link.

| | |
|---|---|
| ![A pairing code under the shelf](docs/screenshots/page-shelf-pairing.png) | ![The paired phones, each with Remove](docs/screenshots/page-shelf-paired-phones.png) |

![The phone page: paired, your computers, sending, and on the Shelf](docs/screenshots/paired-phone-page.webp)

The phone and Mac discover each other through a lightweight signaling server (`drop.oyenza.com`, source in [`server/`](server)); files transfer encrypted over WebRTC, or via a blind Cloudflare relay when both networks block direct connections. The server never sees a file, file name, or pairing secret. See [docs/paired-drop.md](docs/paired-drop.md).

### Add-ons

The **+** tab lists 7 optional, free **Add-ons** that stay off until you switch them on. Downloadable add-ons fetch their data files from GitHub releases (verified against built-in size and SHA-256 checksums) and delete them when switched off:

1. **Prayer times** (959 KB downloadable) — Today's prayer schedule for Indonesia's 517 Kemenag kab/kota (Kemenag or Muhammadiyah/KHGT) or 33,000 cities worldwide via [Adhan](https://github.com/batoulapps/adhan-js), with live countdown, adzan, qibla, and Hijri date. Uses macOS Location Services or manual city search (`studio.oyenza.com/places/` for cities outside Indonesia). Details in [addons/sholat](addons/sholat/README.md).
2. **Japanese readings** (3.8 MB downloadable) — Adds romaji readings under kanji in Japanese lyrics on the **Music** page using a downloadable `mecab-ipadic` dictionary. Details in [addons/ja](addons/ja/README.md).
3. **Script reader** (built-in) — A scrolling teleprompter overlay right under your webcam. Paste text or drop a `.txt`/`.md` file, read at 60–300 WPM, and control playback with `Space` and arrow keys.
4. **System** (built-in) — Live CPU, GPU, memory, disk, network, battery, and Apple silicon desktop power metrics, plus top processes and a minute of rolling history.
5. **Stocks** (built-in) — Tracks the IHSG and up to 10 IDX stocks with 1D/1M/6M/1Y charts and public prices from [oyenza.trade](https://oyenza.trade) (10-minute delayed, no account required, queried only while the tab is open).
6. **Caffeine** (built-in) — Logs daily caffeine intake (espresso shots, cups, or custom drinks), plots remaining caffeine hour by hour, and calculates your **Last call** before bedtime. Completely local; see [docs/caffeine.md](docs/caffeine.md).
7. **Screen recorder** (built-in) — Captures macOS screen recordings directly from the island with live recording indicator, pause, and stop controls.

## Workspace Architecture

Oyenza Studio is a Cargo workspace targeting macOS:

| Crate / Dir | What |
|---|---|
| `crates/poni-core` | Pure Rust core logic (springs, lyrics parsing, Focus timer, Tasks, Settings, Phone drop local HTTP server, Paired drop signaling & WebRTC). Unit-tested without UI. |
| `crates/studio-diorama` | Pure Rust zero-dependency pixel-art renderer for the Diorama theme. |
| `crates/poni` | Native macOS application built with AppKit, Core Graphics, and Core Text via [objc2](https://github.com/madsmtm/objc2). |
| `server` | Lightweight zero-dependency Node signaling server and phone web page for Paired drop (`drop.oyenza.com`). |

See [ARCHITECTURE.md](ARCHITECTURE.md) for threads, rendering, page/service contracts, and data files, and [docs/adr/0001-local-only-macos-fork.md](docs/adr/0001-local-only-macos-fork.md) for the scope of this local-only macOS fork.

### Website

The static showcase page lives at `site/index.html`. Preview it locally with `tools/build_site.sh && python3 -m http.server -d _site 8000`.

## Credits

- Synced lyrics come from [LRCLIB](https://lrclib.net), a free and open lyrics database.
- With your token, lyrics can also come from [Apple Music](https://music.apple.com) (see [Apple Music lyrics](#apple-music-lyrics)).
- Phone drop follows the design of [Windfall](https://github.com/UvejsGj/Windfall)'s phone page (MIT). QR codes come from [qrcodegen](https://github.com/nayuki/QR-Code-generator) (MIT).
- Romaji under Japanese lyrics uses [mecab-ipadic](https://taku910.github.io/mecab/) read with [vibrato](https://github.com/daac-tools/vibrato) (MIT/Apache-2.0).
- Paired drop follows the concept of [PairDrop](https://github.com/schlagmichdoch/PairDrop)'s paired devices (no code taken), using [str0m](https://github.com/algesten/str0m) (MIT or Apache-2.0) for WebRTC.
- Prayer times use calculation methods from [Adhan](https://github.com/batoulapps/adhan-js) (MIT), Kemenag RI rules, [GeoNames](https://www.geonames.org) ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)) city data, IANA time zones, and the adzan recording "The Adhan - Muslim Call to Prayer - Aaqib Azeez" by Atcovi from Wikimedia Commons ([CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)).
- Built with [objc2](https://github.com/madsmtm/objc2) and [serde](https://serde.rs).

## License

The code is [MIT](LICENSE). The Oyenza Studio name, its logo, and the Oyen character (`docs/brand` and app icon) are not covered by the MIT license. The Japanese reading dictionary (`crates/poni-core/data/ja-readings.dic.zst`, the Japanese readings add-on) is derived from `mecab-ipadic` and keeps its own license in its `NOTICE.txt`. [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) lists third-party notices and crate licenses.
