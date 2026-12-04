//! The island's window on the Mac: a borderless, non-activating panel above
//! the menu bar, sized once for the largest island and placed at the top
//! centre of a screen (over the camera notch on MacBooks that have one), or
//! where the island was dragged along the top edge. Its
//! view draws the island and forwards input; a display link on the view
//! paces frames to the screen's refresh (120 Hz on ProMotion screens).
//!
//! Everything here runs on the main thread. The panel, view and display link
//! live in a thread-local so the app can redraw without holding itself.

use crate::notch::Notch;
use crate::ui::{ImeEvent, KeyInput};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, ProtocolObject, Sel};
use objc2::{define_class, msg_send, sel, AllocAnyThread, ClassType, MainThreadMarker, MainThreadOnly, Message};
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSBackingStoreType, NSColor, NSDragOperation, NSDraggingContext, NSDraggingInfo, NSDraggingItem, NSDraggingSession,
    NSDraggingSource, NSEvent, NSEventModifierFlags, NSGraphicsContext, NSPanel, NSPasteboardTypeFileURL, NSPasteboardURLReadingFileURLsOnlyKey, NSResponder,
    NSScreen, NSTextInputClient, NSView, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::{
    NSArray, NSAttributedString, NSAttributedStringKey, NSDictionary, NSNotFound, NSNumber, NSObject, NSObjectProtocol, NSPoint, NSRange, NSRangePointer,
    NSRect, NSRunLoop, NSRunLoopCommonModes, NSSize, NSString, NSUInteger, NSURL,
};
use objc2_quartz_core::{CADisplayLink, CAFrameRateRange};
use poni_core::geom::Rect;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};

/// The panel takes the keyboard only while a text field asks for it; any
/// other click leaves the keyboard with the app the person is typing in.
static WANT_KEY: AtomicBool = AtomicBool::new(false);

struct ImeBridgeState {
    /// Whether a text input widget (as opposed to non-text key_focus) is focused.
    ime_enabled: bool,
    /// Current marked text (Preedit) held by AppKit's `NSTextInputClient`.
    marked_text: String,
    /// Selected range inside `marked_text` in UTF-16 code units.
    selected_range: NSRange,
    /// Focused text field's caret rectangle in view coordinates (DIPs, y down).
    caret_rect: Option<Rect>,
    /// True while `interpretKeyEvents:` is actively executing on the stack.
    interpreting: bool,
}

impl Default for ImeBridgeState {
    fn default() -> Self {
        Self {
            ime_enabled: false,
            marked_text: String::new(),
            selected_range: NSRange::new(0, 0),
            caret_rect: None,
            interpreting: false,
        }
    }
}

thread_local! {
    /// The last mouse-down or drag in the view: a drag out of the Shelf
    /// starts from it.
    static LAST_MOUSE: RefCell<Option<Retained<NSEvent>>> = const { RefCell::new(None) };
    /// A notch the smoke test gives the screen (CI's Macs have none), so its
    /// pictures show the island the way a MacBook shows it.
    static FAKE_NOTCH: Cell<Option<Notch>> = const { Cell::new(None) };
    /// Main-thread IME bridge state shared between `IslandView` (`NSTextInputClient`)
    /// and the app's draw/focus loop.
    static IME_STATE: RefCell<ImeBridgeState> = RefCell::new(ImeBridgeState::default());
}

/// Sync IME activation and the focused text field's caret rectangle (in view DIPs, y down)
/// so `NSTextInputClient::firstRectForCharacterRange:` anchors the candidate window at the caret.
pub fn sync_ime(enabled: bool, caret_rect: Option<Rect>) {
    IME_STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.ime_enabled = enabled;
        s.caret_rect = if enabled { caret_rect } else { None };
        if !enabled {
            s.marked_text.clear();
            s.selected_range = NSRange::new(0, 0);
        }
    });
}

/// Clear any active marked text and tell AppKit's input context to dismiss its candidate window.
pub fn discard_marked_text() {
    IME_STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.marked_text.clear();
        s.selected_range = NSRange::new(0, 0);
        s.caret_rect = None;
    });
    if let Some(view) = view() {
        if let Some(ctx) = view.inputContext() {
            ctx.discardMarkedText();
        }
    }
}

/// True while macOS IME composition is active (marked text present or inside `interpretKeyEvents:`).
pub fn is_ime_composing() -> bool {
    IME_STATE.with(|s| {
        let s = s.borrow();
        s.interpreting || !s.marked_text.is_empty()
    })
}

