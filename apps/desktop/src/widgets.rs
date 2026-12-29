//! Small building blocks shared by the screens: buttons, cards, the answer
//! box, and the lesson document renderer with glossary tooltips.

use std::ops::Range;

use gpui::{
    AlignSelf, AnyElement, App, Context, Div, ElementId, FontStyle, FontWeight, HighlightStyle,
    InteractiveText, SharedString, Stateful, StyledText, UnderlineStyle, Window, div, prelude::*,
    px,
};
use taful_app::model::{Block, Document, Span};

use crate::Ui;
use crate::style::by_style;
use crate::theme::Palette;

// ---- the active visual style's widgets (D19) -------------------------------
//
// Screens call these; each one hands over to the style's widget of the same
// name. The functions below them, named `*_classic`, are the Classic style's.

/// A clickable button. `primary` is the screen's main action.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
    ui: &Ui,
    p: &Palette,
) -> Stateful<Div> {
    let (id, label): (ElementId, SharedString) = (id.into(), label.into());
    by_style!(ui.style, button(id, label, primary, ui, p))
}

/// A [`button`] that shows the key that presses it too. The key is faint
/// while it presses another button (`live` is false).
pub fn button_keyed(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    key: &str,
    live: bool,
    primary: bool,
    ui: &Ui,
    p: &Palette,
) -> Stateful<Div> {
    if key.is_empty() {
        return button(id, label, primary, ui, p);
    }
    let (id, label): (ElementId, SharedString) = (id.into(), label.into());
    let key = SharedString::from(key.to_owned());
    by_style!(ui.style, button_keyed(id, label, key, live, primary, ui, p))
}

/// How faint a key's cap is while the key presses another button.
pub fn cap_opacity(live: bool) -> f32 {
    if live { 1. } else { 0.3 }
}

/// The tooltip of a button too small to show its key.
pub fn key_tip(
    key: &'static str,
    ui: &Ui,
    p: Palette,
) -> impl Fn(&mut gpui::Window, &mut App) -> gpui::AnyView + 'static {
    let look = TipLook::new(ui, p);
    move |_, cx| {
        let tip = look.tip(key.into(), SharedString::default());
        cx.new(|_| tip).into()
    }
}

/// A selectable chip (exercise picker, language).
pub fn chip(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    ui: &Ui,
    p: &Palette,
) -> Stateful<Div> {
    let (id, label): (ElementId, SharedString) = (id.into(), label.into());
    by_style!(ui.style, chip(id, label, selected, ui, p))
}

/// A panel: a column with padding.
pub fn card(ui: &Ui, p: &Palette) -> Div {
    by_style!(ui.style, card(ui, p))
}

/// A section title inside a card.
pub fn title(text: impl Into<SharedString>, ui: &Ui) -> Div {
    let text: SharedString = text.into();
    by_style!(ui.style, title(text, ui))
}

/// A big display number (a trainer card's example answer).
pub fn figure(text: SharedString, ui: &Ui, p: &Palette) -> Div {
    by_style!(ui.style, figure(text, ui, p))
}

/// Secondary text.
pub fn muted(text: impl Into<SharedString>, ui: &Ui, p: &Palette) -> Div {
    let text: SharedString = text.into();
    by_style!(ui.style, muted(text, ui, p))
}

/// Secondary text with glossary links ([`glossed`]).
pub fn muted_glossed(text: impl Into<SharedString>, ui: &Ui, p: &Palette) -> Div {
    let text = glossed(text, ui, p);
    by_style!(ui.style, muted(text, ui, p))
}

/// The answer box: shows what was typed with a caret. Keys are handled by
/// the shell (one focus target for the whole window).
pub fn answer_box(value: &str, hint: impl Into<SharedString>, ui: &Ui, p: &Palette) -> Div {
    let hint: SharedString = hint.into();
    by_style!(ui.style, answer_box(value, hint, ui, p))
}

/// A thin progress bar, `frac` in 0–1.
pub fn progress(frac: f32, ui: &Ui, p: &Palette) -> Div {
    by_style!(ui.style, progress(frac, ui, p))
}

/// A small uppercase label above a card's content.
pub fn eyebrow(text: impl Into<SharedString>, ui: &Ui, p: &Palette) -> Div {
    let text: SharedString = text.into();
    by_style!(ui.style, eyebrow(text, ui, p))
}

/// A segmented control: one track holding exclusive options.
pub fn segmented(ui: &Ui, p: &Palette) -> Div {
    by_style!(ui.style, segmented(ui, p))
}

