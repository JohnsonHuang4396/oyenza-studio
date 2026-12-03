# Oyenza Studio privacy

Oyenza Studio in this repository is a personal, local-first macOS fork of Oyenza Studio (originally created by Jatevo Labs). It needs no account, has no paid tiers, no automatic update checks, no ads, no analytics, and no tracking. On its own, it sends nothing anywhere. Optional free features that use the network — lyrics lookups, Phone drop, Paired drop, Prayer times city lookups, Stocks, and downloadable Add-ons — connect only when you enable them.

## What leaves your Mac

**Lyrics lookups.** When a song plays and **Synced lyrics** is on, Oyenza Studio asks [LRCLIB](https://lrclib.net), a free public lyrics library, for that song's lyrics. The request carries the song's title, artist, album, and length, plus a User-Agent naming Oyenza Studio. LRCLIB is run independently and has its own terms. Answers are cached on your Mac so a song isn't looked up again every time it plays.

To stop lookups, right-click the island or click the menu bar icon and turn off **Synced lyrics**.

**Apple Music lyrics, only if you turn them on.** If you add your Apple Music token (from the menu bar or right-click menu under **Apple Music lyrics › Use token from clipboard**), Oyenza Studio also asks Apple Music for lyrics the way Apple's web player does. It checks the token, searches Apple Music's catalog for the playing song's artist and title, and downloads that song's lyrics. These requests go to Apple (`music.apple.com` and `amp-api.music.apple.com`) and carry your token; the token goes nowhere else. To stop, choose **Remove token** in the same menu.

**Phone drop, only while its panel is open.** When you open Phone drop on the Shelf, Oyenza Studio serves a small web page on your local network so your phone can send files to the Shelf and save Shelf files. Only a device on the same network with that session's secret link, which only the QR code carries, can open it. Files go straight between your phone and your Mac: nothing passes through the internet. Oyenza Studio reads nothing from an upload until you click **Accept**. The page stops working when you click **Done**, or after 10 minutes without a phone.

**Paired phones (Paired Drop), only after you pair one.** **Pair a phone** (Shelf › Phone) shows a QR code with a pairing secret generated on your Mac. The phone that scans it keeps the secret, and your Mac stores it in a file readable only by your macOS user account, without requiring any cloud account. While Oyenza Studio runs with paired phones configured, it keeps one connection open to the signaling server (`drop.oyenza.com`) so the phone can find your Mac from any network. The server sees your Mac's and phone's IP addresses, when they are online, and a pair address derived from the secret; it never sees the secret itself, a device name, a file name, or a file. Every message through it is signed with the secret. Files then go straight between phone and Mac, encrypted by WebRTC with keys created on the two devices. When both networks block a direct link, encrypted bytes pass through a Cloudflare relay that cannot read them. To find its own internet address, Oyenza Studio also asks a public STUN server (Cloudflare's or Google's) when a phone connects. **Remove** a phone in **Paired phones** and the pair stops working on both sides; with no paired phones, nothing is sent at all.

**Add-ons, only the ones you switch on.** Downloadable Add-ons (such as **Prayer times** and **Japanese readings**) stay off until you switch them on in the **+** tab (or when Japanese readings is offered under a Japanese song's lyrics). Switching one on downloads its data files from GitHub releases (`github.com` / `release-assets.githubusercontent.com`). Nothing about you goes with the request beyond standard HTTP metadata (your IP address and a User-Agent naming Oyenza Studio). Each file is verified against the size and SHA-256 fingerprint built into the app and rejected if it differs. Switching the add-on off deletes its downloaded files. While downloadable add-ons are off, nothing is downloaded.

**Prayer times' location, only while that add-on is on.** To pick the nearest kab/kota or city, Oyenza Studio asks macOS Location Services where your Mac is (System Settings › Privacy & Security › Location Services controls access). It checks when the add-on starts and again every few hours so travel updates the place. Coordinates are used locally on your Mac to choose the nearest place, then discarded: they are never saved or sent anywhere. Kemenag's kab/kota data is bundled in the add-on; cities outside Indonesia are looked up online, one small file at a time, from `studio.oyenza.com/places/` (hosted on GitHub Pages). Away from Kemenag's places, location lookup requests the cities in the surrounding 5-degree squares (about 550 km across); typing a place requests cities starting with the first two letters typed. Those requests carry nothing about you beyond standard page-view metadata (your IP address and User-Agent). Only the chosen place (name, coordinates, and time zone) is saved in your settings. Picking a place manually stops location queries.

**Stocks, only while that add-on is on and its tab is open.** The Stocks tab shows the IHSG and the stocks on your list with public prices from [oyenza.trade](https://oyenza.trade), without requiring an account. While the tab is open — and never while the Mac is locked or asleep — Oyenza Studio requests those prices when the tab opens, then about every 15 seconds while the Indonesia Stock Exchange trades, every minute around its sessions, and every 10 minutes while it is closed. The request carries only the ticker codes on your list plus standard HTTP metadata (your IP address and User-Agent). The first time search opens it downloads the list of listed stock codes and names, and picking 1M, 6M, or 1Y downloads that stock's daily closes for the year, once per app run. Your watchlist is saved locally with your tasks; prices stay in memory only. Switch Stocks off in Add-ons to stop.

Nothing else is sent anywhere. Music playback controls, volume, Bluetooth device pop-ups, the date and five-week calendar on Today, System metrics, Focus, Tasks, Shelf, Notifications, Script reader, Screen recorder, and Caffeine all run locally on your Mac. The Glass theme uses macOS's own native glass material and never captures your screen.

## What stays on your Mac

| What | Where |
|---|---|
| Settings, tasks, focus count, your Stocks list, and the Shelf's list of files (the files themselves stay where they are) | `~/Library/Application Support/Poni/` |
| Caffeine, once switched on: drinks logged in the last 14 days (type, shots/servings, beans, time, mg, and custom drink names) and add-on settings (bedtime, half-life, limits, and reminder) | `~/Library/Application Support/Poni/` (`data.json` and `settings.json`) |
| Lyrics cache and diagnostic log file (the log notes song lookups to help troubleshoot issues) | `~/Library/Caches/Poni/` and `~/Library/Logs/Poni/` |
| Your Apple Music token (if added), stored readable only by your macOS user account | `~/Library/Application Support/Poni/` |
| Paired phones (pairing secrets and names), stored readable only by your macOS user account | `~/Library/Application Support/Poni/` |
| Downloaded files of Add-ons you switched on (Prayer times: place list and adzan recording; Japanese readings: reading dictionary), deleted when switched off | `~/Library/Caches/Poni/addons/` |
| Files accepted from your phone with Phone drop or Paired drop | `~/Downloads/Oyenza Studio/` |
| Notifications and Screen recorder state | Memory only and flags in `~/Library/Application Support/Poni/` |

Removing Oyenza Studio from Applications leaves your settings and data in `~/Library/Application Support/Poni/`, caches in `~/Library/Caches/Poni/`, and logs in `~/Library/Logs/Poni/` until you delete them manually.

## Questions

Open an issue in this repository if you have questions about how this local macOS build handles data.