/// Called when `NSWorkspaceDidActivateApplicationNotification` fires (the user
/// switched to another app, or activated our Settings window). Even if IME
/// composition was in progress, force-discard marked text and drop Island text
/// focus so the panel never gets stuck open with stale Preedit.
pub fn on_external_app_activated() {
    if is_ime_composing() || WANT_KEY.load(Ordering::Relaxed) {
        discard_marked_text();
        crate::app::on_resign_key_force();
    }
}

/// Pure focus-resign transition shared by `on_resign_key` and `on_resign_key_force`:
/// - Normal resign (`force == false`) is skipped while IME composition is active
///   so macOS candidate windows do not drop text focus or Preedit prematurely.
/// - Forced resign (`force == true`, e.g. external app activation) unconditionally
///   discards marked text, clears `input` focus/Preedit, and drops `text_focus`.
/// Returns `true` when focus was cleared and the caller should schedule collapse/redraw.
pub(crate) fn apply_focus_resign(text_focus: &mut bool, input: &mut crate::ui::Input, force: bool) -> bool {
    if !force && is_ime_composing() {
        return false;
    }
    if force {
        discard_marked_text();
    }
    if *text_focus || !input.preedit.is_empty() {
        *text_focus = false;
        input.clear_focus();
        sync_ime(false, None);
        true
    } else {
        false
    }
}

fn extract_objc_string(obj: &AnyObject) -> String {
    if let Some(s) = obj.downcast_ref::<NSString>() {
        s.to_string()
    } else if let Some(attr) = obj.downcast_ref::<NSAttributedString>() {
        attr.string().to_string()
    } else {
        String::new()
    }
}

fn utf16_range_to_char_range(text: &str, location: usize, length: usize) -> Option<(usize, usize)> {
    if location == NSNotFound as usize {
        return None;
    }
    let end_u16 = location.saturating_add(length);
    let mut u16_pos = 0usize;
    let mut char_start = None;
    let mut char_end = None;
    let mut char_count = 0usize;
    for (idx, ch) in text.chars().enumerate() {
        if char_start.is_none() && u16_pos >= location {
            char_start = Some(idx);
        }
        if char_end.is_none() && u16_pos >= end_u16 {
            char_end = Some(idx);
        }
        u16_pos += ch.len_utf16();
        char_count = idx + 1;
    }
    let start = char_start.unwrap_or(char_count);
    let end = char_end.unwrap_or(char_count);
    Some((start, end.saturating_sub(start)))
}

fn selector_to_key_input(selector: Sel) -> Option<KeyInput> {
    if selector == sel!(insertNewline:) || selector == sel!(insertNewlineIgnoringFieldEditor:) {
        Some(KeyInput::Enter)
    } else if selector == sel!(deleteBackward:) || selector == sel!(deleteBackwardByDecomposingPreviousCharacter:) {
        Some(KeyInput::Backspace)
    } else if selector == sel!(deleteForward:) {
        Some(KeyInput::Delete)
    } else if selector == sel!(moveLeft:) {
        Some(KeyInput::Left)
    } else if selector == sel!(moveRight:) {
        Some(KeyInput::Right)
    } else if selector == sel!(moveUp:) {
        Some(KeyInput::Up)
    } else if selector == sel!(moveDown:) {
        Some(KeyInput::Down)
    } else if selector == sel!(moveToBeginningOfLine:)
        || selector == sel!(moveToBeginningOfDocument:)
        || selector == sel!(scrollToBeginningOfDocument:)
    {
        Some(KeyInput::Home)
    } else if selector == sel!(moveToEndOfLine:)
        || selector == sel!(moveToEndOfDocument:)
        || selector == sel!(scrollToEndOfDocument:)
    {
        Some(KeyInput::End)
    } else if selector == sel!(cancelOperation:) {
        Some(KeyInput::Escape)
    } else {
        None
    }
}

/// File paths a drag carries (empty when it carries none).
fn dragged_paths(info: &ProtocolObject<dyn NSDraggingInfo>) -> Vec<String> {
    let pb = info.draggingPasteboard();
    let class: &AnyClass = NSURL::class();
    let classes = NSArray::from_slice(&[class]);
    let yes = NSNumber::numberWithBool(true);
    let opts = NSDictionary::from_slices(&[unsafe { NSPasteboardURLReadingFileURLsOnlyKey }], &[yes.as_ref() as &AnyObject]);
    let objs = unsafe { pb.readObjectsForClasses_options(&classes, Some(&opts)) };
    objs.map(|a| a.iter().filter_map(|o| o.downcast::<NSURL>().ok()).filter_map(|u| u.path()).map(|p| p.to_string()).collect()).unwrap_or_default()
}

