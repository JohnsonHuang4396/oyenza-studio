//! Immediate-mode widgets on top of [`Canvas`].
//!
//! Pages call `ui.button(id, rect)` etc. while drawing; every interactive
//! region is recorded as a [`Hit`]. Mouse presses/releases from the window are
//! resolved against the previous frame's hits, so a click shows up as
//! `clicked == true` on the next frame (the app always repaints after input).

use crate::gfx::{Align, Canvas, TextStyle, Weight};
use crate::icons::Icon;
use poni_core::geom::{palette, Color, Point, Rect};

pub type WidgetId = u64;

/// Stable widget id from a string (FNV-1a).
pub fn wid(s: &str) -> WidgetId {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Widget id for the `n`-th item of a list.
pub fn wid_n(s: &str, n: u64) -> WidgetId {
    wid(s) ^ n.wrapping_mul(0x9E3779B97F4A7C15)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyInput {
    Char(char),
    Backspace,
    Delete,
    Enter,
    Escape,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    /// Ctrl+V (paste from clipboard; the app supplies the text as chars).
    SelectAll,
}

/// Uncommitted IME composition text (**Preedit**) rendered inline with an underline.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PreeditState {
    pub text: String,
    /// Selected range inside `text` in Unicode `char` indices `(start, len)`.
    /// When `None`, the caret sits at the end of `text`.
    pub selected_range: Option<(usize, usize)>,
}

impl PreeditState {
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.selected_range = None;
    }

    /// Caret offset in Unicode `char`s within `self.text`.
    pub fn caret_offset(&self) -> usize {
        let len = self.text.chars().count();
        match self.selected_range {
            Some((start, sel_len)) => start.saturating_add(sel_len).min(len),
            None => len,
        }
    }
}

/// Pure-Rust IME event stream delivered from macOS `NSTextInputClient` (or tests).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImeEvent {
    /// Update inline Preedit composition text without committing to the buffer.
    SetPreedit { text: String, selected_range: Option<(usize, usize)> },
    /// Commit finalized text at the current caret and clear any active Preedit.
    Commit(String),
    /// Cancel active Preedit without modifying committed text or blurring the field.
    ClearPreedit,
}

/// Display pieces for a single-line text field with optional inline Preedit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposedText {
    /// Full rendered text: `before + preedit + after`.
    pub full: String,
    /// Committed text before the caret (for measuring Preedit underline start).
    pub before: String,
    /// `before + preedit` (for measuring Preedit underline end).
    pub before_and_preedit: String,
    /// `before + preedit[..caret_offset]` (for measuring caret x position).
    pub caret_prefix: String,
    /// Whether an active inline Preedit segment needs an underline.
    pub has_preedit: bool,
}

/// Splice active inline Preedit into `buf` at `caret` (in Unicode `char`s).
pub fn compose_display_text(buf: &str, caret: usize, preedit: &PreeditState) -> ComposedText {
    let chars: Vec<char> = buf.chars().collect();
    let caret = caret.min(chars.len());
    let before: String = chars[..caret].iter().collect();
    let after: String = chars[caret..].iter().collect();
    if preedit.is_empty() {
        ComposedText {
            full: buf.to_string(),
            caret_prefix: before.clone(),
            before_and_preedit: before.clone(),
            before,
            has_preedit: false,
        }
    } else {
        let mut before_and_preedit = String::with_capacity(before.len() + preedit.text.len());
        before_and_preedit.push_str(&before);
        before_and_preedit.push_str(&preedit.text);

        let mut full = String::with_capacity(before_and_preedit.len() + after.len());
        full.push_str(&before_and_preedit);
        full.push_str(&after);

        let caret_off = preedit.caret_offset();
        let preedit_prefix: String = preedit.text.chars().take(caret_off).collect();
        let mut caret_prefix = String::with_capacity(before.len() + preedit_prefix.len());
        caret_prefix.push_str(&before);
        caret_prefix.push_str(&preedit_prefix);

        ComposedText { full, before, before_and_preedit, caret_prefix, has_preedit: true }
    }
}

