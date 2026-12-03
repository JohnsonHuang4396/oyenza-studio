//! Add-ons: features that download only for the people who switch them on.
//!
//! An add-on's code is part of the app and stays asleep while it is off. The
//! switch downloads the add-on's files (data and sounds) from a pre-release
//! on the app's GitHub repository, and switching it off deletes them. Each
//! file's size and SHA-256 are built into the app, so a changed or broken
//! file is refused; new files come with a new app release (a new `tag`).
//! The apps' `services::addons` (one file, the Windows app's, which the Mac
//! app runs too) does the downloading.

use crate::i18n::Locale;
use crate::phonedrop::fmt_bytes;
use crate::settings::Settings;
use crate::sha256;

/// Where the files live: `<RELEASES>/<tag>/<name>`.
pub const RELEASES: &str = "https://github.com/lucacadalora/oyenza-studio/releases/download";

/// One file an add-on downloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddonFile {
    pub name: &'static str,
    pub size: u64,
    /// SHA-256, lowercase hex.
    pub sha256: &'static str,
    /// Where it comes from when that isn't the add-on's own release: a tool's
    /// own release, unchanged (the Downloader's yt-dlp and QuickJS). Saved
    /// under `name` all the same.
    pub url: Option<&'static str>,
}

impl AddonFile {
    /// True when `bytes` are exactly this file.
    pub fn matches(&self, bytes: &[u8]) -> bool {
        bytes.len() as u64 == self.size && sha256::hex(&sha256::sha256(bytes)) == self.sha256
    }

    /// The same for a file read from `r` 64 KB at a time, so checking one on
    /// disk never holds all of it in memory (the Downloader's yt-dlp is 24 MB).
    pub fn matches_read(&self, mut r: impl std::io::Read) -> bool {
        let (mut hash, mut n, mut buf) = (sha256::Sha256::new(), 0u64, vec![0u8; 64 * 1024]);
        loop {
            match r.read(&mut buf) {
                Ok(0) => break,
                Ok(k) => {
                    n += k as u64;
                    if n > self.size {
                        return false;
                    }
                    hash.update(&buf[..k]);
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return false,
            }
        }
        n == self.size && sha256::hex(&hash.finish()) == self.sha256
    }

    /// Whether this build of the app knows the file: a size and a SHA-256 to
    /// check it against. A placeholder (size 0, no SHA-256) stands for a file
    /// that isn't published yet, and nothing is downloaded for it.
    pub fn pinned(&self) -> bool {
        self.size > 0 && self.sha256.len() == 64 && self.sha256.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Addon {
    /// Stable id: the key in settings.json and the folder's name.
    pub id: &'static str,
    pub title: &'static str,
    pub title_zh: &'static str,
    /// What it does, in one line, for the Add-ons page.
    pub blurb: &'static str,
    pub blurb_zh: &'static str,
    /// The same in the Mac app, where `blurb` gives Windows' reason (None:
    /// `blurb` there too).
    pub mac_blurb: Option<&'static str>,
    pub mac_blurb_zh: Option<&'static str>,
    /// The release that holds this version of the files.
    pub tag: &'static str,
    pub files: &'static [AddonFile],
}

impl Addon {
    pub const fn title_for(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.title,
            Locale::ZhCn => self.title_zh,
        }
    }

    pub fn blurb_for(&self, locale: Locale, mac: bool) -> &'static str {
        match locale {
            Locale::En => self.mac_blurb.filter(|_| mac).unwrap_or(self.blurb),
            Locale::ZhCn => self.mac_blurb_zh.filter(|_| mac).unwrap_or(self.blurb_zh),
        }
    }
    /// Every file together, in bytes.
    pub fn size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }

    pub fn url(&self, file: &AddonFile) -> String {
        match file.url {
            Some(url) => url.to_string(),
            None => format!("{RELEASES}/{}/{}", self.tag, file.name),
        }
    }