/// Above the menu bar (24) and its status items, below pop-up menus (101).
const ISLAND_LEVEL: isize = 24 + 3;

/// What the island knows about the screen it sits on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenInfo {
    /// The screen's frame in AppKit's global coordinates (points, y up).
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub scale: f32,
    /// The camera notch, when the screen has one.
    pub notch: Option<Notch>,
    /// The notch's centre (or the screen's), from the screen's left edge.
    pub cx: f64,
}

/// The screen with a notch if there is one (the MacBook's own), else the
/// screen holding the menu bar.
pub fn pick_screen(mtm: MainThreadMarker) -> Option<ScreenInfo> {
    let screens = NSScreen::screens(mtm);
    let mut best: Option<ScreenInfo> = None;
    for s in screens.iter() {
        let info = screen_info(&s);
        if info.notch.is_some() {
            return Some(info);
        }
        if best.is_none() {
            best = Some(info);
        }
    }
    let fake = FAKE_NOTCH.get();
    best.map(|s| ScreenInfo { notch: fake.or(s.notch), ..s })
}

/// Pretend the screen has a notch (the smoke test), or stop pretending.
pub fn fake_notch(n: Option<Notch>) {
    FAKE_NOTCH.set(n);
}

/// The smoke test is pretending a notch.
pub fn faking_notch() -> bool {
    FAKE_NOTCH.get().is_some()
}

fn screen_info(s: &NSScreen) -> ScreenInfo {
    let f = s.frame();
    let inset = s.safeAreaInsets().top;
    let (l, r) = (s.auxiliaryTopLeftArea(), s.auxiliaryTopRightArea());
    let notch_w = f.size.width - l.size.width - r.size.width;
    let notch = (inset > 0.0 && notch_w > 40.0 && notch_w < f.size.width / 2.0).then(|| Notch { w: notch_w as f32, h: inset as f32 });
    let cx = if notch.is_some() { l.size.width + notch_w / 2.0 } else { f.size.width / 2.0 };
    ScreenInfo { x: f.origin.x, y: f.origin.y, w: f.size.width, h: f.size.height, scale: s.backingScaleFactor() as f32, notch, cx }
}

// ---------------------------------------------------------------- classes

define_class!(
    /// The island's window: never activates the app, but can take the keyboard
    /// while a text field is focused.
    #[unsafe(super(NSPanel, NSWindow, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PoniIslandPanel"]
    pub struct IslandPanel;

    unsafe impl NSObjectProtocol for IslandPanel {}

    impl IslandPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            WANT_KEY.load(Ordering::Relaxed)
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main(&self) -> bool {
            false
        }

        #[unsafe(method(resignKeyWindow))]
        fn resign_key(&self) {
            unsafe {
                let _: () = msg_send![super(self), resignKeyWindow];
            }
            // NonactivatingPanel focus protection: macOS IME candidate windows can
            // transiently trigger resignKeyWindow while composing. Preserve text
            // focus and Preedit while marked text or key interpretation is active.
            if is_ime_composing() {
                return;
            }
            crate::app::on_resign_key();
        }
    }
);

/// Input the view forwards to the app.
#[derive(Clone, Debug)]
pub enum ViewInput {
    Down { x: f32, y: f32, double: bool },
    Up { x: f32, y: f32 },
    RightUp { x: f32, y: f32 },
    Wheel { notches: f32 },
    Key { code: u16, text: String, command: bool },
    /// Discrete command key forwarded from `NSTextInputClient::doCommandBySelector:`.
    KeyCmd(KeyInput),
    /// Native macOS IME event from `NSTextInputClient`.
    Ime(ImeEvent),
}

