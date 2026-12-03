//! The menu bar item (Oyen's mark) and its menu, also shown on a right-click
//! of the island. It carries what works on the Mac so far; lyrics and the
//! Apple Music token join it with the music slice.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, sel, AllocAnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSControlStateValueOff, NSControlStateValueOn, NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem, NSVariableStatusItemLength,
};
use objc2_core_foundation::CGFloat;
use objc2_core_graphics::{CGBlendMode, CGContext};
use objc2_foundation::{NSObject, NSObjectProtocol, NSSize, NSString};
use poni_core::i18n::{tr, Locale};
use poni_core::settings::{IdleStyle, Settings, Theme};
use std::cell::RefCell;

pub use crate::services::login::Status as Login;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuCmd {
    /// "Advanced settings…": the Settings window.
    ShowSettings,
    TogglePinned,
    /// "Move island to the centre": back from where it was dragged along the top edge.
    CentreIsland,
    SetTheme(Theme),
    SetIdleStyle(IdleStyle),
    ToggleSounds,
    /// true: hide in full-screen apps; false: stay on top of them.
    SetHideFullscreen(bool),
    ToggleLogin,
    ToggleLyrics,
    TogglePronunciation,
    AppleMusicToken,
    AppleMusicHelp,
    AppleMusicForget,
    OpenSettings,
    ReloadSettings,
    OpenDataFolder,
    About,
    RecordScreen,
    Quit,
}