    pub fn find(id: &str) -> Option<&'static Addon> {
        ALL.iter().copied().find(|a| a.id == id)
    }

    /// Whether it has files to download. One without (Script reader) is
    /// already in the app: the switch only shows or hides it, and the
    /// downloader never touches it.
    pub fn downloads(&self) -> bool {
        !self.files.is_empty()
    }

    /// Whether this build can get every file it needs ([`AddonFile::pinned`]).
    /// One that can't stays off ([`Status::Unpinned`]): a build made while a
    /// file is still a placeholder (a new add-on whose files aren't on its
    /// release yet).
    pub fn pinned(&self) -> bool {
        self.files.iter().all(AddonFile::pinned)
    }
}

/// Prayer times: the place list and the adzan (`addons/sholat/` in the repo).
/// `addon-sholat-3` brought a clearer adzan; versions up to 0.2.24 still
/// download `addon-sholat-1`, so never delete it.
pub const PRAYER_TIMES: Addon = Addon {
    id: "sholat",
    title: "Prayer times",
    title_zh: "礼拜时间",
    blurb: "Today's times for your city and a reminder in the island.",
    blurb_zh: "在灵动岛上查看所在城市的今日礼拜时间与提醒。",
    mac_blurb: None,
    mac_blurb_zh: None,
    tag: "addon-sholat-3",
    files: &[
        AddonFile { name: "places.json", size: 79_687, sha256: "4d2e1cd6c277b97273f415cf0460579db143fe92ac88f6e4bddb79cdf8cbf69b", url: None },
        AddonFile { name: "adzan.m4a", size: 878_695, sha256: "6b8097fa7dfa43bd61ce65894396518ea65dd9d940e56b251ffc4ae5e78c7420", url: None },
        AddonFile { name: "NOTICE.txt", size: 971, sha256: "166776256a3a8cb67e1ea42cd9b0f5ae17ddeca5bf7f35b72a0cd001a942ac2c", url: None },
    ],
};

/// The Japanese readings add-on's dictionary file (`romanize::JaDict`).
pub const JA_READINGS_FILE: &str = "ja-readings.dic.zst";

/// Japanese readings: Oyenza Studio's own reading dictionary, for romaji under
/// kanji on Macs and on PCs where Windows has no Japanese reading data (most
/// PCs outside Japan). Only people who play Japanese songs need it: the first
/// song whose kanji go unread switches it on ([`ja_switches_on`], once;
/// switched off by hand it stays off, and the Music page offers it under the
/// lyrics). The file is
/// `crates/poni-core/data/ja-readings.dic.zst` (tools/make_ja_dict.py), its
/// notice `addons/ja/NOTICE.txt`.
pub const JAPANESE_READINGS: Addon = Addon {
    id: "ja",
    title: "Japanese readings",
    title_zh: "日语注音",
    blurb: "Romaji under kanji in Japanese lyrics, where Windows can't read them.",
    blurb_zh: "在日语歌词的汉字下方显示日语注音。",
    mac_blurb: Some("Romaji under kanji in Japanese lyrics."),
    mac_blurb_zh: Some("在日语歌词的汉字下方显示日语注音。"),
    tag: "addon-ja-1",
    files: &[
        AddonFile { name: JA_READINGS_FILE, size: 3_790_036, sha256: "4950e5e42a2a48ad50396304c6bfbb8f9a97b33947e147007943361d65d856c8", url: None },
        AddonFile { name: "NOTICE.txt", size: 4_786, sha256: "fb8cd0420c2a8b04404c17a1a2ada30e0e1bbd73e54ef548bb60ede42198e079", url: None },
    ],
};

/// Script reader: the Script page, a teleprompter under the webcam. Its
/// code is in the app (a few dozen KB), so there is nothing to download; off,
/// the island has no Script tab, no Alt+Shift+S and nothing running for it.
pub const SCRIPT_READER: Addon = Addon {
    id: "script",
    title: "Script reader",
    title_zh: "提词器",
    blurb: "A teleprompter under your webcam, left out of screen shares.",
    blurb_zh: "位于摄像头下方的灵动岛滚动提词器。",
    mac_blurb: Some("A teleprompter under your webcam."),
    mac_blurb_zh: Some("位于摄像头下方的灵动岛滚动提词器。"),
    tag: "",
    files: &[],
};

