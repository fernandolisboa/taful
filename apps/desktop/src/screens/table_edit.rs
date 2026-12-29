//! Layout edit mode on the table screen (spec §15.3, D7, #22).
//!
//! Panels are dragged by a header strip and resized from their bottom-right
//! corner. A dragged panel follows the cursor freely; a dashed outline shows
//! where it will land, and it snaps to the grid only on release (hold Alt to
//! drop it where it is). The dot grid is painted in one canvas pass and only
//! while editing. Every drop goes through [`LayoutEditor`], which refuses a
//! drop that breaks a layout rule; the reason shows in the edit bar.
//!
//! A style that draws the edit mode its own way (Cockpit, D32) uses the
//! same session and drags, and draws the bar and the panels' chrome itself.

use gpui::{
    AnyElement, Bounds, Context, CursorStyle, DispatchPhase, Div, Hsla, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Stateful, canvas, div, fill,
    point, prelude::*, px, size,
};
use taful_app::layout::{Layout, PanelId, Rect};
use taful_app::layout_edit::{Landing, LayoutEditor, Refusal};

use super::{TableEvent, TableScreen};
use crate::Ui;
use crate::focus::Press;

/// Least height of the edit bar above the grid, in pixels: its hint wraps in
/// a narrow window.
pub(crate) const EDIT_BAR: f32 = 64.;
/// Height of a panel's drag header, in pixels. While editing, a panel's
/// content starts under it.
pub(crate) const HEADER: f32 = 26.;
/// Side of the resize handle, in pixels.
const HANDLE: f32 = 14.;
/// Smallest size a resize drags to, in cells (the editor refuses 0).
const MIN_CELLS: f32 = 2.;

/// Where the grid's rows are drawn while editing. A panel whose content and
/// drag header need more than its cells gets taller rows, so nothing is
/// covered and the panels under it move down. Rows only ever stretch, so the
/// map between cells and pixels goes both ways and a drag can use it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RowMap {
    /// The top of each row in pixels, then the bottom of the last one.
    tops: Vec<f32>,
}

impl RowMap {
    /// `rows` rows of `cell` pixels, stretched for each `(y, h, need)`: a
    /// panel at row `y`, `h` rows tall, that needs `need` pixels.
    pub(crate) fn new(rows: u16, cell: f32, needs: &[(f32, f32, f32)]) -> RowMap {
        let mut map = RowMap {
            tops: (0..=rows).map(|i| f32::from(i) * cell).collect(),
        };
        for &(y, h, need) in needs {
            let short = need - (map.px(y + h) - map.px(y));
            if short <= 0. || h <= 0. {
                continue;
            }
            // Every row the panel touches takes its share. A panel off the
            // grid lines covers its first and last rows in part, and gets
            // that part of theirs.
            let mut push = 0.;
            for (i, top) in map.tops.iter_mut().enumerate().skip(1) {
                let row = i as f32 - 1.;
                if row + 1. > y && row < y + h {
                    push += short / h;
                }
                *top += push;
            }
        }
        map
    }

    /// The largest cell at which `layout` fits `w` × `h` with its rows
    /// stretched, and the rows. `need` says what a panel needs at a cell
    /// size, its drag header left out (0 = nothing beyond its cells).
    pub(crate) fn fit(
        layout: &Layout,
        (w, h): (f32, f32),
        min_cell: f32,
        need: impl Fn(PanelId, f32) -> f32,
    ) -> (f32, RowMap) {
        let rows = layout.grid.rows;
        let stretched = |cell: f32| {
            let needs: Vec<_> = PanelId::ALL
                .into_iter()
                .filter_map(|id| {
                    let p = layout.panel(id)?;
                    Some((p.y, f32::from(p.h), need(id, cell) + HEADER))
                })
                .collect();
            RowMap::new(rows, cell, &needs)
        };
        let mut cell = layout.cell_size(w, h, min_cell);
        let mut map = stretched(cell);
        // A smaller cell leaves the panels shorter still: a few rounds
        // settle it.
        for _ in 0..6 {
            let extra = map.height() - f32::from(rows) * cell;
            let next = layout.cell_size(w, h - extra, min_cell);
            if (next - cell).abs() < 0.01 {
                break;
            }
            cell = next;
            map = stretched(cell);
        }
        (cell, map)
    }