define_class!(
    /// Draws the island (y down, like the Windows canvas) and forwards input.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PoniIslandView"]
    pub struct IslandView;

    unsafe impl NSObjectProtocol for IslandView {}

    impl IslandView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(isOpaque))]
        fn is_opaque(&self) -> bool {
            false
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, dirty: NSRect) {
            if let Some(ctx) = NSGraphicsContext::currentContext() {
                let cg = ctx.CGContext();
                let r = Rect::new(dirty.origin.x as f32, dirty.origin.y as f32, dirty.size.width as f32, dirty.size.height as f32);
                crate::app::draw_into(&cg, r);
            }
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            LAST_MOUSE.with(|m| *m.borrow_mut() = Some(event.retain()));
            let p = self.local(event);
            crate::app::view_input(ViewInput::Down { x: p.0, y: p.1, double: event.clickCount() >= 2 }, Some(event));
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            LAST_MOUSE.with(|m| *m.borrow_mut() = Some(event.retain()));
            crate::app::pointer_moved();
            // A Shelf item dragged far enough asked to leave the island.
            crate::app::start_pending_drag();
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            let p = self.local(event);
            crate::app::view_input(ViewInput::Up { x: p.0, y: p.1 }, Some(event));
        }

        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, _event: &NSEvent) {}

        #[unsafe(method(rightMouseUp:))]
        fn right_mouse_up(&self, event: &NSEvent) {
            let p = self.local(event);
            crate::app::view_input(ViewInput::RightUp { x: p.0, y: p.1 }, Some(event));
        }

        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, event: &NSEvent) {
            // Windows counts wheel notches; a trackpad's points become fractions of one.
            let dy = event.scrollingDeltaY() as f32;
            let notches = if event.hasPreciseScrollingDeltas() { dy / 24.0 } else { dy };
            if notches != 0.0 {
                crate::app::view_input(ViewInput::Wheel { notches }, Some(event));
            }
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let command = event.modifierFlags().contains(NSEventModifierFlags::Command);
            let (ime_enabled, has_marked) = IME_STATE.with(|s| {
                let s = s.borrow();
                (s.ime_enabled, !s.marked_text.is_empty())
            });
            if ime_enabled && !(command && !has_marked) {
                IME_STATE.with(|s| s.borrow_mut().interpreting = true);
                self.interpretKeyEvents(&NSArray::from_slice(&[event]));
                IME_STATE.with(|s| s.borrow_mut().interpreting = false);
                return;
            }
            let text = event.characters().map(|s| s.to_string()).unwrap_or_default();
            crate::app::view_input(ViewInput::Key { code: event.keyCode(), text, command }, Some(event));
        }

        /// The display link's tick.
        #[unsafe(method(step:))]
        fn step(&self, link: &CADisplayLink) {
            crate::app::on_frame_tick(link.timestamp(), link.targetTimestamp());
        }

        // Files dragged onto the island go to the Shelf.
        #[unsafe(method(draggingEntered:))]
        fn dragging_entered(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            if crate::dragdrop::is_dragging_out() || dragged_paths(sender).is_empty() {
                return NSDragOperation::None;
            }
            crate::app::post(crate::events::AppEvent::DragHover(true));
            NSDragOperation::Copy
        }

        #[unsafe(method(draggingUpdated:))]
        fn dragging_updated(&self, _sender: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            crate::app::pointer_moved();
            if crate::dragdrop::is_dragging_out() {
                NSDragOperation::None
            } else {
                NSDragOperation::Copy
            }
        }

        #[unsafe(method(draggingExited:))]
        fn dragging_exited(&self, _sender: Option<&ProtocolObject<dyn NSDraggingInfo>>) {
            crate::app::post(crate::events::AppEvent::DragHover(false));
        }

        #[unsafe(method(prepareForDragOperation:))]
        fn prepare_for_drag(&self, _sender: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
            true
        }

        #[unsafe(method(performDragOperation:))]
        fn perform_drag(&self, sender: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
            let paths = dragged_paths(sender);
            let any = !paths.is_empty();
            if any {
                crate::app::post(crate::events::AppEvent::ShelfAdd(paths));
            }
            any
        }
    }

    // Shelf items dragged out of the island.
    unsafe impl NSDraggingSource for IslandView {
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        fn source_operations(&self, _session: &NSDraggingSession, _context: NSDraggingContext) -> NSDragOperation {
            NSDragOperation::Copy
        }

        #[unsafe(method(draggingSession:endedAtPoint:operation:))]
        fn drag_ended(&self, _session: &NSDraggingSession, _point: NSPoint, _op: NSDragOperation) {
            crate::dragdrop::set_dragging_out(false);
            crate::app::pointer_moved();
        }
    }

    // Native macOS IME (Chinese/CJK/dead-key) text input protocol.
    unsafe impl NSTextInputClient for IslandView {
        #[unsafe(method(insertText:replacementRange:))]
        unsafe fn insert_text(&self, string: &AnyObject, _replacement_range: NSRange) {
            let text = extract_objc_string(string);
            IME_STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.marked_text.clear();
                s.selected_range = NSRange::new(0, 0);
            });
            crate::app::view_input(ViewInput::Ime(ImeEvent::Commit(text)), None);
        }

        #[unsafe(method(doCommandBySelector:))]
        unsafe fn do_command_by_selector(&self, selector: Sel) {
            if let Some(k) = selector_to_key_input(selector) {
                crate::app::view_input(ViewInput::KeyCmd(k), None);
            }
        }

        #[unsafe(method(setMarkedText:selectedRange:replacementRange:))]
        unsafe fn set_marked_text(&self, string: &AnyObject, selected_range: NSRange, _replacement_range: NSRange) {
            let text = extract_objc_string(string);
            IME_STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.marked_text = text.clone();
                s.selected_range = selected_range;
            });
            let ev = if text.is_empty() {
                ImeEvent::ClearPreedit
            } else {
                let sel = utf16_range_to_char_range(&text, selected_range.location, selected_range.length);
                ImeEvent::SetPreedit { text, selected_range: sel }
            };
            crate::app::view_input(ViewInput::Ime(ev), None);
        }

        #[unsafe(method(unmarkText))]
        fn unmark_text(&self) {
            IME_STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.marked_text.clear();
                s.selected_range = NSRange::new(0, 0);
            });
            crate::app::view_input(ViewInput::Ime(ImeEvent::ClearPreedit), None);
        }

        #[unsafe(method(selectedRange))]
        fn selected_range(&self) -> NSRange {
            IME_STATE.with(|s| {
                let s = s.borrow();
                if s.marked_text.is_empty() {
                    NSRange::new(0, 0)
                } else {
                    s.selected_range
                }
            })
        }

        #[unsafe(method(markedRange))]
        fn marked_range(&self) -> NSRange {
            IME_STATE.with(|s| {
                let s = s.borrow();
                if s.marked_text.is_empty() {
                    NSRange::new(NSNotFound as usize, 0)
                } else {
                    NSRange::new(0, s.marked_text.encode_utf16().count())
                }
            })
        }

        #[unsafe(method(hasMarkedText))]
        fn has_marked_text(&self) -> bool {
            IME_STATE.with(|s| !s.borrow().marked_text.is_empty())
        }

        #[unsafe(method_id(attributedSubstringForProposedRange:actualRange:))]
        unsafe fn attributed_substring(&self, _range: NSRange, _actual_range: NSRangePointer) -> Option<Retained<NSAttributedString>> {
            None
        }

        #[unsafe(method_id(validAttributesForMarkedText))]
        fn valid_attributes_for_marked_text(&self) -> Retained<NSArray<NSAttributedStringKey>> {
            NSArray::new()
        }

        #[unsafe(method(firstRectForCharacterRange:actualRange:))]
        unsafe fn first_rect_for_character_range(&self, range: NSRange, actual_range: NSRangePointer) -> NSRect {
            if !actual_range.is_null() {
                unsafe { *actual_range = range };
            }
            let local_rect = IME_STATE.with(|s| {
                if let Some(r) = s.borrow().caret_rect {
                    NSRect::new(NSPoint::new(r.x as f64, r.y as f64), NSSize::new(r.w.max(1.0) as f64, r.h.max(16.0) as f64))
                } else {
                    let b = self.bounds();
                    NSRect::new(NSPoint::new(b.size.width / 2.0, 24.0), NSSize::new(1.0, 16.0))
                }
            });
            let win_rect = self.convertRect_toView(local_rect, None);
            self.window().map(|w| w.convertRectToScreen(win_rect)).unwrap_or(win_rect)
        }

        #[unsafe(method(characterIndexForPoint:))]
        fn character_index_for_point(&self, _point: NSPoint) -> NSUInteger {
            NSNotFound as usize
        }
    }
);