/// Apply queued IME and keyboard events to `buf`, updating `input.caret` and `input.preedit`.
pub fn apply_text_input(input: &mut Input, buf: &mut String, max_chars: usize) -> TextInputResp {
    let mut out = TextInputResp { focused: true, ..Default::default() };
    let ime_events = std::mem::take(&mut input.ime);
    let keys = std::mem::take(&mut input.keys);
    let mut chars: Vec<char> = buf.chars().collect();
    let mut caret = input.caret.min(chars.len());
    let mut cleared_preedit_this_frame = false;

    for ev in ime_events {
        match ev {
            ImeEvent::SetPreedit { text, selected_range } => {
                if text.is_empty() {
                    if !input.preedit.is_empty() {
                        input.preedit.clear();
                        cleared_preedit_this_frame = true;
                    }
                } else {
                    input.preedit.text = text;
                    input.preedit.selected_range = selected_range;
                }
            }
            ImeEvent::Commit(text) => {
                input.preedit.clear();
                for c in text.chars().filter(|c| !c.is_control()) {
                    if chars.len() < max_chars {
                        chars.insert(caret, c);
                        caret += 1;
                        out.changed = true;
                    } else {
                        break;
                    }
                }
            }
            ImeEvent::ClearPreedit => {
                if !input.preedit.is_empty() {
                    input.preedit.clear();
                    cleared_preedit_this_frame = true;
                }
            }
        }
    }

    for k in keys {
        if !input.preedit.is_empty() {
            // While IME Preedit is active, editing/navigation/Enter keys are
            // consumed by composition and must not submit or mutate committed text.
            if k == KeyInput::Escape {
                input.preedit.clear();
                cleared_preedit_this_frame = true;
            }
            continue;
        }
        match k {
            KeyInput::Char(c) if !c.is_control() => {
                if chars.len() < max_chars {
                    chars.insert(caret, c);
                    caret += 1;
                    out.changed = true;
                }
            }
            KeyInput::Backspace if caret > 0 => {
                caret -= 1;
                chars.remove(caret);
                out.changed = true;
            }
            KeyInput::Delete if caret < chars.len() => {
                chars.remove(caret);
                out.changed = true;
            }
            KeyInput::Left => caret = caret.saturating_sub(1),
            KeyInput::Right => caret = (caret + 1).min(chars.len()),
            KeyInput::Home => caret = 0,
            KeyInput::End | KeyInput::SelectAll => caret = chars.len(),
            KeyInput::Enter => out.submitted = true,
            KeyInput::Escape if !cleared_preedit_this_frame => {
                out.cancelled = true;
            }
            _ => {}
        }
    }

    *buf = chars.into_iter().collect();
    input.caret = caret;
    if out.cancelled {
        input.clear_focus();
        out.focused = false;
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorKind {
    Arrow,
    Hand,
    Text,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub id: WidgetId,
    pub rect: Rect,
    pub cursor: CursorKind,
}

/// Input state owned by the app and shared with widgets.
#[derive(Debug, Default)]
pub struct Input {
    /// Cursor position in canvas DIPs (None when outside the island).
    pub mouse: Option<Point>,
    /// Left button is held.
    pub down: bool,
    /// Widget under the cursor when the button went down.
    pub pressed_id: Option<WidgetId>,
    /// The left button went down since the last frame (valid for one frame).
    pub just_pressed: bool,
    pub press_pos: Option<Point>,
    /// Click resolved on mouse-up (valid for exactly one frame).
    pub clicked: Option<(WidgetId, MouseButton)>,
    /// Widget that was held when the left button came up, and where it came
    /// up, even off the widget (a slider drag; valid for exactly one frame).
    pub released: Option<(WidgetId, Point)>,
    /// Mouse-wheel notches this frame (+ = away from user).
    pub wheel: f32,
    /// Keys typed while a text field has focus.
    pub keys: Vec<KeyInput>,
    /// IME events delivered while a text field has focus.
    pub ime: Vec<ImeEvent>,
    /// Active uncommitted IME Preedit for the focused text field.
    pub preedit: PreeditState,
    /// Widget that owns keyboard focus.
    pub focused: Option<WidgetId>,
    /// Whether the focused widget is a text input (enables macOS IME composition).
    pub ime_enabled: bool,
    /// Caret position (chars) inside the focused field.
    pub caret: usize,
    /// Focused text field's caret rectangle in view DIPs (y down), used by
    /// macOS `firstRectForCharacterRange:` to anchor the IME candidate window.
    pub caret_rect: Option<Rect>,
}

impl Input {
    /// Called after each frame: one-shot inputs are consumed.
    pub fn end_frame(&mut self) {
        self.clicked = None;
        self.released = None;
        self.just_pressed = false;
        self.wheel = 0.0;
        self.keys.clear();
        self.ime.clear();
    }

    /// Clear keyboard focus and any residual IME Preedit state.
    pub fn clear_focus(&mut self) {
        self.focused = None;
        self.ime_enabled = false;
        self.preedit.clear();
        self.ime.clear();
        self.caret_rect = None;
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Resp {
    pub hovered: bool,
    /// Held down on this widget.
    pub pressed: bool,
    pub clicked: bool,
    pub rclicked: bool,
    /// While pressed: distance moved since the press (DIPs).
    pub drag: Option<(f32, f32)>,
}

/// What a seekable [`Ui::progress_bar`] did this frame (fractions 0..=1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Scrub {
    /// Held down: where the pointer is along the bar.
    pub held: Option<f32>,
    /// Let go: where to seek.
    pub released: Option<f32>,
    /// The press on the bar began this frame.
    pub began: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TextInputResp {
    pub focused: bool,
    pub submitted: bool,
    pub cancelled: bool,
    pub changed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum InputLook {
    Box,
    Row { accent: Color, icon: Option<Icon> },
}

/// The button system: two heights and three looks.
pub const PILL_SMALL: f32 = 28.0;
pub const PILL_REGULAR: f32 = 34.0;
/// Gap between neighbouring capsules.
pub const PILL_GAP: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PillStyle {
    /// Secondary utility (Clear, Undo, …): neutral fill, dim label that brightens on hover.
    Utility,
    /// A page action: neutral fill, full-white label.
    Neutral,
    /// The page's one primary action: accent at 0.20 fill, accent label.
    Primary(Color),
    /// A utility capsule whose label is in an accent colour (e.g. "Undo").
    UtilityAccent(Color),
}

pub struct Ui<'a, 'g> {
    pub c: &'a mut Canvas<'g>,
    pub input: &'a mut Input,
    pub hits: &'a mut Vec<Hit>,
    /// Monotonic seconds.
    pub now: f64,
    repaint: bool,
    animating: bool,
    live: bool,
    wants_focus: Option<bool>,
}

impl<'a, 'g> Ui<'a, 'g> {
    pub fn new(c: &'a mut Canvas<'g>, input: &'a mut Input, hits: &'a mut Vec<Hit>, now: f64) -> Self {
        Self { c, input, hits, now, repaint: false, animating: false, live: false, wants_focus: None }
    }

    /// Ask for one more frame (e.g. after a state change).
    pub fn request_repaint(&mut self) {
        self.repaint = true;
    }

    /// Ask for continuous frames while something moves (e.g. a lyric scroll).
    pub fn request_anim(&mut self) {
        self.animating = true;
    }

    /// Ask for slow ambient frames (~30 fps) while something drifts steadily,
    /// e.g. a progress bar while music plays. Paused when the screen is off.
    pub fn request_live(&mut self) {
        self.live = true;
    }

    pub fn live_requested(&self) -> bool {
        self.live
    }

    pub fn repaint_requested(&self) -> bool {
        self.repaint
    }

    pub fn anim_requested(&self) -> bool {
        self.animating
    }

    /// `Some(true)` = a text field wants keyboard focus, `Some(false)` = release it.
    pub fn focus_request(&self) -> Option<bool> {
        self.wants_focus
    }

    pub fn hovered(&self, r: Rect) -> bool {
        self.input.mouse.is_some_and(|m| r.contains(m))
    }

    /// Register an interactive region and get its state.
    pub fn interact(&mut self, id: WidgetId, r: Rect, cursor: CursorKind) -> Resp {
        self.hits.push(Hit { id, rect: r, cursor });
        let hovered = self.hovered(r);
        let pressed = self.input.down && self.input.pressed_id == Some(id);
        let clicked = self.input.clicked == Some((id, MouseButton::Left));
        let rclicked = self.input.clicked == Some((id, MouseButton::Right));
        if clicked || rclicked {
            self.repaint = true;
        }
        let drag = if pressed {
            match (self.input.press_pos, self.input.mouse) {
                (Some(a), Some(b)) => Some((b.x - a.x, b.y - a.y)),
                _ => None,
            }
        } else {
            None
        };
        Resp { hovered, pressed, clicked, rclicked, drag }
    }

    /// Invisible clickable area.
    pub fn button(&mut self, id: WidgetId, r: Rect) -> Resp {
        self.interact(id, r, CursorKind::Hand)
    }

    /// Round icon button with hover/pressed background.
    pub fn icon_button(&mut self, id: WidgetId, r: Rect, icon: Icon, color: Color, icon_size: f32) -> Resp {
        let resp = self.button(id, r);
        let bg = if resp.pressed {
            palette::SURFACE_PRESSED
        } else if resp.hovered {
            palette::SURFACE_HOVER
        } else {
            Color::white(0.0)
        };
        if bg.a > 0.0 {
            self.c.fill_rrect(r, r.h.min(r.w) / 2.0, bg);
        }
        let ir = Rect::from_center(r.center(), icon_size, icon_size);
        let col = if resp.pressed { color.mul_alpha(0.8) } else { color };
        self.c.icon(icon, ir, col);
        resp
    }

    /// Filled capsule button with an optional leading icon.
    pub fn pill_button(&mut self, id: WidgetId, r: Rect, label: &str, icon: Option<Icon>, fill: Color, text: Color) -> Resp {
        let resp = self.button(id, r);
        let f = if resp.pressed {
            Color::lerp(fill, Color::white(1.0), 0.18)
        } else if resp.hovered {
            Color::lerp(fill, Color::white(1.0), 0.1)
        } else {
            fill
        };
        self.c.fill_rrect(r, r.h / 2.0, f);
        let st = TextStyle::new(12.5).weight(Weight::Semibold).color(text).center();
        match icon {
            Some(i) => {
                let (tw, _) = self.c.measure(label, &st, r.w);
                let total = 14.0 + if label.is_empty() { 0.0 } else { 5.0 + tw };
                let x = r.x + (r.w - total) / 2.0;
                self.c.icon(i, Rect::new(x, r.center().y - 7.0, 14.0, 14.0), text);
                if !label.is_empty() {
                    self.c.text(label, Rect::new(x + 19.0, r.y, tw + 2.0, r.h), &st.align(Align::Left));
                }
            }
            None => self.c.text(label, r, &st),
        }
        resp
    }

    /// Width a [`Ui::pill`] needs for `label` (and an optional icon).
    pub fn pill_width(&mut self, label: &str, icon: bool, small: bool) -> f32 {
        let (size, isz, pad) = if small { (crate::gfx::ts::FOOTNOTE, 13.0, 12.0) } else { (crate::gfx::ts::BODY, 14.0, 16.0) };
        let tw = if label.is_empty() { 0.0 } else { self.c.measure(label, &TextStyle::new(size).weight(Weight::Semibold), 400.0).0 };
        let iw = if icon { isz + if label.is_empty() { 0.0 } else { 6.0 } } else { 0.0 };
        (2.0 * pad + iw + tw).ceil()
    }

    /// A capsule button from the button system. Height decides the size:
    /// `PILL_SMALL` (28) = 12 pt label / 13 icon, `PILL_REGULAR` (34) = 13 / 14.
    pub fn pill(&mut self, id: WidgetId, r: Rect, label: &str, icon: Option<Icon>, style: PillStyle) -> Resp {
        let resp = self.button(id, r);
        let small = r.h <= 30.0;
        let (fill, text) = match style {
            PillStyle::Utility => {
                let f = if resp.pressed { Color::white(0.22) } else if resp.hovered { Color::white(0.15) } else { palette::SURFACE };
                (f, if resp.hovered || resp.pressed { palette::TEXT } else { palette::TEXT_DIM })
            }
            PillStyle::Neutral => {
                let f = if resp.pressed { Color::white(0.22) } else if resp.hovered { Color::white(0.15) } else { palette::SURFACE };
                (f, palette::TEXT)
            }
            PillStyle::Primary(c) => {
                let a = if resp.pressed { 0.36 } else if resp.hovered { 0.28 } else { 0.20 };
                (c.with_alpha(a), c)
            }
            PillStyle::UtilityAccent(c) => {
                let f = if resp.pressed { Color::white(0.22) } else if resp.hovered { Color::white(0.15) } else { palette::SURFACE };
                (f, c)
            }
        };
        self.c.fill_rrect(r, r.h / 2.0, fill);
        let (size, isz) = if small { (crate::gfx::ts::FOOTNOTE, 13.0) } else { (crate::gfx::ts::BODY, 14.0) };
        let st = TextStyle::new(size).weight(Weight::Semibold).color(text);
        let tw = if label.is_empty() { 0.0 } else { self.c.measure(label, &st, r.w).0 };
        let iw = if icon.is_some() { isz + if label.is_empty() { 0.0 } else { 6.0 } } else { 0.0 };
        let x = r.x + (r.w - iw - tw) / 2.0;
        if let Some(i) = icon {
            self.c.icon(i, Rect::new(x, r.center().y - isz / 2.0, isz, isz), text);
        }
        if !label.is_empty() {
            self.c.text(label, Rect::new(x + iw, r.y, tw + 2.0, r.h), &st);
        }
        resp
    }

    /// A widget that takes the keyboard without being a text field (the
    /// Script page's reading view): `clicked` focuses it, Esc lets go.
    /// Returns the keys pressed while it has focus.
    pub fn key_focus(&mut self, id: WidgetId, clicked: bool) -> Vec<KeyInput> {
        if clicked && self.input.focused != Some(id) {
            self.input.clear_focus();
            self.input.focused = Some(id);
            self.input.ime_enabled = false;
            self.wants_focus = Some(true);
        }
        if self.input.focused != Some(id) {
            return Vec::new();
        }
        let keys = std::mem::take(&mut self.input.keys);
        if keys.contains(&KeyInput::Escape) {
            self.input.clear_focus();
            self.wants_focus = Some(false);
        }
        if !keys.is_empty() {
            self.repaint = true;
        }
        keys
    }

    /// Mouse-wheel notches over `r` (consumed so only one widget scrolls).
    pub fn wheel_in(&mut self, r: Rect) -> f32 {
        if self.hovered(r) && self.input.wheel != 0.0 {
            let w = self.input.wheel;
            self.input.wheel = 0.0;
            w
        } else {
            0.0
        }
    }

    /// Single-line text field. Click to focus, Enter submits, Esc cancels.
    pub fn text_input(&mut self, id: WidgetId, r: Rect, buf: &mut String, placeholder: &str, max_chars: usize) -> TextInputResp {
        self.text_input_styled(id, r, buf, placeholder, max_chars, InputLook::Box)
    }

    /// A list-row style field: no box until hovered/focused, a leading icon in
    /// the same column as list checkboxes (centred at x+18, text at x+36), and
    /// an accent focus ring.
    pub fn text_input_row(&mut self, id: WidgetId, r: Rect, buf: &mut String, placeholder: &str, max_chars: usize, accent: Color, icon: Option<Icon>) -> TextInputResp {
        self.text_input_styled(id, r, buf, placeholder, max_chars, InputLook::Row { accent, icon })
    }

    fn text_input_styled(&mut self, id: WidgetId, r: Rect, buf: &mut String, placeholder: &str, max_chars: usize, look: InputLook) -> TextInputResp {
        let resp = self.interact(id, r, CursorKind::Text);
        let mut out = TextInputResp::default();
        if resp.clicked && self.input.focused != Some(id) {
            self.input.clear_focus();
            self.input.focused = Some(id);
            self.input.ime_enabled = true;
            self.input.caret = buf.chars().count();
            self.wants_focus = Some(true);
        }
        let mut focused = self.input.focused == Some(id);
        out.focused = focused;
        if focused {
            self.input.ime_enabled = true;
            let had_ime = !self.input.ime.is_empty();
            out = apply_text_input(self.input, buf, max_chars);
            focused = out.focused;
            if out.cancelled {
                self.wants_focus = Some(false);
            }
            if had_ime || out.changed || out.submitted || out.cancelled {
                self.repaint = true;
            }
        }
        let empty_preedit = PreeditState::default();
        let preedit = if focused { &self.input.preedit } else { &empty_preedit };
        let composed = compose_display_text(buf, self.input.caret, preedit);
        // Draw.
        let inner = match look {
            InputLook::Box => {
                let bg = if focused { Color::white(0.13) } else if resp.hovered { Color::white(0.1) } else { palette::SURFACE };
                self.c.fill_rrect(r, 9.0, bg);
                if focused {
                    self.c.stroke_rrect(r, 9.0, Color::white(0.28), 1.0);
                }
                r.inset(10.0, 0.0)
            }
            InputLook::Row { accent, icon } => {
                if focused || resp.hovered {
                    self.c.fill_rrect(r, 9.0, if focused { Color::white(0.10) } else { palette::SURFACE });
                }
                if focused {
                    self.c.stroke_rrect(r, 9.0, accent, 1.5);
                }
                if let Some(i) = icon {
                    let col = if composed.full.is_empty() { palette::TEXT_FAINT } else { accent };
                    self.c.icon(i, Rect::from_center(Point::new(r.x + 18.0, r.center().y), 16.0, 16.0), col);
                }
                Rect::new(r.x + 36.0, r.y, (r.w - 46.0).max(0.0), r.h)
            }
        };
        let st = TextStyle::new(crate::gfx::ts::BODY);
        if composed.full.is_empty() {
            self.c.text(placeholder, inner, &st.color(palette::TEXT_FAINT));
        } else {
            self.c.text(&composed.full, inner, &st);
        }
        if focused {
            let cy = r.center().y;
            if composed.has_preedit {
                let w_start = if composed.before.is_empty() { 0.0 } else { self.c.measure(&composed.before, &st, 10_000.0).0 };
                let w_end = self.c.measure(&composed.before_and_preedit, &st, 10_000.0).0;
                let x0 = (inner.x + w_start).min(inner.right());
                let x1 = (inner.x + w_end).min(inner.right());
                if x1 > x0 {
                    let uy = cy + 8.0;
                    self.c.line(Point::new(x0, uy), Point::new(x1, uy), Color::white(0.75), 1.25);
                }
            }
            let (w, _) = if composed.caret_prefix.is_empty() { (0.0, 0.0) } else { self.c.measure(&composed.caret_prefix, &st, 10_000.0) };
            let x = (inner.x + w + 0.5).min(inner.right());
            self.c.line(Point::new(x, cy - 8.0), Point::new(x, cy + 8.0), Color::white(0.9), 1.5);
            self.input.caret_rect = Some(Rect::new(x, cy - 8.0, 1.0, 16.0));
        }
        out
    }

    /// Horizontal progress bar. When `seekable` it can be clicked or dragged:
    /// while held it shows (and reports) the fraction under the pointer, and
    /// the release reports where to seek, even if the pointer slid off the bar.
    pub fn progress_bar(&mut self, id: WidgetId, r: Rect, progress: f32, fill: Color, seekable: bool) -> Scrub {
        let hit = Rect::new(r.x, r.y - 6.0, r.w, r.h + 12.0);
        let resp = if seekable { self.button(id, hit) } else { Resp::default() };
        let frac = |x: f32| if r.w > 0.0 { ((x - r.x) / r.w).clamp(0.0, 1.0) } else { 0.0 };
        let held = if resp.pressed { self.input.mouse.map(|m| frac(m.x)) } else { None };
        let began = resp.pressed && self.input.just_pressed;
        let released = self.input.released.filter(|(rid, _)| seekable && *rid == id).map(|(_, p)| frac(p.x));
        let thick = if (resp.hovered || held.is_some()) && seekable { r.h + 2.0 } else { r.h };
        let bar = Rect::new(r.x, r.center().y - thick / 2.0, r.w, thick);
        self.c.fill_rrect(bar, thick / 2.0, palette::TRACK);
        let p = held.or(released).unwrap_or(progress).clamp(0.0, 1.0);
        if p > 0.0 {
            self.c.fill_rrect(Rect::new(bar.x, bar.y, (bar.w * p).max(thick), bar.h), thick / 2.0, fill);
        }
        if released.is_some() {
            self.repaint = true;
        }
        Scrub { held, released, began }
    }

    /// Release keyboard focus (e.g. after submitting).
    /// Gives the text field `id` the keyboard, its caret after `len`
    /// characters: a field that opens on a click elsewhere (the Stocks
    /// page's search) is ready to type in.
    pub fn focus_text(&mut self, id: WidgetId, len: usize) {
        if self.input.focused != Some(id) {
            self.input.clear_focus();
            self.input.focused = Some(id);
            self.input.ime_enabled = true;
            self.input.caret = len;
            self.wants_focus = Some(true);
        }
    }

    pub fn blur(&mut self) {
        if self.input.focused.is_some() {
            self.input.clear_focus();
            self.wants_focus = Some(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn focused_input(id: &str) -> Input {
        let mut input = Input::default();
        input.focused = Some(wid(id));
        input.ime_enabled = true;
        input
    }

    #[test]
    fn ime_pinyin_composition_and_commit_inserts_chinese_text() {
        let mut input = focused_input("tasks.input");
        let mut buf = String::new();

        input.ime.push(ImeEvent::SetPreedit { text: "ni".into(), selected_range: None });
        let r1 = apply_text_input(&mut input, &mut buf, 120);
        assert!(buf.is_empty(), "preedit must not mutate committed buffer");
        assert!(!r1.changed);
        assert_eq!(input.preedit.text, "ni");
        let disp1 = compose_display_text(&buf, input.caret, &input.preedit);
        assert_eq!(disp1.full, "ni");
        assert!(disp1.has_preedit);

        input.ime.push(ImeEvent::SetPreedit { text: "nihao".into(), selected_range: Some((0, 5)) });
        let _ = apply_text_input(&mut input, &mut buf, 120);
        assert!(buf.is_empty());
        assert_eq!(input.preedit.text, "nihao");
        let disp2 = compose_display_text(&buf, input.caret, &input.preedit);
        assert_eq!(disp2.full, "nihao");
        assert_eq!(disp2.caret_prefix, "nihao");

        input.ime.push(ImeEvent::Commit("你好".into()));
        let r3 = apply_text_input(&mut input, &mut buf, 120);
        assert!(r3.changed);
        assert_eq!(buf, "你好");
        assert_eq!(input.caret, 2);
        assert!(input.preedit.is_empty());
    }

    #[test]
    fn ime_clear_preedit_preserves_committed_text_and_focus() {
        let mut input = focused_input("tasks.input");
        let mut buf = "买菜".to_string();
        input.caret = 2;

        input.ime.push(ImeEvent::SetPreedit { text: "zhong".into(), selected_range: None });
        let _ = apply_text_input(&mut input, &mut buf, 120);
        assert_eq!(input.preedit.text, "zhong");
        assert_eq!(compose_display_text(&buf, input.caret, &input.preedit).full, "买菜zhong");

        input.ime.push(ImeEvent::ClearPreedit);
        let resp = apply_text_input(&mut input, &mut buf, 120);
        assert!(input.preedit.is_empty());
        assert_eq!(buf, "买菜");
        assert_eq!(input.caret, 2);
        assert!(resp.focused);
        assert!(!resp.cancelled);
        assert!(!resp.changed);
    }

    #[test]
    fn enter_and_backspace_during_preedit_do_not_submit_or_mutate_buffer() {
        let mut input = focused_input("tasks.input");
        let mut buf = "任务".to_string();
        input.caret = 2;

        input.ime.push(ImeEvent::SetPreedit { text: "yi".into(), selected_range: None });
        input.keys.push(KeyInput::Enter);
        input.keys.push(KeyInput::Backspace);
        input.keys.push(KeyInput::Left);
        let resp = apply_text_input(&mut input, &mut buf, 120);

        assert!(!resp.submitted, "Enter during preedit must not submit");
        assert!(!resp.changed, "Backspace during preedit must not delete committed chars");
        assert_eq!(buf, "任务");
        assert_eq!(input.caret, 2);
        assert_eq!(input.preedit.text, "yi");

        // Pressing Escape during preedit clears preedit without cancelling the field.
        input.keys.push(KeyInput::Escape);
        let esc_resp = apply_text_input(&mut input, &mut buf, 120);
        assert!(input.preedit.is_empty());
        assert!(esc_resp.focused);
        assert!(!esc_resp.cancelled);
        assert_eq!(buf, "任务");
    }

    #[test]
    fn mixed_cjk_english_editing_caret_deletion_truncation_and_submit() {
        let mut input = focused_input("tasks.input");
        let mut buf = String::new();

        // Insert mixed English + Chinese via Commit.
        input.ime.push(ImeEvent::Commit("Hello ".into()));
        input.ime.push(ImeEvent::Commit("世界".into()));
        let r1 = apply_text_input(&mut input, &mut buf, 10);
        assert!(r1.changed);
        assert_eq!(buf, "Hello 世界");
        assert_eq!(input.caret, 8);

        // Move caret left by 1 (between 世 and 界), compose inline Preedit in the middle, then commit.
        input.keys.push(KeyInput::Left);
        let _ = apply_text_input(&mut input, &mut buf, 10);
        assert_eq!(input.caret, 7);

        input.ime.push(ImeEvent::SetPreedit { text: "xin".into(), selected_range: Some((0, 2)) });
        let _ = apply_text_input(&mut input, &mut buf, 10);
        let disp = compose_display_text(&buf, input.caret, &input.preedit);
        assert_eq!(disp.before, "Hello 世");
        assert_eq!(disp.before_and_preedit, "Hello 世xin");
        assert_eq!(disp.full, "Hello 世xin界");
        assert_eq!(disp.caret_prefix, "Hello 世xi");

        // Commit 4 chars into max_chars=10 (currently 8 chars -> only 2 chars fit, no UTF-8 panic).
        input.ime.push(ImeEvent::Commit("新天地啊".into()));
        let r2 = apply_text_input(&mut input, &mut buf, 10);
        assert!(r2.changed);
        assert_eq!(buf, "Hello 世新天界");
        assert_eq!(buf.chars().count(), 10);
        assert_eq!(input.caret, 9);

        // Move to end, backspace deletes the full Chinese char '界'.
        input.keys.push(KeyInput::End);
        input.keys.push(KeyInput::Backspace);
        let r3 = apply_text_input(&mut input, &mut buf, 10);
        assert!(r3.changed);
        assert_eq!(buf, "Hello 世新天");
        assert_eq!(input.caret, 9);

        // Move home and Delete removes 'H'.
        input.keys.push(KeyInput::Home);
        input.keys.push(KeyInput::Delete);
        let _ = apply_text_input(&mut input, &mut buf, 10);
        assert_eq!(buf, "ello 世新天");
        assert_eq!(input.caret, 0);

        // Enter submits committed text when preedit is empty.
        input.keys.push(KeyInput::Enter);
        let r4 = apply_text_input(&mut input, &mut buf, 10);
        assert!(r4.submitted);
        assert_eq!(buf, "ello 世新天");
    }

    #[test]
    fn clear_focus_cleans_up_residual_preedit_and_caret_rect() {
        let mut input = focused_input("tasks.input");
        input.preedit = PreeditState { text: "ceshi".into(), selected_range: Some((0, 5)) };
        input.caret_rect = Some(Rect::new(40.0, 12.0, 1.0, 16.0));
        input.ime.push(ImeEvent::SetPreedit { text: "abc".into(), selected_range: None });

        input.clear_focus();
        assert_eq!(input.focused, None);
        assert!(!input.ime_enabled);
        assert!(input.preedit.is_empty());
        assert!(input.ime.is_empty());
        assert_eq!(input.caret_rect, None);
    }
}