/// System: the System page (the processor, graphics, memory, drives,
/// network and power, and the apps using them). A tab for everyone up to
/// 0.2.8; an add-on, off, in the versions after it, so the island's own tabs
/// are the everyday ones. Its code is in the app, so there is nothing to download.
/// Off, there is no System tab, and its readings never start at rest
/// (`Settings::system_history` only counts while it is on). Show over games
/// keeps its own switch: its readout reads the counters while a game is in
/// front, System on or off.
pub const SYSTEM: Addon = Addon {
    id: "system",
    title: "System",
    title_zh: "系统",
    blurb: "Live CPU, GPU, memory, drives, network and power, and the apps using them.",
    blurb_zh: "实时查看 CPU、GPU、内存、磁盘、网络、电源及占用应用。",
    mac_blurb: None,
    mac_blurb_zh: None,
    tag: "",
    files: &[],
};

/// Stocks: the Stocks page, the IHSG and up to ten IDX stocks with their
/// day's line, from oyenza.trade (`poni_core::stocks`). Its code is in the
/// app, so there is nothing to download. Off, there is no Stocks tab; on, the
/// prices are asked for only while its page is on screen.
pub const STOCKS: Addon = Addon {
    id: "stocks",
    title: "Stocks",
    title_zh: "行情",
    blurb: "The IHSG and up to 10 IDX stocks from oyenza.trade, 10 minutes behind IDX.",
    blurb_zh: "查看 IHSG 与最多 10 只 IDX 股票行情（源自 oyenza.trade，延迟 10 分钟）。",
    mac_blurb: None,
    mac_blurb_zh: None,
    tag: "",
    files: &[],
};

/// Caffeine: the Caffeine page, drinks the person adds (an espresso drink by
/// its shots and beans, the rest by serving), how much is still in them hour
/// by hour, and a reminder before the day's last call (`poni_core::caffeine`).
/// Its code is in the app, so there is nothing to download. Off, there is no
/// Caffeine tab and no reminder.
pub const CAFFEINE: Addon = Addon {
    id: "caffeine",
    title: "Caffeine",
    title_zh: "咖啡因",
    blurb: "Add what you drink and see how much caffeine is still in you at bedtime, with a reminder before your last coffee.",
    blurb_zh: "记录每日饮品并估算睡前体内剩余咖啡因，在当日末杯前提醒。",
    mac_blurb: None,
    mac_blurb_zh: None,
    tag: "",
    files: &[],
};

/// Screen recorder: the Record page and the recording pill, the face of
/// Oyenza Studio Recorder (its own install, about 120 MB). Its code is in the
/// island, so there is nothing to download. It shows on the Add-ons page once
/// the recorder is installed, and is on from then until switched off
/// (`Settings::recorder_on`). Off, there is no Record tab, and the recorder
/// shows its own bar and controls.
pub const SCREEN_RECORDER: Addon = Addon {
    id: "recorder",
    title: "Screen recorder",
    title_zh: "录屏",
    blurb: "Record your screen from the island, with Oyenza Studio Recorder.",
    blurb_zh: "通过 Oyenza Studio Recorder 直接从灵动岛录制屏幕。",
    mac_blurb: None,
    mac_blurb_zh: None,
    tag: "",
    files: &[],
};

/// Every add-on, in the order the Add-ons page lists them.
pub const ALL: [&Addon; 7] = [&PRAYER_TIMES, &JAPANESE_READINGS, &SCRIPT_READER, &SYSTEM, &STOCKS, &CAFFEINE, &SCREEN_RECORDER];

/// Whether Japanese readings switch themselves on for a song whose kanji went
/// unread for want of them (`wants`): only while the person reads
/// pronunciations, and only if they never switched the add-on on or off
/// themselves (one switched off by hand stays off).
pub fn ja_switches_on(settings: &Settings, wants: bool) -> bool {
    wants && settings.lyrics_pronunciation && settings.addon_unset(JAPANESE_READINGS.id)
}

/// What the Music page says under a Japanese song whose kanji went unread for
/// want of Japanese readings, by where that add-on stands, and whether a
/// click gets it (switches it on). None once it's in place.
pub fn ja_offer(status: Status) -> Option<(String, bool)> {
    ja_offer_for(status, Locale::En)
}

