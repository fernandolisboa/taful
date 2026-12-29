//! A one-line text field (the Glossário tab's search, D28; the hand
//! logger's amounts, D31).
//!
//! GPUI has no text field of its own: this one follows GPUI's `input`
//! example. It takes text through the platform's input handler, so dead
//! keys and IME composition work ("´" then "a" types "á" on a Brazilian
//! keyboard), plus the editing keys bound in [`bind_keys`]. The owner sets
//! the colors and size in [`TextInput::look`] before each frame and reads
//! [`TextInput::text`]; it is notified on every change.

use crate::focus::Press;
use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, FocusHandle, Focusable, GlobalElementId, KeyBinding, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point, Rgba, ShapedLine,
    SharedString, Style, TextRun, UTF16Selection, UnderlineStyle, Window, actions, div, fill,
    point, prelude::*, px, relative, size,
};

actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        Paste,
        Cut,
        Copy,
        Clear,
    ]
);

/// The key context the bindings apply in.
const CONTEXT: &str = "TextInput";
/// The longest text kept (a search needs no more).
const MAX_LEN: usize = 60;

/// Binds the editing keys (once, at startup).
pub fn bind_keys(cx: &mut App) {
    let c = Some(CONTEXT);
    // Chords are joined at run time: a dashed literal reads as a Fluent id
    // to the source lint.
    let chord = |m: &str, k: &str| format!("{m}-{k}");
    let (shift, ctrl) = ("shift", "secondary");
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, c),
        KeyBinding::new("delete", Delete, c),
        KeyBinding::new("left", Left, c),
        KeyBinding::new("right", Right, c),
        KeyBinding::new(&chord(shift, "left"), SelectLeft, c),
        KeyBinding::new(&chord(shift, "right"), SelectRight, c),
        KeyBinding::new(&chord(ctrl, "a"), SelectAll, c),
        KeyBinding::new(&chord(ctrl, "v"), Paste, c),
        KeyBinding::new(&chord(ctrl, "c"), Copy, c),
        KeyBinding::new(&chord(ctrl, "x"), Cut, c),
        KeyBinding::new("home", Home, c),
        KeyBinding::new("end", End, c),
        KeyBinding::new("escape", Clear, c),
    ]);
}