    /// The whole grid's height.
    pub(crate) fn height(&self) -> f32 {
        self.tops.last().copied().unwrap_or(0.)
    }

    /// Pixels from the grid's top to `y` (in cells).
    fn px(&self, y: f32) -> f32 {
        let rows = self.tops.len() - 1;
        let y = y.clamp(0., rows as f32);
        let i = (y as usize).min(rows - 1);
        self.tops[i] + (y - i as f32) * (self.tops[i + 1] - self.tops[i])
    }

    /// The other way: the cells down to `px` pixels.
    fn cells(&self, px: f32) -> f32 {
        let rows = self.tops.len() - 1;
        let i = self.tops[1..rows].partition_point(|&t| t <= px);
        let (top, bottom) = (self.tops[i], self.tops[i + 1]);
        (i as f32 + (px - top) / (bottom - top).max(0.01)).clamp(0., rows as f32)
    }
}

/// An edit session.
pub(crate) struct Editing {
    editor: LayoutEditor,
    drag: Option<Drag>,
    /// Why the last drop was refused.
    refused: Option<Refusal>,
    /// Saving failed (shown in the edit bar).
    error: Option<String>,
}

/// A panel being moved or resized.
#[derive(Clone, Copy)]
pub(crate) struct Drag {
    id: PanelId,
    resize: bool,
    /// Mouse position when the drag started, and now.
    start: Point<Pixels>,
    now: Point<Pixels>,
    /// Alt held (drop without snapping).
    alt: bool,
    /// The panel's position and size in cells when the drag started.
    from: (f32, f32, f32, f32),
}

impl TableScreen {
    /// Enters edit mode on the layout on screen.
    pub(crate) fn start_edit(&mut self, cx: &mut Context<Self>) {
        self.edit_focus = (self.layout.set.panels().iter())
            .map(|id| (*id, cx.focus_handle().tab_stop(true)))
            .collect();
        self.editing = Some(Editing {
            editor: LayoutEditor::new(self.layout.clone()),
            drag: None,
            refused: None,
            error: None,
        });
        cx.notify();
    }

    /// Leaves edit mode and restores the layout from before editing.
    pub(crate) fn cancel_edit(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = self.editing.take() {
            self.layout = e.editor.cancel();
        }
        cx.notify();
    }

    /// Saves a copy; with nothing changed there is nothing to copy, so it
    /// just leaves edit mode.
    pub(crate) fn save_edit(&mut self, cx: &mut Context<Self>) {
        // A panel parked under its smallest size is made larger first.
        if let Some(e) = &mut self.editing
            && let Some(id) = e.editor.too_small()
        {
            e.refused = Some(Refusal::TooSmall(id));
            cx.notify();
            return;
        }
        match &self.editing {
            Some(e) if e.editor.changed() => {
                cx.emit(TableEvent::SaveLayout(Box::new(e.editor.draft().clone())));
            }
            Some(_) => self.cancel_edit(cx),
            None => {}
        }
    }