/// Localized variant of [`ja_offer`].
pub fn ja_offer_for(status: Status, locale: Locale) -> Option<(String, bool)> {
    match locale {
        Locale::En => match status {
            Status::Off => Some((format!("Romaji for kanji: get Japanese readings ({})", fmt_bytes(JAPANESE_READINGS.size())), true)),
            Status::Checking => Some(("Checking Japanese readings\u{2026}".to_string(), false)),
            Status::Downloading { done, total } => Some((format!("Getting Japanese readings \u{b7} {} of {}", fmt_bytes(done), fmt_bytes(total)), false)),
            Status::Waiting => Some(("Japanese readings download once you're online".to_string(), false)),
            Status::Failed | Status::Unpinned => Some(("Japanese readings didn't download: see Add-ons".to_string(), false)),
            Status::Ready => None,
        },
        Locale::ZhCn => match status {
            Status::Off => Some((format!("日语歌词注音：获取日语注音扩展（{}）", fmt_bytes(JAPANESE_READINGS.size())), true)),
            Status::Checking => Some(("正在检查日语注音\u{2026}".to_string(), false)),
            Status::Downloading { done, total } => Some((format!("正在获取日语注音 \u{b7} {} / {}", fmt_bytes(done), fmt_bytes(total)), false)),
            Status::Waiting => Some(("联网后将自动下载日语注音".to_string(), false)),
            Status::Failed | Status::Unpinned => Some(("日语注音下载失败：请查看扩展页".to_string(), false)),
            Status::Ready => None,
        },
    }
}

/// Where an add-on stands, as the Add-ons page shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Switched off: none of its files on this PC, nothing running.
    Off,
    /// Switched on; looking at the files already on this PC.
    Checking,
    /// Bytes so far of the add-on's total.
    Downloading { done: u64, total: u64 },
    /// Switched on with no internet: the download starts by itself later.
    Waiting,
    /// Switched on, every file in place.
    Ready,
    /// A file came back different from the one the app expects, so it was
    /// thrown away. Trying again is the person's call (off, then on).
    Failed,
    /// Asked to switch on, but this build can't get its files yet
    /// ([`Addon::pinned`]): it stays off, and nothing downloads.
    Unpinned,
}

impl Status {
    /// The switch shows on for everything but `Off`, and `Unpinned`, which
    /// stays off.
    pub fn is_on(self) -> bool {
        !matches!(self, Status::Off | Status::Unpinned)
    }

    /// The line under the add-on's name; `mac`: in the Mac app.
    pub fn line(self, addon: &Addon, mac: bool) -> String {
        self.line_for(addon, mac, Locale::En)
    }

    /// Localized variant of [`Status::line`].
    pub fn line_for(self, addon: &Addon, mac: bool, locale: Locale) -> String {
        match locale {
            Locale::En => {
                let here = if mac { "this Mac" } else { "this PC" };
                match self {
                    Status::Off => addon.blurb_for(Locale::En, mac).to_string(),
                    Status::Checking => format!("Checking its files on {here}"),
                    Status::Downloading { done, total } => format!("Downloading · {} of {}", fmt_bytes(done), fmt_bytes(total)),
                    Status::Waiting => "No internet. It downloads by itself once you're back online.".to_string(),
                    Status::Ready if !addon.downloads() => "On".to_string(),
                    Status::Ready => format!("On · {} on {here}", fmt_bytes(addon.size())),
                    Status::Failed => "The download didn't come through right. Switch it off and on to try again.".to_string(),
                    Status::Unpinned => "This version can't get its files yet, so it stays off.".to_string(),
                }
            }
            Locale::ZhCn => {
                let here = if mac { "此 Mac" } else { "此电脑" };
                match self {
                    Status::Off => addon.blurb_for(Locale::ZhCn, mac).to_string(),
                    Status::Checking => format!("正在检查{here}上的文件"),
                    Status::Downloading { done, total } => format!("下载中 · {} / {}", fmt_bytes(done), fmt_bytes(total)),
                    Status::Waiting => "当前无网络，联网后将自动下载。".to_string(),
                    Status::Ready if !addon.downloads() => "已开启".to_string(),
                    Status::Ready => format!("已开启 · {}（{here}）", fmt_bytes(addon.size())),
                    Status::Failed => "下载校验失败，请关闭后重新开启以重试。".to_string(),
                    Status::Unpinned => "当前版本暂无法获取所需文件，保持关闭。".to_string(),
                }
            }
        }
    }