impl IslandView {
    /// An event's position in the view (DIPs, y down).
    fn local(&self, event: &NSEvent) -> (f32, f32) {
        let p = self.convertPoint_fromView(event.locationInWindow(), None);
        (p.x as f32, p.y as f32)
    }
}

// ---------------------------------------------------------------- the window

pub struct IslandWindow {
    pub panel: Retained<IslandPanel>,
    /// The panel's content: the island view, and under it the Glass theme's
    /// glass when it shows (mac/glass.rs).
    pub root: Retained<NSView>,
    pub view: Retained<IslandView>,
    link: Option<Retained<CADisplayLink>>,
    /// Frame-paced fallback timer when the display link isn't available.
    fallback: Option<Retained<objc2_foundation::NSTimer>>,
    pub ignoring: bool,
    /// The panel's frame in global coordinates (points, y up).
    pub frame: NSRect,
}

thread_local! {
    static WINDOW: RefCell<Option<IslandWindow>> = const { RefCell::new(None) };
}

pub fn with_window<R>(f: impl FnOnce(&mut IslandWindow) -> R) -> Option<R> {
    WINDOW.with(|w| w.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

/// Make the panel and its view (hidden until the first frame is drawn).
pub fn create(mtm: MainThreadMarker) {
    let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(400.0, 200.0));
    let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
    let panel: Retained<IslandPanel> = unsafe {
        msg_send![IslandPanel::alloc(mtm), initWithContentRect: rect, styleMask: style, backing: NSBackingStoreType::Buffered, defer: false]
    };
    panel.setLevel(ISLAND_LEVEL);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(false);
    panel.setHidesOnDeactivate(false);
    panel.setMovable(false);
    panel.setAcceptsMouseMovedEvents(true);
    panel.setIgnoresMouseEvents(true);
    unsafe { panel.setReleasedWhenClosed(false) };

    let view: Retained<IslandView> = unsafe { msg_send![IslandView::alloc(mtm), initWithFrame: rect] };
    view.setWantsLayer(true);
    view.registerForDraggedTypes(&NSArray::from_slice(&[unsafe { NSPasteboardTypeFileURL }]));
    view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable);
    let root = NSView::initWithFrame(NSView::alloc(mtm), rect);
    root.setWantsLayer(true);
    root.addSubview(&view);
    panel.setContentView(Some(&root));

    // The display link drives frames at the screen's refresh rate (macOS 14+).
    let has_link: bool = unsafe { msg_send![&*view, respondsToSelector: sel!(displayLinkWithTarget:selector:)] };
    let link = has_link.then(|| {
        let target: &AnyObject = view.as_ref();
        let link = unsafe { view.displayLinkWithTarget_selector(target, sel!(step:)) };
        link.setPreferredFrameRateRange(CAFrameRateRange { minimum: 60.0, maximum: 120.0, preferred: 120.0 });
        unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        link.setPaused(true);
        link
    });
    if link.is_none() {
        pwarn!("no display link on this macOS; frames come from a 60 Hz timer");
    }
    let frame = panel.frame();
    WINDOW.with(|w| *w.borrow_mut() = Some(IslandWindow { panel, root, view, link, fallback: None, ignoring: true, frame }));
}