pub enum MenuItem {
    Item { label: String, cmd: MenuCmd, checked: bool, key: &'static str },
    Sub { label: String, items: Vec<MenuItem> },
    /// A line to read, not to pick (greyed out).
    Info { label: String },
    Separator,
}

fn item(label: &str, cmd: MenuCmd, checked: bool) -> MenuItem {
    MenuItem::Item { label: label.to_string(), cmd, checked, key: "" }
}

/// Move island to the centre shows while `s.island_x` is set (the app
/// passes it only where the island moves).
pub fn menu_items(s: &Settings, pinned: bool, login: Login, recorder: bool, locale: Locale) -> Vec<MenuItem> {
    let theme = |en: &str, zh: &str, t: Theme| item(tr(locale, en, zh), MenuCmd::SetTheme(t), s.theme == t);
    let fullscreen = |en: &str, zh: &str, hide: bool| item(tr(locale, en, zh), MenuCmd::SetHideFullscreen(hide), s.hide_in_fullscreen == hide);
    // The theme's own idle looks (the status bar is Pill's), the one it
    // draws ticked: outside Pill a picked status bar shows as the clock.
    let shown = crate::pill::status::shown(s.theme, s.idle_style);
    let style = |st: IdleStyle| {
        let label = match st {
            IdleStyle::Clock => tr(locale, "Clock", "时钟"),
            // In the Oyen theme the eyes are Oyen's own.
            IdleStyle::Eyes if s.theme == Theme::Oyen => "Oyen",
            IdleStyle::Eyes => tr(locale, "Eyes", "眼睛"),
            IdleStyle::Minimal => tr(locale, "Minimal", "极简"),
            IdleStyle::Hidden => tr(locale, "Hidden until hover", "悬停前隐藏"),
            IdleStyle::Status => tr(locale, "Status bar", "状态栏"),
        };
        item(label, MenuCmd::SetIdleStyle(st), shown == st)
    };
    let about_label = match locale {
        Locale::En => crate::version::about_label(),
        Locale::ZhCn => format!("关于 Oyenza Studio {}", crate::version::VERSION),
    };
    let mut items = vec![
        MenuItem::Item { label: tr(locale, "Advanced settings…", "高级设置…").into(), cmd: MenuCmd::ShowSettings, checked: false, key: "," },
        MenuItem::Separator,
        item(tr(locale, "Keep island open", "保持灵动岛展开"), MenuCmd::TogglePinned, pinned),
        MenuItem::Sub {
            label: tr(locale, "Theme", "主题").into(),
            items: vec![
                theme("Classic", "经典", Theme::Classic),
                theme("Oyen", "Oyen", Theme::Oyen),
                theme("Glass", "玻璃", Theme::Glass),
                theme("Pill", "胶囊", Theme::Pill),
                theme("Diorama", "像素微景", Theme::Diorama),
            ],
        },
        MenuItem::Sub { label: tr(locale, "Idle look", "待机外观").into(), items: crate::pill::status::looks(s.theme).iter().map(|l| style(*l)).collect() },
        item(tr(locale, "Synced lyrics", "同步歌词"), MenuCmd::ToggleLyrics, s.lyrics),
        item(
            tr(locale, "Lyrics pronunciation (romaji, pinyin, Korean)", "歌词注音（日语注音、拼音、韩语）"),
            MenuCmd::TogglePronunciation,
            s.lyrics_pronunciation,
        ),
        apple_music_menu(locale),
        item(tr(locale, "Sounds", "提示音"), MenuCmd::ToggleSounds, s.sounds),
        MenuItem::Sub {
            label: tr(locale, "In full-screen apps", "全屏应用内").into(),
            items: vec![fullscreen("Hide", "隐藏", true), fullscreen("Stay on top", "保持置顶", false)],
        },
        match login {
            Login::NeedsApproval => item(tr(locale, "Start at login (allow in System Settings)", "登录时启动（请在系统设置中允许）"), MenuCmd::ToggleLogin, false),
            Login::On => item(tr(locale, "Start at login", "登录时启动"), MenuCmd::ToggleLogin, true),
            _ => item(tr(locale, "Start at login", "登录时启动"), MenuCmd::ToggleLogin, false),
        },
        MenuItem::Separator,
        item(tr(locale, "Open settings file", "打开设置文件"), MenuCmd::OpenSettings, false),
        item(tr(locale, "Reload settings", "重新加载设置"), MenuCmd::ReloadSettings, false),
        item(tr(locale, "Open data folder", "打开数据文件夹"), MenuCmd::OpenDataFolder, false),
        item(&about_label, MenuCmd::About, false),
        MenuItem::Separator,
        MenuItem::Item { label: tr(locale, "Quit Oyenza Studio", "退出 Oyenza Studio").into(), cmd: MenuCmd::Quit, checked: false, key: "q" },
    ];
    // Only while the island sits off the middle, under Keep island open.
    if s.island_x.is_some() {
        let at = items.iter().position(|i| matches!(i, MenuItem::Item { cmd: MenuCmd::TogglePinned, .. })).map_or(items.len(), |i| i + 1);
        items.insert(at, item(tr(locale, "Move island to the centre", "将灵动岛移回居中"), MenuCmd::CentreIsland, false));
    }
    // Only once the separate recorder app is installed: until then the
    // island doesn't mention recording at all.
    if recorder {
        items.splice(0..0, [item(tr(locale, "Record this screen", "录制此屏幕"), MenuCmd::RecordScreen, false), MenuItem::Separator]);
    }
    items
}

/// Opt-in lyrics from Apple Music with the person's own token.
fn apple_music_menu(locale: Locale) -> MenuItem {
    let on = crate::paths::apple_music_token_path().exists();
    let mut items = vec![
        item(tr(locale, "Use token from clipboard", "使用剪贴板中的令牌"), MenuCmd::AppleMusicToken, false),
        item(tr(locale, "How to get the token", "如何获取令牌"), MenuCmd::AppleMusicHelp, false),
    ];
    if on {
        items.push(MenuItem::Separator);
        items.push(item(tr(locale, "Remove token", "移除令牌"), MenuCmd::AppleMusicForget, false));
    }
    MenuItem::Sub {
        label: if on {
            tr(locale, "Apple Music lyrics: on", "Apple Music 歌词：已开启").into()
        } else {
            tr(locale, "Apple Music lyrics", "Apple Music 歌词").into()
        },
        items,
    }
}

define_class!(
    /// Receives the menu's clicks; each item's tag indexes the built commands.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PoniMenuTarget"]
    pub struct MenuTarget;

    unsafe impl NSObjectProtocol for MenuTarget {}

    impl MenuTarget {
        #[unsafe(method(pick:))]
        fn pick(&self, sender: &NSMenuItem) {
            let cmd = CMDS.with(|c| c.borrow().get(sender.tag() as usize).copied());
            if let Some(cmd) = cmd {
                crate::app::on_menu(cmd);
            }
        }
    }
);

thread_local! {
    /// The commands behind the current menu's items (index = item tag).
    static CMDS: RefCell<Vec<MenuCmd>> = const { RefCell::new(Vec::new()) };
    /// The status item, for opening its menu from code (the smoke test).
    static ITEM: RefCell<Option<Retained<NSStatusItem>>> = const { RefCell::new(None) };
}

/// Open the menu bar item's menu, as a click on it would. Runs the menu's own
/// tracking loop, so call it with the app not borrowed.
pub fn open_menu() {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let item = ITEM.with(|i| i.borrow().clone());
    if let Some(button) = item.and_then(|i| i.button(mtm)) {
        unsafe { button.performClick(None) };
    }
}

pub struct MenuBar {
    item: Retained<NSStatusItem>,
    target: Retained<MenuTarget>,
    pub menu: Retained<NSMenu>,
}

impl MenuBar {
    pub fn add(mtm: MainThreadMarker, s: &Settings, pinned: bool, login: Login, locale: Locale) -> MenuBar {
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        if let Some(button) = item.button(mtm) {
            match mark_image(mtm) {
                Some(img) => button.setImage(Some(&img)),
                None => button.setTitle(&NSString::from_str("Poni")),
            }
            button.setToolTip(Some(&NSString::from_str(&format!("Oyenza Studio {}", crate::version::VERSION))));
        }
        let target: Retained<MenuTarget> = unsafe { objc2::msg_send![MenuTarget::alloc(mtm), init] };
        let menu = build(mtm, &target, &menu_items(s, pinned, login, crate::services::recorder::installed(), locale));
        item.setMenu(Some(&menu));
        ITEM.with(|i| *i.borrow_mut() = Some(item.clone()));
        MenuBar { item, target, menu }
    }