    /// Download progress 0..1, while downloading.
    pub fn progress(self) -> Option<f32> {
        match self {
            Status::Downloading { done, total } if total > 0 => Some((done as f64 / total as f64).clamp(0.0, 1.0) as f32),
            Status::Downloading { .. } => Some(0.0),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn japanese_readings_switch_on_once_for_a_song_that_needs_them() {
        let mut s = Settings::default();
        assert!(ja_switches_on(&s, true), "the first Japanese song with unread kanji");
        assert!(!ja_switches_on(&s, false), "a song that reads without them");
        s.lyrics_pronunciation = false;
        assert!(!ja_switches_on(&s, true), "pronunciations off: nothing to read them for");
        s.lyrics_pronunciation = true;
        s.set_addon(JAPANESE_READINGS.id, true);
        assert!(!ja_switches_on(&s, true), "already on");
        s.set_addon(JAPANESE_READINGS.id, false);
        assert!(!ja_switches_on(&s, true), "switched off by hand: stays off");
        // Another add-on's switch doesn't count as an answer.
        let mut s = Settings::default();
        s.set_addon(PRAYER_TIMES.id, false);
        assert!(ja_switches_on(&s, true));
    }

    #[test]
    fn script_reader_is_built_in() {
        assert!(!SCRIPT_READER.downloads() && SCRIPT_READER.size() == 0);
        assert!(PRAYER_TIMES.downloads() && JAPANESE_READINGS.downloads());
        assert_eq!(Status::Ready.line(&SCRIPT_READER, false), "On");
        assert_eq!(Status::Off.line(&SCRIPT_READER, true), "A teleprompter under your webcam.");
        assert_eq!(Addon::find("script"), Some(&SCRIPT_READER));
    }

    #[test]
    fn built_in_add_ons_are_off_until_switched_on() {
        for a in [&SYSTEM, &STOCKS, &CAFFEINE] {
            assert!(!a.downloads() && a.size() == 0, "{}", a.id);
            assert_eq!(Addon::find(a.id), Some(a));
            assert_eq!(Status::Ready.line(a, false), "On");
            assert!(!Settings::default().addon_on(a.id), "{} is off for everyone until they switch it on", a.id);
        }
        // Health (Oyenza phone steps) and Clipboard history are not in this local-only build.
        assert_eq!(Addon::find("health"), None);
        assert_eq!(Addon::find("clipboard"), None);
        // Notifications left the add-ons after 0.2.24: it's on wherever Windows
        // lets the copy read notifications, and Settings' tabs row switches it off.
        assert_eq!(Addon::find("notifications"), None);
    }

    #[test]
    fn screen_recorder_is_on_once_the_recorder_is_installed() {
        assert!(!SCREEN_RECORDER.downloads() && SCREEN_RECORDER.size() == 0);
        assert_eq!(Addon::find("recorder"), Some(&SCREEN_RECORDER));
        let mut s = Settings::default();
        assert!(!s.recorder_on(false), "no recorder: nothing to show");
        assert!(s.recorder_on(true), "installing the recorder is the switch");
        s.set_addon(SCREEN_RECORDER.id, false);
        assert!(!s.recorder_on(true), "switched off by hand: stays off");
        s.set_addon(SCREEN_RECORDER.id, true);
        assert!(s.recorder_on(true) && !s.recorder_on(false));
    }

    #[test]
    fn prayer_times_files_are_the_ones_in_the_repo() {
        // The pinned fingerprints must match addons/sholat/, which is what the release holds.
        let repo: [(&str, &[u8]); 3] = [
            ("places.json", include_bytes!("../../../addons/sholat/places.json")),
            ("adzan.m4a", include_bytes!("../../../addons/sholat/adzan.m4a")),
            ("NOTICE.txt", include_bytes!("../../../addons/sholat/NOTICE.txt")),
        ];
        assert_eq!(PRAYER_TIMES.files.len(), repo.len());
        for (f, (name, bytes)) in PRAYER_TIMES.files.iter().zip(repo) {
            assert_eq!(f.name, name);
            assert!(f.matches(bytes), "{name}: size {} sha256 {}", bytes.len(), sha256::hex(&sha256::sha256(bytes)));
        }
        let mut broken = repo[2].1.to_vec();
        broken[0] ^= 1;
        assert!(!PRAYER_TIMES.files[2].matches(&broken));
        assert!(!PRAYER_TIMES.files[2].matches(&repo[2].1[1..]));
    }

    #[test]
    fn japanese_readings_files_are_the_ones_in_the_repo() {
        // The dictionary make_ja_dict.py builds, and the notice that travels with it.
        let repo: [(&str, &[u8]); 2] = [
            (JA_READINGS_FILE, include_bytes!("../data/ja-readings.dic.zst")),
            ("NOTICE.txt", include_bytes!("../../../addons/ja/NOTICE.txt")),
        ];
        assert_eq!(JAPANESE_READINGS.files.len(), repo.len());
        for (f, (name, bytes)) in JAPANESE_READINGS.files.iter().zip(repo) {
            assert_eq!(f.name, name);
            assert!(f.matches(bytes), "{name}: size {} sha256 {}", bytes.len(), sha256::hex(&sha256::sha256(bytes)));
        }
        let ja = Addon::find("ja").unwrap();
        assert_eq!(ja.url(&ja.files[0]), "https://github.com/lucacadalora/oyenza-studio/releases/download/addon-ja-1/ja-readings.dic.zst");
        assert_eq!(Status::Off.line(ja, false), ja.blurb);
        assert_eq!(Status::Ready.line(ja, false), "On · 3.8 MB on this PC");
        // The Mac app has no Windows reason to give, and says Mac.
        assert_eq!(Status::Off.line(ja, true), "Romaji under kanji in Japanese lyrics.");
        assert_eq!(Status::Checking.line(ja, true), "Checking its files on this Mac");
        assert_eq!(Status::Ready.line(ja, true), "On · 3.8 MB on this Mac");
    }

    #[test]
    fn the_music_page_offers_japanese_readings_until_they_are_here() {
        assert_eq!(ja_offer(Status::Off), Some(("Romaji for kanji: get Japanese readings (3.8 MB)".to_string(), true)));
        let (line, click) = ja_offer(Status::Downloading { done: 1_700_000, total: JAPANESE_READINGS.size() }).unwrap();
        assert_eq!(line, "Getting Japanese readings · 1.7 MB of 3.8 MB");
        assert!(!click);
        for s in [Status::Checking, Status::Waiting, Status::Failed] {
            assert!(ja_offer(s).is_some_and(|(_, click)| !click), "{s:?} says where it stands, nothing to click");
        }
        assert_eq!(ja_offer(Status::Ready), None);
    }

    #[test]
    fn files_come_from_the_release() {
        let a = Addon::find("sholat").unwrap();
        assert_eq!(a.url(&a.files[1]), "https://github.com/lucacadalora/oyenza-studio/releases/download/addon-sholat-3/adzan.m4a");
        assert_eq!(a.size(), 959_353);
        assert!(Addon::find("nope").is_none());
    }

    #[test]
    fn lines_say_what_is_happening() {
        let a = &PRAYER_TIMES;
        assert_eq!(Status::Off.line(a, false), a.blurb);
        assert_eq!(Status::Off.line(a, true), a.blurb, "no Mac line of its own: the same");
        assert_eq!(Status::Downloading { done: 500_000, total: a.size() }.line(a, false), "Downloading · 500 KB of 959 KB");
        assert_eq!(Status::Ready.line(a, false), "On · 959 KB on this PC");
        assert!(!Status::Off.is_on() && Status::Waiting.is_on() && Status::Failed.is_on());
        assert_eq!(Status::Downloading { done: 1, total: 4 }.progress(), Some(0.25));
        assert_eq!(Status::Downloading { done: 0, total: 0 }.progress(), Some(0.0));
        assert_eq!(Status::Ready.progress(), None);
    }

    #[test]
    fn catalogue_contains_only_seven_free_add_ons() {
        for removed in ["health", "oyenza", "ai", "ai_usage", "downloader", "notes", "meeting_notes", "ielts"] {
            assert!(ALL.iter().all(|a| a.id != removed), "ALL must not contain {removed}");
            assert_eq!(Addon::find(removed), None, "Addon::find({removed}) must be None");
        }
        assert_eq!(ALL.len(), 7);
        let ids: Vec<&str> = ALL.iter().map(|a| a.id).collect();
        assert_eq!(ids, ["sholat", "ja", "script", "system", "stocks", "caffeine", "recorder"]);
    }

    #[test]
    fn add_ons_are_listed_in_order_each_with_its_own_id() {
        let ids: Vec<&str> = ALL.iter().map(|a| a.id).collect();
        assert_eq!(ids, ["sholat", "ja", "script", "system", "stocks", "caffeine", "recorder"]);
        for (i, a) in ALL.iter().enumerate() {
            // The key in settings.json and the folder's name.
            assert!(!a.id.is_empty() && a.id.bytes().all(|b| b.is_ascii_lowercase()), "{}", a.id);
            assert!(ALL[..i].iter().all(|b| b.id != a.id && b.title != a.title), "{} twice", a.id);
            assert_eq!(Addon::find(a.id), Some(*a));
            assert_eq!(a.downloads(), !a.tag.is_empty(), "{}: a release exactly when there are files", a.id);
            // Each file a name of its own in the folder, and none of the
            // downloader's own there (its `.ok` stamp, a `.part` on its way).
            for (j, f) in a.files.iter().enumerate() {
                assert!(a.files[..j].iter().all(|g| g.name != f.name), "{}: {} twice", a.id, f.name);
                assert!(!f.name.starts_with('.') && !f.name.ends_with(".part") && !f.name.contains(['/', '\\']), "{}: {}", a.id, f.name);
            }
        }
    }

    #[test]
    fn an_add_on_with_a_placeholder_file_stays_off() {
        const SOON: Addon = Addon {
            id: "soon",
            title: "Soon",
            title_zh: "即将推出",
            blurb: "Not out yet.",
            blurb_zh: "尚未发布。",
            mac_blurb: None,
            mac_blurb_zh: None,
            tag: "addon-soon-1",
            files: &[
                AddonFile { name: "tool.exe", size: 2_151_363, sha256: "2aeabf0092c3262d6b2609824418f7dd7ed1f1df939f73b2b15645230cac0d77", url: None },
                AddonFile { name: "NOTICE.txt", size: 0, sha256: "", url: None },
            ],
        };
        let tool = SOON.files[0];
        assert!(tool.pinned() && !SOON.files[1].pinned() && !SOON.pinned());
        // Half a pin is none.
        for f in [
            AddonFile { sha256: "", ..tool },
            AddonFile { size: 0, ..tool },
            AddonFile { sha256: &tool.sha256[1..], ..tool },
            AddonFile { sha256: "2AEABF0092C3262D6B2609824418F7DD7ED1F1DF939F73B2B15645230CAC0D77", ..tool },
        ] {
            assert!(!f.pinned(), "{f:?}");
        }
        // Everything in the app has its files pinned (built-ins have none to pin).
        for a in ALL.iter().copied() {
            assert!(a.pinned(), "{} ({})", a.id, a.tag);
        }
        // The switch stays off and the line says why; nothing comes in.
        let s = Status::Unpinned;
        assert!(!s.is_on() && s.progress().is_none());
        assert_eq!(s.line(&SOON, false), "This version can't get its files yet, so it stays off.");
        assert_eq!(s.line(&SOON, true), s.line(&SOON, false));
        assert!(ja_offer(s).is_some_and(|(_, click)| !click));
    }

    #[test]
    fn a_file_on_disk_is_checked_a_piece_at_a_time() {
        // The dictionary (3.8 MB) in 64 KB reads, against the same pin.
        let dict: &[u8] = include_bytes!("../data/ja-readings.dic.zst");
        let f = &JAPANESE_READINGS.files[0];
        assert!(f.matches_read(dict));
        let mut changed = dict.to_vec();
        *changed.last_mut().unwrap() ^= 1;
        assert!(!f.matches_read(&changed[..]));
        assert!(!f.matches_read(&dict[..dict.len() - 1]), "a byte short");
        assert!(!f.matches_read(std::io::Read::chain(dict, &b"!"[..])), "a byte more");
        // A file that can't be read to its end isn't the file.
        struct Unplugged;
        impl std::io::Read for Unplugged {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("unplugged"))
            }
        }
        assert!(!f.matches_read(Unplugged));
    }