/// Place the panel: `w`×`h` DIPs hanging from the top of `screen`, its left
/// edge `left` DIPs from the screen's (the app centres it on the notch, or
/// the middle, unless the island was dragged along the top edge).
pub fn place(screen: &ScreenInfo, left: f64, w: f64, h: f64) {
    with_window(|win| {
        let x = (screen.x + left).round();
        let y = screen.y + screen.h - h;
        let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
        win.panel.setFrame_display(frame, false);
        win.frame = frame;
    });
}

pub fn show() {
    with_window(|win| win.panel.orderFrontRegardless());
}

/// Take the island off the screen (a full-screen app is in front and Hide
/// is picked) or put it back. macOS carries a panel that is on every Space
/// onto a full-screen app's Space as it opens, so hiding is the app's job,
/// as on Windows.
pub fn set_shown(shown: bool) {
    with_window(|win| {
        if shown {
            win.panel.orderFrontRegardless();
        } else {
            win.panel.orderOut(None);
        }
    });
}

/// The island is on the screen (not taken off it for a full-screen app).
pub fn is_shown() -> bool {
    with_window(|win| win.panel.isVisible()).unwrap_or(false)
}

/// The screen the island sits on, in the window list's coordinates (points,
/// origin at the top left of the main display, y down).
pub fn screen_rect_top_left() -> Option<NSRect> {
    let mtm = MainThreadMarker::new()?;
    let screens = NSScreen::screens(mtm);
    let primary_h = screens.iter().next().map(|s| s.frame().size.height)?;
    let f = with_window(|win| win.frame)?;
    let centre = NSPoint::new(f.origin.x + f.size.width / 2.0, f.origin.y + f.size.height / 2.0);
    let s = screens.iter().map(|s| s.frame()).find(|r| {
        centre.x >= r.origin.x && centre.x < r.origin.x + r.size.width && centre.y >= r.origin.y && centre.y <= r.origin.y + r.size.height
    })?;
    Some(NSRect::new(NSPoint::new(s.origin.x, primary_h - (s.origin.y + s.size.height)), s.size))
}