    /// The shell stored the edited layout (`Ok` is the saved copy, now
    /// active) or could not (the reason, localized).
    pub fn layout_saved(&mut self, r: Result<Layout, String>, cx: &mut Context<Self>) {
        match r {
            Ok(layout) => {
                self.layout = layout;
                self.editing = None;
            }
            Err(e) => {
                if let Some(ed) = &mut self.editing {
                    ed.error = Some(e);
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn is_editing(&self) -> bool {
        self.editing.is_some()
    }

    /// The layout to draw: the draft while editing.
    pub(crate) fn shown_layout(&self) -> Layout {
        match &self.editing {
            Some(e) => e.editor.draft().clone(),
            None => self.layout.clone(),
        }
    }

    /// Where a panel is drawn: under the cursor while dragged.
    pub(crate) fn panel_rect(&self, layout: &Layout, id: PanelId, cell: f32) -> Option<Rect> {
        let (x, y, w, h) = self.panel_cells(layout, id)?;
        let (y, h) = self.rows_px(y, h, cell);
        Some(Rect {
            x: x * cell,
            y,
            w: w * cell,
            h,
        })
    }

    /// `h` rows from row `y` in pixels: their top and height.
    fn rows_px(&self, y: f32, h: f32, cell: f32) -> (f32, f32) {
        match &self.rows {
            Some(rows) => (rows.px(y), rows.px(y + h) - rows.px(y)),
            None => (y * cell, h * cell),
        }
    }

    /// A visible panel's position and size in cells: where the cursor has
    /// it while dragged.
    pub(crate) fn panel_cells(&self, layout: &Layout, id: PanelId) -> Option<(f32, f32, f32, f32)> {
        let p = layout.panel(id)?;
        match self.editing.as_ref().and_then(|e| e.drag) {
            Some(d) if d.id == id => Some(self.drag_cells(&d, layout)),
            _ => Some((p.x, p.y, f32::from(p.w), f32::from(p.h))),
        }
    }

    /// The dragged panel's rectangle in cells, kept inside the grid.
    pub(crate) fn drag_cells(&self, d: &Drag, layout: &Layout) -> (f32, f32, f32, f32) {
        let cell = self.cell.max(1.);
        let cell_y = self.cell_y.unwrap_or(cell).max(1.);
        let dx = f32::from(d.now.x - d.start.x) / cell;
        let dy = f32::from(d.now.y - d.start.y);
        let (cols, rows) = (f32::from(layout.grid.cols), f32::from(layout.grid.rows));
        let (x, y, w, h) = d.from;
        // The edge that follows the cursor: the bottom one in a resize.
        let edge = if d.resize { y + h } else { y };
        let dy = match &self.rows {
            Some(map) => map.cells(map.px(edge) + dy) - edge,
            None => dy / cell_y,
        };
        if d.resize {
            let w = (w + dx).clamp(MIN_CELLS.min(w), (cols - x).max(1.));
            let h = (h + dy).clamp(MIN_CELLS.min(h), (rows - y).max(1.));
            (x, y, w, h)
        } else {
            let x = (x + dx).clamp(0., (cols - w).max(0.));
            let y = (y + dy).clamp(0., (rows - h).max(0.));
            (x, y, w, h)
        }
    }

    /// Where the dragged panel would land if dropped now.
    pub(crate) fn landing(&self, e: &Editing, d: &Drag) -> Landing {
        let (x, y, w, h) = self.drag_cells(d, e.editor.draft());
        if d.resize {
            e.editor.landing_for_resize(d.id, w, h)
        } else {
            e.editor.landing_for_move(d.id, x, y, !d.alt)
        }
    }

    pub(crate) fn begin_drag(
        &mut self,
        id: PanelId,
        resize: bool,
        ev: &MouseDownEvent,
        cx: &mut Context<Self>,
    ) {
        let Some(e) = &mut self.editing else { return };
        let Some(p) = e.editor.draft().panel(id) else {
            return;
        };
        e.drag = Some(Drag {
            id,
            resize,
            start: ev.position,
            now: ev.position,
            alt: ev.modifiers.alt,
            from: (p.x, p.y, f32::from(p.w), f32::from(p.h)),
        });
        e.refused = None;
        e.error = None;
        cx.stop_propagation();
        cx.notify();
    }

    pub(crate) fn on_drag_move(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(d) = self.editing.as_mut().and_then(|e| e.drag.as_mut()) else {
            return;
        };
        d.now = ev.position;
        d.alt = ev.modifiers.alt;
        // The release was missed (a click quicker than a frame, or let go
        // outside the window): drop where the button came up.
        if ev.pressed_button != Some(MouseButton::Left) {
            self.drop_dragged(ev.modifiers.alt);
        }
        cx.notify();
    }

    pub(crate) fn on_drop(&mut self, ev: &MouseUpEvent, cx: &mut Context<Self>) {
        self.drop_dragged(ev.modifiers.alt);
        cx.notify();
    }

    pub(crate) fn drop_dragged(&mut self, alt: bool) {
        let Some(mut d) = self.editing.as_mut().and_then(|e| e.drag.take()) else {
            return;
        };
        d.alt = alt;
        let landing = match &self.editing {
            Some(e) => self.landing(e, &d),
            None => return,
        };
        if let Some(e) = &mut self.editing {
            e.refused = e.editor.apply(&landing).err();
        }
    }

    /// What the edit bar has to say, if anything is wrong: a save that
    /// failed, why the panel being dragged (or the last one dropped) may
    /// not land, or a panel left too small to save.
    pub(crate) fn edit_warning(&self) -> Option<String> {
        let e = self.editing.as_ref()?;
        let live = e.drag.map(|d| self.landing(e, &d)).and_then(|l| l.refused);
        let small = match e.drag {
            Some(_) => None,
            None => e.editor.too_small().map(Refusal::TooSmall),
        };
        let said = live.as_ref().or(e.refused.as_ref()).or(small.as_ref());
        match (&e.error, said) {
            (Some(err), _) => Some(err.clone()),
            (None, Some(r)) => Some(refusal_text(&self.ui, r)),
            (None, None) => None,
        }
    }

    /// Where the panel being dragged would land.
    pub(crate) fn drag_landing(&self) -> Option<Landing> {
        let e = self.editing.as_ref()?;
        e.drag.map(|d| self.landing(e, &d))
    }

    /// The smallest size the edit session saves `id` at, in cells (a style
    /// sets it each frame: a cell follows the window).
    pub(crate) fn set_edit_minimum(&mut self, id: PanelId, w: u16, h: u16) {
        if let Some(e) = &mut self.editing {
            e.editor.set_minimum(id, w, h);
        }
    }

    /// The bar above the grid: hint or refusal, save and cancel.
    pub(crate) fn edit_bar(&self, width: f32, cx: &mut Context<Self>) -> Div {
        crate::focus::layer(crate::focus::PAGE, || self.edit_bar_body(width, cx))
    }

    fn edit_bar_body(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let (p, ui) = (self.palette, self.ui.clone());
        let th = &ui.theme;
        if self.editing.is_none() {
            return div();
        }
        let (text, warn) = match self.edit_warning() {
            Some(text) => (text, true),
            None if self.edit_keys_shown() => (ui.i18n.tr("layout-edit-keys"), false),
            None => (ui.i18n.tr("layout-edit-hint"), false),
        };
        let dragging = self.dragged_panel().is_some();
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(th.spacing.md))
            .w(px(width))
            .min_h(px(EDIT_BAR))
            .pb(px(th.spacing.sm))
            .relative()
            // A drag's refusals are shorter than the hint: the bar keeps
            // its height, so the grid under it stays put.
            .map(|d| {
                if dragging {
                    d.h(px(self.bar_h.get()))
                } else {
                    d.child(super::measure_height(self.bar_h.clone()))
                }
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(th.text_size.md))
                            .text_color(p.text)
                            .child(ui.i18n.tr("layout-edit-title")),
                    )
                    .child(
                        div()
                            .text_size(px(th.text_size.sm))
                            .text_color(if warn { p.grade_mistake } else { p.text_muted })
                            .child(text),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(px(th.spacing.sm))
                    .child(self.button(
                        "layout_edit_cancel",
                        ui.i18n.tr("layout-edit-cancel"),
                        false,
                        cx,
                        |this, cx| this.cancel_edit(cx),
                    ))
                    .child(self.button(
                        "layout_edit_save",
                        ui.i18n.tr("layout-edit-save"),
                        true,
                        cx,
                        |this, cx| this.save_edit(cx),
                    )),
            )
    }

    /// While editing: the dot grid under the panels and, during a drag,
    /// window-wide mouse listeners that move the dragged panel (the panels'
    /// covers take the hover, and the cursor may leave the grid).
    pub(crate) fn edit_grid(
        &self,
        grid: Div,
        layout: &Layout,
        cell: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        if self.editing.is_none() {
            return grid;
        }
        let dots = dot_grid(
            layout.grid.cols,
            (0..=layout.grid.rows)
                .map(|j| self.rows_px(f32::from(j), 0., cell).0)
                .collect(),
            cell,
            self.palette.border.into(),
        );
        self.drag_listeners(grid.child(dots), cx)
    }

    /// During a drag, window-wide mouse listeners that move the dragged
    /// panel and drop it.
    pub(crate) fn drag_listeners(&self, grid: Div, cx: &mut Context<Self>) -> Div {
        if self.dragged_panel().is_none() {
            return grid;
        }
        let this = cx.entity().downgrade();
        let listeners = canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let moved = this.clone();
                window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        moved.update(cx, |s, cx| s.on_drag_move(ev, cx)).ok();
                    }
                });
                let released = this.clone();
                window.on_mouse_event(move |ev: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble && ev.button == MouseButton::Left {
                        released.update(cx, |s, cx| s.on_drop(ev, cx)).ok();
                    }
                });
            },
        )
        .absolute()
        .size_0();
        grid.child(listeners)
    }

    /// The dashed outline of where the dragged panel will land, drawn over
    /// the panels; the refusal color when it may not land there.
    pub(crate) fn landing_outline(&self, cell: f32) -> Option<Div> {
        let e = self.editing.as_ref()?;
        let d = e.drag?;
        let (p, th) = (self.palette, &self.ui.theme);
        let l = self.landing(e, &d);
        let (top, height) = self.rows_px(l.y, f32::from(l.h), cell);
        let color = if l.allowed() {
            p.accent
        } else {
            p.grade_mistake
        };
        Some(
            div()
                .absolute()
                .left(px(l.x * cell))
                .top(px(top))
                .w(px(f32::from(l.w) * cell))
                .h(px(height))
                .rounded(px(th.radii.md))
                .border_2()
                .border_dashed()
                .border_color(color),
        )
    }

    /// `header`, the drag header of `id`, as a tab stop.
    pub(crate) fn edit_stop(&self, id: PanelId, header: Stateful<Div>) -> Stateful<Div> {
        match self.edit_focus.iter().find(|(p, _)| *p == id) {
            Some((_, h)) => header.stop(h),
            None => header,
        }
    }

    /// A key on the focused panel: the arrows move it by a cell, or resize
    /// it with Shift. What the rules refuse shows in the edit bar.
    pub(crate) fn edit_key(
        &mut self,
        id: PanelId,
        key: &str,
        resize: bool,
        cx: &mut Context<Self>,
    ) {
        let (dx, dy) = match key {
            "left" => (-1., 0.),
            "right" => (1., 0.),
            "up" => (0., -1.),
            "down" => (0., 1.),
            _ => return,
        };
        let Some(e) = self.editing.as_mut().filter(|e| e.drag.is_none()) else {
            return;
        };
        let Some(p) = e.editor.draft().panel(id) else {
            return;
        };
        e.error = None;
        let landing = if resize {
            let least = |v: f32| v.max(MIN_CELLS);
            let (w, h) = (f32::from(p.w), f32::from(p.h));
            e.editor
                .landing_for_resize(id, least(w + dx), least(h + dy))
        } else {
            e.editor.landing_for_move(id, p.x + dx, p.y + dy, true)
        };
        e.refused = e.editor.apply(&landing).err();
        cx.notify();
    }

    /// Whether a panel has the keyboard: the edit bar then says what the
    /// arrows do.
    pub(crate) fn edit_keys_shown(&self) -> bool {
        self.edit_focus
            .iter()
            .any(|(_, h)| crate::focus::is_focused(h))
    }

    /// The panel being dragged, drawn above the others.
    pub(crate) fn dragged_panel(&self) -> Option<PanelId> {
        self.editing.as_ref()?.drag.map(|d| d.id)
    }

    /// While editing, a panel's content is covered (no clicks reach it, but
    /// a long one still scrolls) and gets a drag header and a resize handle.
    /// The caller starts the content [`HEADER`] down.
    pub(crate) fn edit_chrome(
        &self,
        id: PanelId,
        panel: Div,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(e) = &self.editing else {
            return panel.into_any_element();
        };
        let (p, ui) = (self.palette, self.ui.clone());
        let th = &ui.theme;
        let dragged = e.drag.is_some_and(|d| d.id == id);
        let i = PanelId::ALL.iter().position(|q| *q == id).unwrap_or(0);
        panel
            .child(
                div()
                    .id(("layout_edit_cover", i))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(px(th.radii.md))
                    .border_2()
                    .border_color(if dragged { p.accent } else { p.border })
                    .block_mouse_except_scroll(),
            )
            .child(
                self.edit_stop(id, div().id(("layout_edit_header", i)))
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .h(px(HEADER))
                    .flex()
                    .items_center()
                    .px(px(th.spacing.sm))
                    .rounded_t(px(th.radii.md))
                    .bg(if dragged { p.accent } else { p.surface_raised })
                    .text_size(px(th.text_size.sm))
                    .text_color(if dragged { p.on_accent } else { p.text })
                    .cursor(if dragged {
                        CursorStyle::ClosedHand
                    } else {
                        CursorStyle::OpenHand
                    })
                    .child(ui.i18n.tr(&format!("layout-panel-{}", id.id())))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            this.begin_drag(id, false, ev, cx)
                        }),
                    ),
            )
            .child(
                div()
                    .id(("layout_edit_resize", i))
                    .absolute()
                    .right_0()
                    .bottom_0()
                    .w(px(HANDLE))
                    .h(px(HANDLE))
                    .rounded(px(th.radii.sm))
                    .bg(p.accent)
                    .cursor(CursorStyle::ResizeUpLeftDownRight)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            this.begin_drag(id, true, ev, cx)
                        }),
                    ),
            )
            .into_any_element()
    }
}