/// One option of a [`segmented`] control.
pub fn segment(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    ui: &Ui,
    p: &Palette,
) -> Stateful<Div> {
    let (id, label): (ElementId, SharedString) = (id.into(), label.into());
    by_style!(ui.style, segment(id, label, selected, ui, p))
}

/// An empty state: what is (not) here, what fills it, and what to do now.
pub fn empty_state(
    title_text: impl Into<SharedString>,
    body: impl Into<SharedString>,
    ui: &Ui,
    p: &Palette,
) -> Div {
    let (title_text, body): (SharedString, SharedString) = (title_text.into(), body.into());
    by_style!(ui.style, empty_state(title_text, body, ui, p))
}

/// A heading for a group of controls inside a card.
pub fn subhead(text: impl Into<SharedString>, ui: &Ui) -> Div {
    let text: SharedString = text.into();
    by_style!(ui.style, subhead(text, ui))
}

/// An on/off switch with its label and an optional explanation below.
pub fn toggle(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    body: Option<SharedString>,
    on: bool,
    ui: &Ui,
    p: &Palette,
) -> Stateful<Div> {
    let (id, label): (ElementId, SharedString) = (id.into(), label.into());
    by_style!(ui.style, toggle(id, label, body, on, ui, p))
}

// ---- Classic ---------------------------------------------------------------

/// A clickable button. `primary` uses the accent fill.
pub fn button_classic(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
    ui: &Ui,
    p: &Palette,
) -> Stateful<Div> {
    let t = &ui.theme;
    let mut base = div()
        .id(id.into())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .px(px(t.spacing.lg))
        .py(px(t.spacing.sm))
        .rounded(px(t.radii.md))
        .text_size(px(t.text_size.md))
        .cursor_pointer()
        .child(label.into());
    // Keep its own width inside column layouts.
    base.style().align_self = Some(AlignSelf::FlexStart);
    if primary {
        base.bg(p.accent)
            .text_color(p.on_accent)
            .font_weight(FontWeight::SEMIBOLD)
            .hover(|s| s.opacity(0.9))
    } else {
        base.bg(p.surface_raised)
            .text_color(p.text)
            .border_1()
            .border_color(p.border)
            .hover(|s| s.border_color(p.accent))
    }
}

/// A selectable chip (exercise picker, language).
pub fn chip_classic(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    ui: &Ui,
    p: &Palette,
) -> Stateful<Div> {
    let t = &ui.theme;
    div()
        .id(id.into())
        .px(px(t.spacing.md))
        .py(px(t.spacing.xs))
        .rounded(px(t.radii.pill))
        .border_1()
        .text_size(px(t.text_size.sm))
        .cursor_pointer()
        .when(selected, |d| {
            d.bg(p.accent)
                .border_color(p.accent)
                .text_color(p.on_accent)
                .font_weight(FontWeight::SEMIBOLD)
        })
        .when(!selected, |d| {
            d.bg(p.surface_raised)
                .border_color(p.border)
                .text_color(p.text)
                .hover(|s| s.border_color(p.accent))
        })
        .child(label.into())
}

/// A bordered panel.
pub fn card_classic(ui: &Ui, p: &Palette) -> Div {
    let t = &ui.theme;
    div()
        .flex()
        .flex_col()
        .gap(px(t.spacing.md))
        .p(px(t.spacing.xl))
        .rounded(px(t.radii.lg))
        .bg(p.surface)
        .border_1()
        .border_color(p.border)
}