/// Let clicks through to the apps below (true) or take them (false).
pub fn set_ignoring(ignore: bool) {
    with_window(|win| {
        if win.ignoring != ignore {
            win.ignoring = ignore;
            win.panel.setIgnoresMouseEvents(ignore);
        }
    });
}

/// Keep frames coming (true) or rest (false).
pub fn set_frames(active: bool) {
    let need_fallback = with_window(|win| match &win.link {
        Some(l) => {
            l.setPaused(!active);
            false
        }
        None => {
            if !active {
                if let Some(t) = win.fallback.take() {
                    t.invalidate();
                }
                false
            } else {
                win.fallback.is_none()
            }
        }
    })
    .unwrap_or(false);
    if need_fallback {
        let block = block2::RcBlock::new(|_t: std::ptr::NonNull<objc2_foundation::NSTimer>| {
            let now = crate::clock::mono();
            crate::app::on_frame_tick(now, now + 1.0 / 60.0);
        });
        let timer = unsafe { objc2_foundation::NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.0 / 60.0, true, &block) };
        with_window(|win| win.fallback = Some(timer));
    }
}

/// Redraw the part of the view that changed (DIPs), right now.
pub fn redraw(dirty: Rect) {
    let view = with_window(|win| win.view.clone());
    if let Some(view) = view {
        let r = NSRect::new(NSPoint::new(dirty.x as f64, dirty.y as f64), NSSize::new(dirty.w as f64, dirty.h as f64));
        view.setNeedsDisplayInRect(r);
        view.displayIfNeeded();
    }
}

/// The pointer in the view's coordinates (DIPs, y down from the panel's top).
pub fn pointer() -> Option<(f32, f32)> {
    let p = NSEvent::mouseLocation();
    with_window(|win| {
        let f = win.frame;
        ((p.x - f.origin.x) as f32, (f.origin.y + f.size.height - p.y) as f32)
    })
}

/// Take the keyboard (a text field got focus) without activating the app.
pub fn take_keyboard() {
    WANT_KEY.store(true, Ordering::Relaxed);
    with_window(|win| {
        win.panel.makeKeyWindow();
        let _ = win.panel.makeFirstResponder(Some(&win.view));
    });
}

/// Give the keyboard back to the app that had it: ordering the panel out and
/// in again hands key status back to the frontmost app's window.
pub fn release_keyboard() {
    sync_ime(false, None);
    discard_marked_text();
    WANT_KEY.store(false, Ordering::Relaxed);
    with_window(|win| {
        if win.panel.isKeyWindow() {
            win.panel.orderOut(None);
            win.panel.orderFrontRegardless();
        }
    });
}

/// The island view, for menus popped up over it.
pub fn view() -> Option<Retained<IslandView>> {
    with_window(|win| win.view.clone())
}

/// The panel's rectangle in screen points with the origin at the top left of
/// the main display (what `screencapture -R` takes).
pub fn frame_top_left() -> Option<(f64, f64, f64, f64)> {
    let mtm = MainThreadMarker::new()?;
    let primary_h = NSScreen::screens(mtm).iter().next().map(|s| s.frame().size.height)?;
    with_window(|win| {
        let f = win.frame;
        (f.origin.x, primary_h - (f.origin.y + f.size.height), f.size.width, f.size.height)
    })
}

/// The top `h` DIPs of `screen`, in the same coordinates as `frame_top_left`
/// (the smoke run pictures where the island sits along the top edge).
pub fn screen_top_left(screen: &ScreenInfo, h: f64) -> Option<(f64, f64, f64, f64)> {
    let mtm = MainThreadMarker::new()?;
    let primary_h = NSScreen::screens(mtm).iter().next().map(|s| s.frame().size.height)?;
    Some((screen.x, primary_h - (screen.y + screen.h), screen.w, h))
}

