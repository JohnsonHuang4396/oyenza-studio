# Personal Local-First macOS Fork (Remove Pro, Accounts, Updates, and Windows)

This repository is maintained as a personal, single-machine macOS build of Oyenza Studio. We remove the entire Studio Pro billing tier (all four Pro add-ons: AI usage, Downloader, Meeting notes / Live words, and IELTS Speaking Coach), the Oyenza account system (including Oyenza finance tracking, Health step sync, and Today's cloud calendar/flight sync), official auto-update checks (`studio.oyenza.com/latest.json`), and all Windows-specific code and installers (`installer/`). We keep **Today** as a pure local date, five-week calendar, and system status view, keep free account-less features (including Stocks, Paired Drop, LRCLIB lyrics, and free Add-on data downloads), and clean up `README.md`, `PRIVACY.md`, and `site/` pricing references to match.

## Considered Options

- **Keep local-capable Pro add-ons (AI usage, Downloader) unlocked and retain free Oyenza account features**: Rejected because the goal is a zero-account, zero-billing personal build without maintaining cloud auth flows or extra workspace crates (`studio-usage`).
- **Keep Windows source files untouched while only maintaining macOS**: Rejected because dead Windows platform code (`app.rs`, `gfx.rs`, `tray.rs`, `installer/`) creates ongoing maintenance friction and obscures the macOS-only architecture.
- **Remove the Today page completely**: Rejected because Today still provides a useful local five-week calendar grid and system status tiles without any account backend.

## Consequences

- `crates/studio-usage` is removed from the workspace.
- Official update notifications will never prompt to overwrite this custom macOS build with upstream releases.
- Merging future upstream changes that touch Windows code, Studio Pro, or Oyenza accounts will require manual cherry-picking rather than clean merges.