/// A section title inside a card.
pub fn title_classic(text: impl Into<SharedString>, ui: &Ui) -> Div {
    div()
        .text_size(px(ui.theme.text_size.lg))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

/// A big display number, in the accent.
pub fn figure_classic(text: impl Into<SharedString>, ui: &Ui, p: &Palette) -> Div {
    div()
        .text_size(px(ui.theme.text_size.xl * 2.4))
        .line_height(px(ui.theme.text_size.xl * 2.8))
        .font_weight(FontWeight::BOLD)
        .text_color(p.accent)
        .child(text.into())
}

/// Secondary text.
pub fn muted_classic(text: impl IntoElement, ui: &Ui, p: &Palette) -> Div {
    div()
        .text_size(px(ui.theme.text_size.md))
        .text_color(p.text_muted)
        .child(text)
}

/// The answer box: shows what was typed with a caret. Keys are handled by
/// the shell (one focus target for the whole window).
pub fn answer_box_classic(value: &str, hint: impl Into<SharedString>, ui: &Ui, p: &Palette) -> Div {
    let t = &ui.theme;
    div()
        .flex()
        .flex_col()
        .gap(px(t.spacing.xs))
        .child(
            div()
                .w(px(220.))
                .px(px(t.spacing.md))
                .py(px(t.spacing.sm))
                .rounded(px(t.radii.md))
                .bg(p.surface_raised)
                .border_1()
                .border_color(p.accent)
                .text_size(px(t.text_size.lg))
                .child(format!("{value}▏")),
        )
        .child(
            div()
                .text_size(px(t.text_size.sm))
                .text_color(p.text_muted)
                .child(hint.into()),
        )
}

/// Width of a glossary tooltip (a fixed width lets wrapped text measure).
const TIP_WIDTH: f32 = 360.;

/// Tooltip with a glossary definition.
pub struct TermTip {
    title: SharedString,
    body: SharedString,
    palette: Palette,
    pad: f32,
    radius: f32,
    size: (f32, f32),
}

impl TermTip {
    /// A tooltip with a title over a short explanation, in the theme's
    /// sizes (glossary terms, the study modes' (i)).
    pub fn new(
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
        ui: &Ui,
        palette: Palette,
    ) -> TermTip {
        let t = &ui.theme;
        TermTip {
            title: title.into(),
            body: body.into(),
            palette,
            pad: t.spacing.md,
            radius: t.radii.md,
            size: (t.text_size.md, t.text_size.lg),
        }
    }
}

impl Render for TermTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = &self.palette;
        // A title alone (a button's name) is a small label.
        if self.body.is_empty() {
            return div()
                .px(px(self.pad / 1.5))
                .py(px(self.pad / 3.))
                .rounded(px(self.radius))
                .bg(p.surface_raised)
                .border_1()
                .border_color(p.border)
                .text_size(px(self.size.0 * 0.9))
                .text_color(p.text)
                .child(self.title.clone());
        }
        let body = div().text_size(px(self.size.0)).child(self.body.clone());
        div()
            .w(px(TIP_WIDTH))
            .flex()
            .flex_col()
            .gap(px(self.pad / 2.))
            .p(px(self.pad))
            .rounded(px(self.radius))
            .bg(p.surface_raised)
            .border_1()
            .border_color(p.accent_muted)
            .text_color(p.text)
            .child(
                div()
                    .text_size(px(self.size.1))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.accent)
                    .child(self.title.clone()),
            )
            .child(body)
    }
}

/// One paragraph of spans as styled text; glossary terms are underlined in
/// the accent color and show their definition on hover.
fn rich_text(id: ElementId, spans: &[Span], ui: &std::rc::Rc<Ui>, p: &Palette) -> AnyElement {
    let mut text = String::new();
    let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    let mut terms: Vec<(Range<usize>, String)> = Vec::new();
    for s in spans {
        let start = text.len();
        text.push_str(&s.text);
        let range = start..text.len();
        if range.is_empty() {
            continue;
        }
        let mut h = HighlightStyle::default();
        let mut styled = false;
        if s.bold {
            h.font_weight = Some(FontWeight::BOLD);
            styled = true;
        }
        if s.italic {
            h.font_style = Some(FontStyle::Italic);
            styled = true;
        }
        if s.code {
            h.background_color = Some(p.surface_raised.into());
            styled = true;
        }
        if let Some(term) = &s.term {
            h.color = Some(p.accent.into());
            h.underline = Some(UnderlineStyle {
                thickness: px(1.),
                color: Some(p.accent_muted.into()),
                wavy: false,
            });
            styled = true;
            terms.push((range.clone(), term.clone()));
        }
        if styled {
            highlights.push((range, h));
        }
    }
    let styled = StyledText::new(text).with_highlights(highlights);
    if terms.is_empty() {
        return styled.into_any_element();
    }
    let ui = ui.clone();
    let palette = *p;
    InteractiveText::new(id, styled)
        .tooltip(move |ix, _window, cx: &mut App| {
            let (_, term) = terms.iter().find(|(r, _)| r.contains(&ix))?;
            let tip = TermTip::new(
                ui.i18n.tr(&format!("glossary-{term}")),
                ui.i18n.tr(&format!("glossary-{term}-def")),
                &ui,
                palette,
            );
            Some(cx.new(|_| tip).into())
        })
        .into_any_element()
}