/// Start dragging `paths` out of the island, from the press in progress.
/// Returns false when there is no press to start from.
pub fn begin_drag(paths: &[String]) -> bool {
    let (Some(view), Some(event)) = (view(), LAST_MOUSE.with(|m| m.borrow().clone())) else { return false };
    let at = view.convertPoint_fromView(event.locationInWindow(), None);
    let items: Vec<Retained<NSDraggingItem>> = paths
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let url = NSURL::fileURLWithPath(&NSString::from_str(p));
            let item = NSDraggingItem::initWithPasteboardWriter(NSDraggingItem::alloc(), ProtocolObject::from_ref(&*url));
            let icon = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(p));
            let frame = NSRect::new(NSPoint::new(at.x - 24.0 + 6.0 * i as f64, at.y - 24.0 + 6.0 * i as f64), NSSize::new(48.0, 48.0));
            unsafe { item.setDraggingFrame_contents(frame, Some(&icon)) };
            item
        })
        .collect();
    if items.is_empty() {
        return false;
    }
    crate::dragdrop::set_dragging_out(true);
    let _session = view.beginDraggingSessionWithItems_event_source(&NSArray::from_retained_slice(&items), &event, ProtocolObject::from_ref(&*view));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_range_maps_ascii_cjk_and_surrogate_pairs_safely() {
        assert_eq!(utf16_range_to_char_range("nihao", 0, 5), Some((0, 5)));
        assert_eq!(utf16_range_to_char_range("你好", 1, 1), Some((1, 1)));
        assert_eq!(utf16_range_to_char_range("a😀b", 1, 2), Some((1, 1)));
        assert_eq!(utf16_range_to_char_range("a😀b", 3, 1), Some((2, 1)));
        assert_eq!(utf16_range_to_char_range("abc", NSNotFound as usize, 0), None);
    }

    #[test]
    fn appkit_selectors_map_to_expected_key_inputs() {
        assert_eq!(selector_to_key_input(sel!(insertNewline:)), Some(KeyInput::Enter));
        assert_eq!(selector_to_key_input(sel!(deleteBackward:)), Some(KeyInput::Backspace));
        assert_eq!(selector_to_key_input(sel!(deleteForward:)), Some(KeyInput::Delete));
        assert_eq!(selector_to_key_input(sel!(moveLeft:)), Some(KeyInput::Left));
        assert_eq!(selector_to_key_input(sel!(moveRight:)), Some(KeyInput::Right));
        assert_eq!(selector_to_key_input(sel!(moveUp:)), Some(KeyInput::Up));
        assert_eq!(selector_to_key_input(sel!(moveDown:)), Some(KeyInput::Down));
        assert_eq!(selector_to_key_input(sel!(moveToBeginningOfLine:)), Some(KeyInput::Home));
        assert_eq!(selector_to_key_input(sel!(moveToEndOfLine:)), Some(KeyInput::End));
        assert_eq!(selector_to_key_input(sel!(cancelOperation:)), Some(KeyInput::Escape));
        assert_eq!(selector_to_key_input(sel!(noop:)), None);
    }

    #[test]
    fn forced_external_resign_clears_preedit_and_text_focus_while_normal_resign_preserves_composition() {
        // Seed active IME composition + focused text input.
        sync_ime(true, Some(Rect::new(10.0, 20.0, 2.0, 16.0)));
        IME_STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.marked_text = "nihao".into();
            s.selected_range = NSRange::new(0, 5);
        });
        let mut text_focus = true;
        let mut input = crate::ui::Input::default();
        input.focused = Some(crate::ui::wid("tasks.input"));
        input.preedit = crate::ui::PreeditState { text: "nihao".into(), selected_range: Some((0, 5)) };

        // Normal resignKeyWindow while composing (e.g. IME candidate popup) preserves focus & preedit.
        assert!(!apply_focus_resign(&mut text_focus, &mut input, false));
        assert!(text_focus);
        assert!(is_ime_composing());
        assert_eq!(input.preedit.text, "nihao");
        assert!(input.focused.is_some());

        // Forced external resign (user switched to another app mid-composition) clears everything.
        assert!(apply_focus_resign(&mut text_focus, &mut input, true));
        assert!(!text_focus);
        assert!(!is_ime_composing());
        assert!(input.preedit.is_empty());
        assert!(input.focused.is_none());
    }
}
