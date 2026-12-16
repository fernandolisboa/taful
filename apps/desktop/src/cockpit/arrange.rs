//! Where Cockpit's panels go when the layout is not the designed one, and
//! while it is edited (D32): the layout's 48 × 27 grid stretched over the
//! pane under the strip, with the design's gaps between the panels.
//!
//! The cells are not square: the grid always fills the pane. A panel's
//! content has a smallest size in pixels (the stage and the numbers scale
//! with their panel down to a point), so a layout needs a pane of a
//! certain size; a pane that is shorter scrolls, and one that is narrower
//! stacks the panels as a small window does.

use taful_app::layout::{Layout, PanelId, Rect};

use super::kit::{self, HEAD};
use super::{eval, table};

/// The gaps between panels, as designed: across and down.
pub(super) const GAP: (f32, f32) = (kit::GAP, table::PANEL_GAP);

/// The smallest a panel is drawn, in pixels.
pub(super) fn least(id: PanelId) -> (f32, f32) {
    // The numbers at their smallest scale, inside the panel's border.
    let numbers = |h: f32| {
        (
            (eval::WIDTH - 2.) * eval::SCALES.0 + 2.,
            HEAD + h * eval::SCALES.0 + 2.,
        )
    };
    match id {
        PanelId::Table => (table::TABLE_MIN_W, table::TABLE_MIN_H),
        PanelId::Line => (table::TABLE_MIN_W, table::LINE_MIN_H),
        PanelId::Evaluation => numbers(eval::EVALUATION_H),
        PanelId::Range => numbers(eval::RANGE_H),
        // Classic's panels are not Cockpit's to place.
        PanelId::Controls | PanelId::Actions | PanelId::Explanation => (0., 0.),
    }
}

/// The grid over an area of the pane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Grid {
    /// The area's top-left corner.
    pub left: f32,
    pub top: f32,
    /// A cell's width and height. A panel is its cells less one gap.
    pub cell: (f32, f32),
}

impl Grid {
    /// The grid of `layout` over a `w` × `h` area at (`left`, `top`).
    pub fn new(layout: &Layout, left: f32, top: f32, w: f32, h: f32) -> Grid {
        let cols = f32::from(layout.grid.cols.max(1));
        let rows = f32::from(layout.grid.rows.max(1));
        Grid {
            left,
            top,
            cell: ((w + GAP.0) / cols, (h + GAP.1) / rows),
        }
    }

    /// The pixels of a panel at (`x`, `y`) that is `w` × `h` cells, on
    /// whole pixels so that panels side by side keep the same gap.
    pub fn rect(&self, (x, y, w, h): (f32, f32, f32, f32)) -> Rect {
        let left = (self.left + x * self.cell.0).round();
        let top = (self.top + y * self.cell.1).round();
        let right = (self.left + (x + w) * self.cell.0 - GAP.0).round();
        let bottom = (self.top + (y + h) * self.cell.1 - GAP.1).round();
        Rect {
            x: left,
            y: top,
            w: (right - left).max(0.),
            h: (bottom - top).max(0.),
        }
    }

    /// The smallest size of `id` in cells on this grid.
    pub fn least_cells(&self, id: PanelId) -> (u16, u16) {
        let (w, h) = least(id);
        let cells =
            |px: f32, gap: f32, cell: f32| ((px + gap) / cell.max(1.)).ceil().max(1.) as u16;
        (cells(w, GAP.0, self.cell.0), cells(h, GAP.1, self.cell.1))
    }
}

/// The smallest area in which every visible panel of `layout` is at least
/// its smallest size.
pub(super) fn needs(layout: &Layout) -> (f32, f32) {
    let cols = f32::from(layout.grid.cols.max(1));
    let rows = f32::from(layout.grid.rows.max(1));
    let (mut w, mut h) = (0.0f32, 0.0f32);
    for p in layout.panels.iter().filter(|p| p.visible) {
        let Some(id) = PanelId::parse(&p.id) else {
            continue;
        };
        let (least_w, least_h) = least(id);
        w = w.max((least_w + GAP.0) / f32::from(p.w.max(1)) * cols - GAP.0);
        h = h.max((least_h + GAP.1) / f32::from(p.h.max(1)) * rows - GAP.1);
    }
    (w, h)
}

#[cfg(test)]
mod tests {
    use taful_app::layout::PanelSet;

    use super::*;

    /// The area under the strip in the window the screen was designed at.
    const DESIGN: (f32, f32, f32, f32) = (14., 54., 1496., 784.);