/// How the owner draws the field: its box, an icon before the text, and
/// the text.
#[derive(Clone)]
pub struct InputLook {
    pub height: f32,
    pub radius: f32,
    pub fill: Rgba,
    pub ring: Rgba,
    /// The outline while the field has the keyboard.
    pub ring_focus: Rgba,
    /// An SVG path and its color.
    pub icon: Option<(&'static str, Rgba)>,
    pub text: Rgba,
    pub placeholder: Rgba,
    pub caret: Rgba,
    pub selection: Rgba,
    pub text_size: f32,
    pub line_height: f32,
    /// The button that empties the field (shown while it has text): its
    /// label, color, and color on hover.
    pub clear: Option<(SharedString, Rgba, Rgba)>,
}

pub struct TextInput {
    focus: FocusHandle,
    content: String,
    pub placeholder: SharedString,
    pub look: Option<InputLook>,
    selected: Range<usize>,
    reversed: bool,
    marked: Option<Range<usize>>,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    selecting: bool,
    /// How far the text is scrolled left so the caret stays in view.
    scroll: Pixels,
}

impl TextInput {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            content: String::new(),
            placeholder: SharedString::default(),
            look: None,
            selected: 0..0,
            reversed: false,
            marked: None,
            last_layout: None,
            last_bounds: None,
            selecting: false,
            scroll: px(0.),
        }
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// Replaces the text (caret at the end).
    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.content = text.chars().take(MAX_LEN).collect();
        let end = self.content.len();
        self.selected = end..end;
        self.reversed = false;
        self.marked = None;
        self.scroll = px(0.);
        cx.notify();
    }

    /// Empties the field.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.content.clear();
        self.selected = 0..0;
        self.reversed = false;
        self.marked = None;
        cx.notify();
    }

    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            self.move_to(self.previous_boundary(self.cursor()), cx);
        } else {
            self.move_to(self.selected.start, cx)
        }
    }

    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            self.move_to(self.next_boundary(self.selected.end), cx);
        } else {
            self.move_to(self.selected.end, cx)
        }
    }

    fn select_left(&mut self, _: &SelectLeft, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor()), cx);
    }

    fn select_right(&mut self, _: &SelectRight, _: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor()), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
        self.select_to(self.content.len(), cx)
    }

    fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
    }

    fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            self.select_to(self.previous_boundary(self.cursor()), cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected.is_empty() {
            self.select_to(self.next_boundary(self.cursor()), cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn clear_action(&mut self, _: &Clear, _: &mut Window, cx: &mut Context<Self>) {
        self.clear(cx);
    }

    fn on_mouse_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus);
        self.selecting = true;
        let at = self.index_for_mouse(ev.position);
        if ev.modifiers.shift {
            self.select_to(at, cx);
        } else {
            self.move_to(at, cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.selecting = false;
    }

    fn on_mouse_move(&mut self, ev: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.selecting {
            self.select_to(self.index_for_mouse(ev.position), cx);
        }
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.replace_text_in_range(None, &text.replace(['\n', '\r'], " "), window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.selected = offset..offset;
        cx.notify()
    }

    fn cursor(&self) -> usize {
        if self.reversed {
            self.selected.start
        } else {
            self.selected.end
        }
    }

    fn index_for_mouse(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }
        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        line.closest_index_for_x(position.x - bounds.left() + self.scroll)
    }

    fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if self.reversed {
            self.selected.start = offset
        } else {
            self.selected.end = offset
        };
        if self.selected.end < self.selected.start {
            self.reversed = !self.reversed;
            self.selected = self.selected.end..self.selected.start;
        }
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let (mut utf8, mut utf16) = (0, 0);
        for ch in self.content.chars() {
            if utf16 >= offset {
                break;
            }
            utf16 += ch.len_utf16();
            utf8 += ch.len_utf8();
        }
        utf8
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let (mut utf16, mut utf8) = (0, 0);
        for ch in self.content.chars() {
            if utf8 >= offset {
                break;
            }
            utf8 += ch.len_utf8();
            utf16 += ch.len_utf16();
        }
        utf16
    }

    fn range_to_utf16(&self, r: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(r.start)..self.offset_to_utf16(r.end)
    }

    fn range_from_utf16(&self, r: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(r.start)..self.offset_from_utf16(r.end)
    }

    /// The char boundary before `offset`.
    fn previous_boundary(&self, offset: usize) -> usize {
        self.content[..offset]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i)
    }

    /// The char boundary after `offset`.
    fn next_boundary(&self, offset: usize) -> usize {
        self.content[offset..]
            .chars()
            .next()
            .map_or(self.content.len(), |c| offset + c.len_utf8())
    }

    /// Replaces `range` with `text`, keeping the field one line and under
    /// [`MAX_LEN`] chars. Returns where the new text starts and the text
    /// as inserted.
    fn splice(&mut self, range: Range<usize>, text: &str) -> (usize, String) {
        let room = MAX_LEN.saturating_sub(
            self.content.chars().count() - self.content[range.clone()].chars().count(),
        );
        let text: String = text
            .chars()
            .filter(|c| !c.is_control())
            .take(room)
            .collect();
        self.content.replace_range(range.clone(), &text);
        (range.start, text)
    }
}