/// One dot per grid corner, painted in a single canvas pass.
fn dot_grid(cols: u16, rows: Vec<f32>, cell: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window, _| {
            const DOT: f32 = 2.;
            for i in 0..=cols {
                for &y in &rows {
                    let c = point(
                        bounds.origin.x + px(f32::from(i) * cell - DOT / 2.),
                        bounds.origin.y + px(y - DOT / 2.),
                    );
                    window.paint_quad(fill(Bounds::new(c, size(px(DOT), px(DOT))), color));
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// A refused drop, in words.
fn refusal_text(ui: &Ui, r: &Refusal) -> String {
    let i18n = &ui.i18n;
    match r {
        Refusal::Overlaps(other) => i18n.tr_args(
            "layout-edit-refused-overlap",
            &[(
                "panel",
                i18n.tr(&format!("layout-panel-{}", other.id())).into(),
            )],
        ),
        Refusal::LeavesGrid => i18n.tr("layout-edit-refused-grid"),
        Refusal::Empty => i18n.tr("layout-edit-refused-empty"),
        Refusal::TooSmall(panel) => i18n.tr_args(
            "layout-edit-refused-small",
            &[(
                "panel",
                i18n.tr(&format!("layout-panel-{}", panel.id())).into(),
            )],
        ),
        Refusal::NoSuchPanel | Refusal::Invalid(_) => i18n.tr("layout-edit-refused-invalid"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_stretch_only_for_the_panels_that_need_it() {
        let even = RowMap::new(27, 20., &[(0., 5., 90.)]);
        assert_eq!(even.height(), 540.);
        assert_eq!((even.px(5.), even.cells(100.)), (100., 5.));

        // Controls of 5 rows that need 150 px, and actions at the bottom
        // that need 130.
        let map = RowMap::new(27, 20., &[(0., 5., 150.), (22., 5., 130.)]);
        assert!((map.px(5.) - 150.).abs() < 0.01);
        // The rows between them keep their size.
        assert!((map.px(22.) - map.px(5.) - 340.).abs() < 0.01);
        assert!((map.height() - 620.).abs() < 0.01);
    }

    #[test]
    fn a_panel_off_the_grid_lines_gets_its_room() {
        let map = RowMap::new(27, 20., &[(3.25, 4., 200.)]);
        assert!((map.px(7.25) - map.px(3.25) - 200.).abs() < 0.01);
    }

    #[test]
    fn pixels_and_cells_go_both_ways() {
        let map = RowMap::new(27, 13., &[(0., 5., 226.), (22.5, 4., 90.)]);
        for i in 0..=108 {
            let y = i as f32 / 4.;
            assert!((map.cells(map.px(y)) - y).abs() < 0.001, "{y}");
        }
        // Past the edges: the grid's.
        assert_eq!(map.cells(-50.), 0.);
        assert_eq!(map.cells(5000.), 27.);
    }
}
