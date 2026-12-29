//! The Glossário tab in Lições (D28): every glossary term with its
//! definition and the lessons that teach it, under a search field that
//! filters as the user types (ignoring case and accents, over names and
//! definitions).
//!
//! The tab is laid out here, once: the search field with the count, then
//! one panel per first letter. Each style dresses it through its
//! `glossary_look` hook (see [`Look`]) and places it under its own header
//! with "Ver por". A lesson link opens the lesson as anywhere else: a
//! locked one opens read-only, as the unlock mode says.

use gpui::{
    AnyElement, Context, Div, Entity, Rgba, SharedString, Window, div, prelude::*, px, svg,
};
use taful_app::glossary::{Entry, TaughtIn};
use taful_app::i18n::Locale;
use taful_app::model::LessonState;

use crate::focus::Press;
use crate::screen::Screen;
use crate::shell::Shell;
use crate::text_input::{InputLook, TextInput};

/// From this width the terms go in two columns.
const TWO_COLUMNS_W: f32 = 900.;
/// Between the two columns.
const COLUMN_GAP: f32 = 28.;
/// The search field's width at most.
const SEARCH_W: f32 = 520.;

/// The terms as last read: for this locale, at this data stamp.
pub struct Cache {
    locale: Locale,
    stamp: u64,
    entries: Vec<Entry>,
}

/// How a style dresses the tab. Text builders get the text and return the
/// styled box; the layout is shared.
pub struct Look {
    /// The search field. Its icon's path and "Limpar" label are set by the
    /// tab: a style gives only their colors.
    pub search: InputLook,
    /// The count beside the field, and the "no term" line.
    pub count: fn(&Shell, SharedString) -> Div,
    /// A letter over its panel.
    pub letter: fn(&Shell, SharedString) -> Div,
    /// The panel around one letter's terms: the style's surface, with its
    /// padding (`content` brings the rows).
    pub panel: fn(&Shell, Div) -> Div,
    /// The line between two terms.
    pub divider: Rgba,
    pub name: fn(&Shell, SharedString) -> Div,
    /// The definition (it wraps).
    pub definition: fn(&Shell, SharedString) -> Div,
    /// "Aprenda em" before the lesson links.
    pub taught: fn(&Shell, SharedString) -> Div,
    pub chip: ChipLook,
    /// Between panels, and inside a panel between rows.
    pub gap: f32,
    pub row_pad: f32,
}

/// A link to a lesson that teaches the term.
pub struct ChipLook {
    pub radius: f32,
    pub ring: Rgba,
    pub fill: Rgba,
    pub fill_hot: Rgba,
    pub text: Rgba,
    /// A locked lesson's text and lock.
    pub locked: Rgba,
    /// A finished lesson's check.
    pub done: Rgba,
    pub text_size: f32,
    pub height: f32,
}

impl Shell {
    /// The search field, made on first use. The shell redraws on every
    /// change.
    fn glossary_input(&mut self, cx: &mut Context<Self>) -> Entity<TextInput> {
        if let Some(input) = &self.lesson.glossary_input {
            return input.clone();
        }
        let input = cx.new(TextInput::new);
        cx.observe(&input, |_, _, cx| cx.notify()).detach();
        self.lesson.glossary_input = Some(input.clone());
        input
    }

    /// The search field has the keyboard (the tab is on screen): keys go
    /// to it, not to the screens' shortcuts.
    pub(crate) fn glossary_typing(&self, window: &Window, cx: &gpui::App) -> bool {
        self.screen == Screen::SkillTree
            && self.lesson.view_by == Some(taful_app::lessons::ViewBy::Glossary)
            && self
                .lesson
                .glossary_input
                .as_ref()
                .is_some_and(|i| i.read(cx).is_focused(window))
    }

    /// Every term, read again when the app wrote something.
    fn glossary_entries(&mut self) -> Result<&[Entry], String> {
        let locale = self.ui.i18n.locale();
        let stamp = self.app.data_stamp();
        let fresh = self
            .lesson
            .glossary
            .as_ref()
            .is_some_and(|c| c.locale == locale && c.stamp == stamp);
        if !fresh {
            let entries = self
                .app
                .glossary_entries(&self.ui.glossary, locale)
                .map_err(|e| crate::failure::read_failed(&self.ui, &e))?;
            self.lesson.glossary = Some(Cache {
                locale,
                // Read after: reading may record nothing, but never trust
                // a stamp taken before a read.
                stamp: self.app.data_stamp(),
                entries,
            });
        }
        Ok(&self.lesson.glossary.as_ref().expect("just set").entries)
    }