    fn design(layout: &Layout) -> Grid {
        Grid::new(layout, DESIGN.0, DESIGN.1, DESIGN.2, DESIGN.3)
    }

    /// In the narrowest window that arranges panels (1280 wide; a short one
    /// scrolls down to what the layout needs) the default layout's panels
    /// are at their smallest size or larger.
    #[test]
    fn the_default_layout_fits_the_narrowest_window() {
        let layout = Layout::default_of(PanelSet::Cockpit);
        let (need_w, need_h) = needs(&layout);
        let w = 1280. - 76. - 2. * 14.;
        assert!(need_w <= w, "{need_w}");
        let grid = Grid::new(&layout, 14., 54., w, need_h.max(500.));
        for &id in PanelSet::Cockpit.panels() {
            let p = layout.panel(id).unwrap();
            let (min_w, min_h) = grid.least_cells(id);
            assert!(min_w <= p.w && min_h <= p.h, "{id:?} {min_w}x{min_h}");
        }
    }

    /// Opening the editor on the default layout keeps every panel within
    /// a few pixels of where the design has it (the range moves down by
    /// the gap it gets as a panel of its own).
    #[test]
    fn the_default_layout_is_the_design_on_the_grid() {
        let layout = Layout::default_of(PanelSet::Cockpit);
        let grid = design(&layout);
        let at = |id: PanelId| {
            let p = layout.panel(id).unwrap();
            grid.rect((p.x, p.y, f32::from(p.w), f32::from(p.h)))
        };
        let near = |r: Rect, x: f32, y: f32, w: f32, h: f32| {
            let off = [(r.x - x), (r.y - y), (r.w - w), (r.h - h)];
            assert!(off.iter().all(|d| d.abs() <= 6.), "{r:?}");
        };
        near(at(PanelId::Table), 14., 54., 900., 612.);
        near(at(PanelId::Line), 14., 676., 900., 162.);
        let (eval, range) = (at(PanelId::Evaluation), at(PanelId::Range));
        near(eval, 926., 54., 584., eval.h);
        assert_eq!((range.x, range.w), (eval.x, eval.w));
        assert_eq!(range.y + range.h, 838.);
        assert_eq!(range.y - (eval.y + eval.h), GAP.1);
        // The evaluation shows three actions without scrolling, and the
        // range is drawn at the design's size.
        assert!(eval.h >= HEAD + eval::EVALUATION_H + 2.);
        assert!(range.h >= HEAD + eval::RANGE_H + 2.);
        // Panels side by side are a gap apart.
        assert_eq!(
            eval.x - (at(PanelId::Table).x + at(PanelId::Table).w),
            GAP.0
        );
    }

    /// The default layout fits the smallest window that shows the panels
    /// side by side, so opening the editor there neither scrolls nor
    /// stacks.
    #[test]
    fn the_default_layout_fits_the_smallest_wide_window() {
        let layout = Layout::default_of(PanelSet::Cockpit);
        let (w, h) = needs(&layout);
        let pane = (
            1280. - super::super::frame::RAIL,
            720. - super::super::frame::BAR,
        );
        assert!(w <= pane.0 - 2. * kit::EDGE, "{w}");
        assert!(h <= pane.1 - table::PANELS_TOP - kit::EDGE, "{h}");
    }

    #[test]
    fn a_layout_needs_room_for_its_smallest_panel() {
        let mut layout = Layout::default_of(PanelSet::Cockpit);
        let (w0, h0) = needs(&layout);
        // A range squeezed into a corner needs a larger pane.
        let range = layout.panels.iter_mut().find(|p| p.id == "range").unwrap();
        (range.w, range.h) = (8, 6);
        let (w, h) = needs(&layout);
        assert!(w > w0 && h > h0);
        // In that area the panel is its smallest size, and the editor's
        // minimum there is the panel's cells.
        let grid = Grid::new(&layout, 0., 0., w + 1., h + 1.);
        let r = grid.rect((0., 0., 8., 6.));
        let (least_w, least_h) = least(PanelId::Range);
        assert!(
            (r.w - least_w).abs() <= 2. && (r.h - least_h).abs() <= 2.,
            "{r:?}"
        );
        assert_eq!(grid.least_cells(PanelId::Range), (8, 6));
        // On the design's grid the minimums leave room to rearrange.
        let d = design(&layout);
        let (tw, _) = d.least_cells(PanelId::Table);
        let (ew, _) = d.least_cells(PanelId::Evaluation);
        assert!(tw + ew < layout.grid.cols);
    }
}
