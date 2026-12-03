# Zero-Dependency Static Bilingual i18n and Native macOS IME

We add English (`en`) and Simplified Chinese (`zh-CN`) support to all native client UI surfaces (all retained **Island** pages, **Settings** window, macOS menu bar, **Add-ons** metadata, and date/weekday/month formatting) using a zero-dependency compile-time Rust translation module in `poni-core`, defaulting to system language detection (`Auto` via `NSLocale::preferredLanguages()`) with immediate UI refresh on language change and relying on macOS Core Text's built-in CJK font fallback rather than bundling Chinese fonts. For Chinese text input, we implement macOS's `NSTextInputClient` protocol on `IslandView` (routing `keyDown:` through `interpretKeyEvents:` and positioning the candidate window via `firstRectForCharacterRange:`) and add inline **Preedit** underline rendering in `ui.rs`, so **Tasks** and all shared text inputs support native IME composition.

## Considered Options

- **Introduce an external i18n crate (e.g., Fluent / rust-i18n) with runtime translation files**: Rejected to honor the repo's "Keep it light" binary-size and zero-runtime-overhead principle when only two static locales are needed.
- **Also localize the embedded Phone Drop mobile web page**: Rejected to keep scope focused on the native desktop client; the mobile web page remains English.
- **Hard-replace English strings with Chinese instead of bilingual switching**: Rejected so the user can switch between Simplified Chinese and English at any time without rebuilding.
- **Accept committed IME text only without inline Preedit rendering**: Rejected because macOS Chinese input without marked-text feedback and cursor-anchored candidate windows feels broken inside a `NonactivatingPanel`.

## Consequences

- Binary size and idle memory overhead stay minimal (no extra crates, no bundled CJK font files, no runtime file parsing).
- Switching language in **Settings** requires rebuilding the macOS menu bar items and triggering a full redraw of the **Island** and **Settings** window so changes take effect immediately without restart.
- `NonactivatingPanel` focus handling (`resignKeyWindow`) must tolerate IME candidate windows appearing without prematurely dropping text focus or clearing **Preedit** state.