/// Running text with the first mention of each glossary term underlined
/// in the accent color, its definition on hover (D28). Takes the text style
/// of the element it is placed in. Its element id comes from the text, so
/// two equal texts must not sit under the same parent.
pub fn glossed(text: impl Into<SharedString>, ui: &Ui, p: &Palette) -> AnyElement {
    let text: SharedString = text.into();
    let found = ui.glossary.find(&text);
    if found.is_empty() {
        return text.into_any_element();
    }
    let style = HighlightStyle {
        color: Some(p.accent.into()),
        underline: Some(UnderlineStyle {
            thickness: px(1.),
            color: Some(p.accent_muted.into()),
            wavy: false,
        }),
        ..Default::default()
    };
    let highlights: Vec<(Range<usize>, HighlightStyle)> =
        found.iter().map(|(r, _)| (r.clone(), style)).collect();
    let tips: Vec<(Range<usize>, SharedString, SharedString)> = found
        .iter()
        .filter_map(|(r, id)| {
            let t = ui.glossary.term(id)?;
            Some((
                r.clone(),
                t.name.clone().into(),
                t.definition.clone().into(),
            ))
        })
        .collect();
    let id = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut h);
        ElementId::Name(format!("glossed-{:x}", h.finish()).into())
    };
    let look = TipLook::new(ui, *p);
    InteractiveText::new(id, StyledText::new(text).with_highlights(highlights))
        .tooltip(move |ix, _window, cx: &mut App| {
            let (_, title, body) = tips.iter().find(|(r, _, _)| r.contains(&ix))?;
            Some(cx.new(|_| look.tip(title.clone(), body.clone())).into())
        })
        .into_any_element()
}

/// What a [`TermTip`] takes from the theme, captured ahead of hover.
#[derive(Clone, Copy)]
struct TipLook {
    palette: Palette,
    pad: f32,
    radius: f32,
    size: (f32, f32),
}

impl TipLook {
    fn new(ui: &Ui, palette: Palette) -> Self {
        let t = &ui.theme;
        TipLook {
            palette,
            pad: t.spacing.md,
            radius: t.radii.md,
            size: (t.text_size.md, t.text_size.lg),
        }
    }

    fn tip(self, title: SharedString, body: SharedString) -> TermTip {
        TermTip {
            title,
            body,
            palette: self.palette,
            pad: self.pad,
            radius: self.radius,
            size: self.size,
        }
    }
}

/// Renders a lesson document.
pub fn document(doc: &Document, ui: &std::rc::Rc<Ui>, p: &Palette) -> Div {
    let t = &ui.theme;
    let mut out = div().flex().flex_col().gap(px(t.spacing.md));
    for (i, b) in doc.blocks.iter().enumerate() {
        let el: AnyElement = match b {
            Block::Heading { level, spans } => div()
                .pt(px(if *level == 1 { 0. } else { t.spacing.sm }))
                .text_size(px(match level {
                    1 => t.text_size.xl,
                    2 => t.text_size.lg,
                    _ => t.text_size.md,
                }))
                .font_weight(FontWeight::BOLD)
                .text_color(if *level == 1 { p.accent } else { p.text })
                .child(rich_text(("h", i).into(), spans, ui, p))
                .into_any_element(),
            Block::Paragraph(spans) => div()
                .text_size(px(t.text_size.md))
                .line_height(px(t.text_size.md * 1.6))
                .child(rich_text(("p", i).into(), spans, ui, p))
                .into_any_element(),
            Block::List { ordered, items } => div()
                .flex()
                .flex_col()
                .gap(px(t.spacing.xs))
                .children(items.iter().enumerate().map(|(n, item)| {
                    let marker = if *ordered {
                        format!("{}.", n + 1)
                    } else {
                        "•".to_owned()
                    };
                    div()
                        .w_full()
                        .flex()
                        .gap(px(t.spacing.sm))
                        .text_size(px(t.text_size.md))
                        .line_height(px(t.text_size.md * 1.5))
                        .child(
                            div()
                                .flex_none()
                                .w(px(t.spacing.xl))
                                .text_color(p.accent)
                                .child(marker),
                        )
                        .child(div().flex_1().min_w_0().child(rich_text(
                            ("li", i * 1000 + n).into(),
                            item,
                            ui,
                            p,
                        )))
                }))
                .into_any_element(),
            Block::Quote(spans) => div()
                .pl(px(t.spacing.md))
                .border_l(px(3.))
                .border_color(p.accent_muted)
                .text_size(px(t.text_size.md))
                .text_color(p.text_muted)
                .child(rich_text(("q", i).into(), spans, ui, p))
                .into_any_element(),
            Block::Code(code) => div()
                .p(px(t.spacing.md))
                .rounded(px(t.radii.md))
                .bg(p.surface_raised)
                .text_size(px(t.text_size.sm))
                .child(code.clone())
                .into_any_element(),
            Block::Rule => div().h(px(1.)).bg(p.border).into_any_element(),
            Block::Picture(pic) => crate::picture::picture(pic, ui, p),
            // The lesson screen draws spots between the text's parts.
            Block::Spot(_) => continue,
        };
        out = out.child(el);
    }
    out
}