    #[test]
    fn a_big_add_on_reads_well() {
        // About the Downloader's size with FFmpeg: whole megabytes from 10 MB up.
        const BIG: Addon = Addon {
            id: "big",
            title: "Big",
            title_zh: "大型扩展",
            blurb: "Big tools.",
            blurb_zh: "大型工具。",
            mac_blurb: None,
            mac_blurb_zh: None,
            tag: "addon-big-1",
            files: &[AddonFile { name: "big.exe", size: 30_100_000, sha256: "f5389d3698ecde4ef06f4e6b1ce0294fe9ac1396228c8990b8d3416d6d177a7d", url: None }],
        };
        assert_eq!(fmt_bytes(BIG.size()), "30 MB", "its size on the page while it's off");
        assert_eq!(Status::Downloading { done: 12_345_678, total: BIG.size() }.line(&BIG, false), "Downloading · 12 MB of 30 MB");
        assert_eq!(Status::Ready.line(&BIG, false), "On · 30 MB on this PC");
    }

    #[test]
    fn seven_retained_addons_have_glossary_aligned_bilingual_titles_and_blurbs() {
        let expected = [
            ("sholat", "Prayer times", "礼拜时间"),
            ("ja", "Japanese readings", "日语注音"),
            ("script", "Script reader", "提词器"),
            ("system", "System", "系统"),
            ("stocks", "Stocks", "行情"),
            ("caffeine", "Caffeine", "咖啡因"),
            ("recorder", "Screen recorder", "录屏"),
        ];
        let forbidden = ["罗马音", "番茄钟", "插件", "偏好设置", "剪贴板", "样式"];
        assert_eq!(ALL.len(), expected.len());
        for (addon, (id, en, zh)) in ALL.iter().zip(expected) {
            assert_eq!(addon.id, id);
            assert_eq!(addon.title_for(Locale::En), en);
            assert_eq!(addon.title_for(Locale::ZhCn), zh);
            let en_blurb = addon.blurb_for(Locale::En, true);
            let zh_blurb = addon.blurb_for(Locale::ZhCn, true);
            assert!(!en_blurb.is_empty() && !zh_blurb.is_empty());
            assert_ne!(en_blurb, zh_blurb);
            assert!(zh_blurb.chars().any(|c| !c.is_ascii()), "{id} zh blurb must be Chinese: {zh_blurb}");
            for term in forbidden {
                assert!(!zh.contains(term), "{id} zh title contains forbidden term {term}: {zh}");
                assert!(!zh_blurb.contains(term), "{id} zh blurb contains forbidden term {term}: {zh_blurb}");
            }
        }
        // When mac_blurb_zh is None, ZhCn on Mac must fall back to blurb_zh rather than English mac_blurb.
        const FALLBACK: Addon = Addon {
            id: "fb",
            title: "Fallback",
            title_zh: "回退",
            blurb: "English default.",
            blurb_zh: "中文默认说明。",
            mac_blurb: Some("English Mac."),
            mac_blurb_zh: None,
            tag: "",
            files: &[],
        };
        assert_eq!(FALLBACK.blurb_for(Locale::ZhCn, true), "中文默认说明。");
        assert_eq!(FALLBACK.blurb_for(Locale::En, true), "English Mac.");
        assert_eq!(Status::Ready.line_for(&SCRIPT_READER, true, Locale::ZhCn), "已开启");
        assert!(Status::Downloading { done: 500_000, total: PRAYER_TIMES.size() }.line_for(&PRAYER_TIMES, true, Locale::ZhCn).contains("下载中"));
        assert!(ja_offer_for(Status::Off, Locale::ZhCn).is_some_and(|(s, click)| s.contains("日语注音") && click));
        assert_eq!(ja_offer_for(Status::Ready, Locale::ZhCn), None);
    }
}