    /// Rebuild the menu (ticks follow the settings).
    pub fn refresh(&mut self, mtm: MainThreadMarker, s: &Settings, pinned: bool, login: Login, locale: Locale) {
        self.menu = build(mtm, &self.target, &menu_items(s, pinned, login, crate::services::recorder::installed(), locale));
        self.item.setMenu(Some(&self.menu));
    }
}

fn build(mtm: MainThreadMarker, target: &MenuTarget, items: &[MenuItem]) -> Retained<NSMenu> {
    let mut cmds = Vec::new();
    let menu = build_into(mtm, target, items, &mut cmds);
    CMDS.with(|c| *c.borrow_mut() = cmds);
    menu
}

fn build_into(mtm: MainThreadMarker, target: &MenuTarget, items: &[MenuItem], cmds: &mut Vec<MenuCmd>) -> Retained<NSMenu> {
    let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(""));
    menu.setAutoenablesItems(false);
    for it in items {
        match it {
            MenuItem::Item { label, cmd, checked, key } => {
                let mi = unsafe {
                    NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &NSString::from_str(label), Some(sel!(pick:)), &NSString::from_str(key))
                };
                let t: &AnyObject = target.as_ref();
                unsafe { mi.setTarget(Some(t)) };
                mi.setTag(cmds.len() as isize);
                mi.setState(if *checked { NSControlStateValueOn } else { NSControlStateValueOff });
                cmds.push(*cmd);
                menu.addItem(&mi);
            }
            MenuItem::Sub { label, items } => {
                let sub = build_into(mtm, target, items, cmds);
                let mi = unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &NSString::from_str(label), None, &NSString::from_str("")) };
                mi.setSubmenu(Some(&sub));
                menu.addItem(&mi);
            }
            MenuItem::Info { label } => {
                let mi = unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &NSString::from_str(label), None, &NSString::from_str("")) };
                mi.setEnabled(false);
                menu.addItem(&mi);
            }
            MenuItem::Separator => menu.addItem(&NSMenuItem::separatorItem(mtm)),
        }
    }
    menu
}