    /// The tab, `width` wide.
    pub(crate) fn glossary_tab(&mut self, look: &Look, width: f32, cx: &mut Context<Self>) -> Div {
        let ui = self.ui.clone();
        let i18n = &ui.i18n;
        let input = self.glossary_input(cx);
        input.update(cx, |i, _| {
            i.look = Some(InputLook {
                // The style picks the colors; the icon and label are the tab's.
                icon: look.search.icon.map(|(_, c)| (crate::study::SEARCH, c)),
                clear: look
                    .search
                    .clear
                    .clone()
                    .map(|(_, c, hot)| (i18n.tr("tree-glossary-clear").into(), c, hot)),
                ..look.search.clone()
            });
            i.placeholder = i18n.tr("tree-glossary-search").into();
        });
        let query = input.read(cx).text().to_owned();
        let entries: Vec<Entry> = match self.glossary_entries() {
            Ok(all) => all.iter().filter(|e| e.matches(&query)).cloned().collect(),
            Err(e) => return (look.count)(self, e.into()),
        };
        let total = self.lesson.glossary.as_ref().map_or(0, |c| c.entries.len());

        // ---- the field and the count ----------------------------------------
        let has_text = !query.is_empty();
        let field = div()
            .flex_none()
            .w(px(SEARCH_W.min(width)))
            .h(px(look.search.height))
            .child(input.clone());
        let count = if has_text {
            i18n.tr_args(
                "tree-glossary-count-filtered",
                &[("shown", entries.len().into()), ("total", total.into())],
            )
        } else {
            i18n.tr_args("tree-glossary-count", &[("count", total.into())])
        };
        let top = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(16.))
            .child(field)
            .child((look.count)(self, count.into()));
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(look.gap))
            .w(px(width))
            .child(top);
        if entries.is_empty() {
            return col.child((look.count)(
                self,
                i18n.tr_args(
                    "tree-glossary-empty",
                    &[("query", query.trim().to_owned().into())],
                )
                .into(),
            ));
        }

        // ---- one panel per letter -------------------------------------------
        let two = width >= TWO_COLUMNS_W;
        let mut n = 0usize;
        let mut k = 0;
        while k < entries.len() {
            let letter = entries[k].letter();
            let end = entries[k..]
                .iter()
                .position(|e| e.letter() != letter)
                .map_or(entries.len(), |m| k + m);
            let group = &entries[k..end];
            k = end;
            let rows: Vec<Div> = group
                .iter()
                .map(|e| {
                    n += 1;
                    self.glossary_row(look, e, n, cx)
                })
                .collect();
            let body = if two && rows.len() > 1 {
                // Down the left column first, as a book's index reads.
                let half = rows.len().div_ceil(2);
                let mut rows = rows.into_iter();
                let column = |rows: Vec<Div>| stack(look, rows).flex_1().min_w_0();
                let left: Vec<Div> = rows.by_ref().take(half).collect();
                let right: Vec<Div> = rows.collect();
                div()
                    .flex()
                    .items_start()
                    .gap(px(COLUMN_GAP))
                    .child(column(left))
                    .child(column(right))
            } else {
                stack(look, rows)
            };
            col = col.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child((look.letter)(self, letter.into()))
                    .child((look.panel)(self, body)),
            );
        }
        col
    }

    /// One term: its name, definition and lesson links.
    fn glossary_row(&self, look: &Look, e: &Entry, n: usize, cx: &mut Context<Self>) -> Div {
        let i18n = &self.ui.i18n;
        let mut row = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .py(px(look.row_pad))
            .child((look.name)(self, e.term.name.clone().into()))
            .child((look.definition)(self, e.term.definition.clone().into()));
        if !e.lessons.is_empty() {
            row = row.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .mt(px(4.))
                    .child((look.taught)(
                        self,
                        i18n.tr("tree-glossary-taught-in").into(),
                    ))
                    .children(
                        e.lessons
                            .iter()
                            .enumerate()
                            .map(|(j, l)| chip(&look.chip, l, (n, j), cx)),
                    ),
            );
        }
        row
    }
}

/// Rows one under the other, a line between two.
fn stack(look: &Look, rows: Vec<Div>) -> Div {
    let divider = look.divider;
    div().flex().flex_col().children(
        rows.into_iter()
            .enumerate()
            .map(|(i, r)| r.when(i > 0, |r| r.border_t_1().border_color(divider))),
    )
}

/// A lesson link: its title, with a check when done and a lock when the
/// unlock mode keeps it closed (it still opens, read-only).
fn chip(c: &ChipLook, l: &TaughtIn, id: (usize, usize), cx: &mut Context<Shell>) -> AnyElement {
    let locked = l.state == LessonState::Locked;
    let mark = match l.state {
        LessonState::Done => Some((crate::study::CHECK, c.done)),
        LessonState::Locked => Some((crate::study::LOCK, c.locked)),
        LessonState::Available => None,
    };
    let lesson = l.id.clone();
    let fill_hot = c.fill_hot;
    div()
        .id(("glossary_lesson", (id.0 << 16) | id.1))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(5.))
        .h(px(c.height))
        .px(px(10.))
        .rounded(px(c.radius))
        .bg(c.fill)
        .border_1()
        .border_color(c.ring)
        .cursor_pointer()
        .hover(move |s| s.bg(fill_hot))
        .text_size(px(c.text_size))
        .text_color(if locked { c.locked } else { c.text })
        .children(mark.map(|(path, color)| {
            svg()
                .path(path)
                .size(px(c.text_size))
                .flex_none()
                .text_color(color)
        }))
        .child(SharedString::from(l.title.clone()))
        .press(cx.listener(move |this, _, window, cx| {
            this.open_lesson(&lesson);
            this.select(Screen::Lesson, window, cx);
        }))
        .into_any_element()
}