/// A thin progress bar, `frac` in 0–1.
pub fn progress_classic(frac: f32, ui: &Ui, p: &Palette) -> Div {
    let t = &ui.theme;
    let frac = frac.clamp(0., 1.);
    div()
        .w_full()
        .h(px(6.))
        .rounded(px(t.radii.pill))
        .bg(p.surface_raised)
        .child(
            div()
                .h_full()
                .w(gpui::relative(frac))
                .rounded(px(t.radii.pill))
                .bg(p.accent),
        )
}

/// A small uppercase label above a card's content.
pub fn eyebrow_classic(text: impl Into<SharedString>, ui: &Ui, p: &Palette) -> Div {
    div()
        .text_size(px(ui.theme.text_size.sm))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.accent)
        .child(text.into().to_uppercase())
}

/// A segmented control: one rounded track holding exclusive options.
pub fn segmented_classic(ui: &Ui, p: &Palette) -> Div {
    let t = &ui.theme;
    div()
        .flex()
        .flex_none()
        .p(px(3.))
        .gap(px(2.))
        .rounded(px(t.radii.md + 3.))
        .bg(p.surface)
        .border_1()
        .border_color(p.border)
}

/// One option of a [`segmented`] control.
pub fn segment_classic(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    ui: &Ui,
    p: &Palette,
) -> Stateful<Div> {
    let t = &ui.theme;
    div()
        .id(id.into())
        .px(px(t.spacing.lg))
        .py(px(t.spacing.xs + 2.))
        .rounded(px(t.radii.md))
        .text_size(px(t.text_size.md))
        .cursor_pointer()
        .when(selected, |d| {
            d.bg(p.accent)
                .text_color(p.on_accent)
                .font_weight(FontWeight::SEMIBOLD)
        })
        .when(!selected, |d| {
            d.text_color(p.text_muted)
                .hover(|s| s.bg(p.surface_raised).text_color(p.text))
        })
        .child(label.into())
}

/// An empty state: what is (not) here, what fills it, and what to do now.
pub fn empty_state_classic(
    title_text: impl Into<SharedString>,
    body: impl Into<SharedString>,
    ui: &Ui,
    p: &Palette,
) -> Div {
    let t = &ui.theme;
    card(ui, p)
        .gap(px(t.spacing.sm))
        .py(px(t.spacing.xxl))
        .child(title(title_text, ui))
        .child(muted(body, ui, p))
}

/// A heading for a group of controls inside a card.
pub fn subhead_classic(text: impl Into<SharedString>, ui: &Ui) -> Div {
    div()
        .text_size(px(ui.theme.text_size.md))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

/// An on/off switch with its label and an optional explanation below.
pub fn toggle_classic(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    body: Option<SharedString>,
    on: bool,
    ui: &Ui,
    p: &Palette,
) -> Stateful<Div> {
    let t = &ui.theme;
    const TRACK_W: f32 = 36.;
    const TRACK_H: f32 = 20.;
    const KNOB: f32 = 14.;
    let pad = (TRACK_H - KNOB) / 2. - 1.;
    let track = div()
        .flex_none()
        .flex()
        .items_center()
        .w(px(TRACK_W))
        .h(px(TRACK_H))
        .px(px(pad))
        .rounded(px(t.radii.pill))
        .border_1()
        .when(on, |d| d.justify_end().bg(p.accent).border_color(p.accent))
        .when(!on, |d| d.bg(p.surface).border_color(p.border))
        .child(div().size(px(KNOB)).rounded(px(t.radii.pill)).bg(if on {
            p.on_accent
        } else {
            p.text_muted
        }));
    div()
        .id(id.into())
        .flex()
        .items_start()
        .gap(px(t.spacing.md))
        .cursor_pointer()
        .child(div().pt(px(2.)).child(track))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(t.spacing.xs))
                .child(div().child(label.into()))
                .children(body.map(|b| muted(b, ui, p))),
        )
}