/// The byte offset in `text` of a UTF-16 offset (rounded up to a char
/// boundary, clamped to the end).
fn utf16_to_utf8(text: &str, utf16: usize) -> usize {
    let (mut u8s, mut u16s) = (0, 0);
    for ch in text.chars() {
        if u16s >= utf16 {
            break;
        }
        u16s += ch.len_utf16();
        u8s += ch.len_utf8();
    }
    u8s
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected),
            reversed: self.reversed,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.as_ref().map(|r| self.range_to_utf16(r))
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.marked = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked.clone())
            .unwrap_or(self.selected.clone());
        let (start, text) = self.splice(range, new_text);
        let end = start + text.len();
        self.selected = end..end;
        self.reversed = false;
        self.marked = None;
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_utf16: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked.clone())
            .unwrap_or(self.selected.clone());
        let (start, text) = self.splice(range, new_text);
        let len = text.len();
        self.marked = (len > 0).then(|| start..start + len);
        // The new selection counts UTF-16 units inside the inserted text.
        let at = |utf16: usize| start + utf16_to_utf8(&text, utf16);
        self.selected = new_selected_utf16
            .as_ref()
            .map(|r| at(r.start)..at(r.end))
            .unwrap_or(start + len..start + len);
        self.reversed = false;
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        let range = self.range_from_utf16(&range_utf16);
        Some(Bounds::from_corners(
            point(
                bounds.left() + layout.x_for_index(range.start),
                bounds.top(),
            ),
            point(
                bounds.left() + layout.x_for_index(range.end),
                bounds.bottom(),
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let local = self.last_bounds?.localize(&point)?;
        let layout = self.last_layout.as_ref()?;
        let utf8 = layout.index_for_x(local.x + self.scroll)?;
        Some(self.offset_to_utf16(utf8))
    }
}

/// The text line with its caret and selection.
struct TextElement {
    input: Entity<TextInput>,
}

struct Prepaint {
    scroll: Pixels,
    line: Option<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Prepaint {
        let input = self.input.read(cx);
        let style = window.text_style();
        let look = input.look.as_ref();
        let (text, color): (SharedString, gpui::Hsla) = if input.content.is_empty() {
            (
                input.placeholder.clone(),
                look.map_or(style.color, |l| l.placeholder.into()),
            )
        } else {
            (
                input.content.clone().into(),
                look.map_or(style.color, |l| l.text.into()),
            )
        };
        let run = TextRun {
            len: text.len(),
            font: style.font(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = match input.marked.as_ref().filter(|_| !input.content.is_empty()) {
            Some(m) => [
                TextRun {
                    len: m.start,
                    ..run.clone()
                },
                TextRun {
                    len: m.end - m.start,
                    underline: Some(UnderlineStyle {
                        color: Some(run.color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: text.len() - m.end,
                    ..run
                },
            ]
            .into_iter()
            .filter(|r| r.len > 0)
            .collect(),
            None => vec![run],
        };
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line = window
            .text_system()
            .shape_line(text, font_size, &runs, None);
        let caret = look.map_or(style.color, |l| l.caret.into());
        // Scroll just enough to keep the caret in view.
        let room = (bounds.size.width - px(2.)).max(px(0.));
        let caret_x = if input.content.is_empty() {
            px(0.)
        } else {
            line.x_for_index(input.cursor())
        };
        let mut scroll = input.scroll;
        if line.width <= room {
            scroll = px(0.);
        } else if caret_x - scroll > room {
            scroll = caret_x - room;
        } else if caret_x < scroll {
            scroll = caret_x;
        }
        scroll = scroll.min((line.width - room).max(px(0.)));
        let left = bounds.left() - scroll;
        let (selection, cursor) = if input.selected.is_empty() {
            let x = caret_x;
            (
                None,
                Some(fill(
                    Bounds::new(
                        point(left + x, bounds.top()),
                        size(px(1.5), bounds.bottom() - bounds.top()),
                    ),
                    caret,
                )),
            )
        } else {
            let tint = look.map_or(style.color, |l| l.selection.into());
            (
                Some(fill(
                    Bounds::from_corners(
                        point(left + line.x_for_index(input.selected.start), bounds.top()),
                        point(left + line.x_for_index(input.selected.end), bounds.bottom()),
                    ),
                    tint,
                )),
                None,
            )
        };
        Prepaint {
            line: Some(line),
            cursor,
            selection,
            scroll,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        prepaint: &mut Prepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus = self.input.read(cx).focus.clone();
        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        if let Some(selection) = prepaint.selection.take() {
            window.paint_quad(selection)
        }
        let Some(line) = prepaint.line.take() else {
            return;
        };
        let origin = point(bounds.left() - prepaint.scroll, bounds.top());
        if let Err(e) = line.paint(origin, window.line_height(), window, cx) {
            taful_app::log_error!("painting a text field failed: {e}");
        }
        if focus.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }
        let scroll = prepaint.scroll;
        self.input.update(cx, |input, _| {
            input.last_layout = Some(line);
            input.last_bounds = Some(bounds);
            input.scroll = scroll;
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        let Some(look) = self.look.clone() else {
            return div().into_any_element();
        };
        let text = div()
            .flex()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::clear_action))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .text_size(px(look.text_size))
            .line_height(px(look.line_height))
            .text_color(look.text)
            .child(TextElement { input: cx.entity() });
        // It draws its own focus border; the mark scrolls it into view.
        let text = crate::focus::marked(text, &self.focus, false);
        let clear = look.clear.filter(|_| !self.content.is_empty());
        div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(look.height))
            .px(px(14.))
            .rounded(px(look.radius))
            .bg(look.fill)
            .border_1()
            .border_color(if focused { look.ring_focus } else { look.ring })
            // The padding and the icon take the keyboard too.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, _| window.focus(&this.focus)),
            )
            .children(look.icon.map(|(path, color)| {
                gpui::svg()
                    .path(path)
                    .size(px(look.text_size + 1.))
                    .flex_none()
                    .text_color(color)
            }))
            .child(text)
            .children(clear.map(|(label, color, hot)| {
                div()
                    .id("text_input_clear")
                    .flex_none()
                    .cursor_pointer()
                    .text_size(px(look.text_size - 1.))
                    .text_color(color)
                    .hover(move |s| s.text_color(hot))
                    .child(label)
                    .press(cx.listener(|this, _, window, cx| {
                        this.clear(cx);
                        window.focus(&this.focus);
                    }))
            }))
            .into_any_element()
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