/// Oyen's mark as a one-colour template image (macOS tints it for light and
/// dark menu bars). Drawn from the mark's own outlines with the small cut's
/// eyes, the size the logo uses at 32 px and below.
fn mark_image(mtm: MainThreadMarker) -> Option<Retained<NSImage>> {
    const PT: f64 = 18.0;
    const SCALE: f32 = 2.0;
    let px = (PT as f32 * SCALE) as usize;
    let bmp = crate::gfx::Bitmap::new(px, px, SCALE)?;
    let ctx: &CGContext = bmp.ctx();
    let parse = |d: &str| poni_core::svgpath::parse(d).ok().map(|segs| crate::gfx::cg_path(&segs));
    let (head, fold, eyes) = (parse(poni_core::oyen::mark::HEAD)?, parse(poni_core::oyen::mark::FOLD)?, parse(poni_core::oyen::mark::EYES_SMALL)?);
    // The mark is 104 units wide, centred on y -11.04 in its own units.
    let s = 16.5 / 104.0;
    CGContext::translate_ctm(Some(ctx), PT / 2.0, PT / 2.0 + 11.04 * s);
    CGContext::scale_ctm(Some(ctx), s, s);
    CGContext::set_rgb_fill_color(Some(ctx), 0.0, 0.0, 0.0, 1.0);
    for p in [&head, &fold] {
        CGContext::begin_path(Some(ctx));
        CGContext::add_path(Some(ctx), Some(p));
        CGContext::fill_path(Some(ctx));
    }
    CGContext::set_blend_mode(Some(ctx), CGBlendMode::Clear);
    CGContext::begin_path(Some(ctx));
    CGContext::add_path(Some(ctx), Some(&eyes));
    CGContext::eo_fill_path(Some(ctx));
    let cg = bmp.image()?;
    let img = NSImage::initWithCGImage_size(NSImage::alloc(), &cg, NSSize::new(PT as CGFloat, PT as CGFloat));
    img.setTemplate(true);
    let _ = mtm;
    Some(img)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_label(items: &[MenuItem], target: MenuCmd) -> Option<&str> {
        for item in items {
            match item {
                MenuItem::Item { label, cmd, .. } if *cmd == target => return Some(label.as_str()),
                MenuItem::Sub { items, .. } => {
                    if let Some(found) = find_label(items, target) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn find_sub_label(items: &[MenuItem], child_cmd: MenuCmd) -> Option<&str> {
        for item in items {
            if let MenuItem::Sub { label, items } = item {
                if find_label(items, child_cmd).is_some() {
                    return Some(label.as_str());
                }
            }
        }
        None
    }

    #[test]
    fn menu_items_switch_labels_between_en_and_zh_cn() {
        let mut s = Settings::default();
        s.island_x = Some(0.25);
        let en = menu_items(&s, false, Login::Off, true, Locale::En);
        let zh = menu_items(&s, false, Login::Off, true, Locale::ZhCn);

        assert_eq!(find_label(&en, MenuCmd::ShowSettings), Some("Advanced settings…"));
        assert_eq!(find_label(&zh, MenuCmd::ShowSettings), Some("高级设置…"));
        assert_eq!(find_label(&en, MenuCmd::TogglePinned), Some("Keep island open"));
        assert_eq!(find_label(&zh, MenuCmd::TogglePinned), Some("保持灵动岛展开"));
        assert_eq!(find_label(&en, MenuCmd::CentreIsland), Some("Move island to the centre"));
        assert_eq!(find_label(&zh, MenuCmd::CentreIsland), Some("将灵动岛移回居中"));
        assert_eq!(find_label(&en, MenuCmd::RecordScreen), Some("Record this screen"));
        assert_eq!(find_label(&zh, MenuCmd::RecordScreen), Some("录制此屏幕"));
        assert_eq!(find_label(&en, MenuCmd::Quit), Some("Quit Oyenza Studio"));
        assert_eq!(find_label(&zh, MenuCmd::Quit), Some("退出 Oyenza Studio"));

        assert_eq!(find_sub_label(&en, MenuCmd::SetTheme(Theme::Classic)), Some("Theme"));
        assert_eq!(find_sub_label(&zh, MenuCmd::SetTheme(Theme::Classic)), Some("主题"));
        assert_eq!(find_label(&zh, MenuCmd::SetTheme(Theme::Classic)), Some("经典"));
        assert_eq!(find_label(&zh, MenuCmd::SetTheme(Theme::Oyen)), Some("Oyen"));
        assert_eq!(find_label(&zh, MenuCmd::SetTheme(Theme::Glass)), Some("玻璃"));
        assert_eq!(find_label(&zh, MenuCmd::SetTheme(Theme::Pill)), Some("胶囊"));
        assert_eq!(find_label(&zh, MenuCmd::SetTheme(Theme::Diorama)), Some("像素微景"));
        let pron_zh = find_label(&zh, MenuCmd::TogglePronunciation).unwrap();
        assert!(pron_zh.contains("日语注音") && !pron_zh.contains("罗马音"));
    }
}
