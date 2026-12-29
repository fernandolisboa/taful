//! Text that has to fit a place: one line that ends in an ellipsis, and how
//! wide a text is before it is laid out.

use std::cell::RefCell;
use std::sync::Arc;

use gpui::{App, Font, FontWeight, SharedString, Styled, TextSystem, px};

thread_local! {
    static SYSTEM: RefCell<Option<Arc<TextSystem>>> = const { RefCell::new(None) };
}

/// Keeps the text system at hand for [`width`]: the views' building blocks
/// (`felt::explanation` and the like) get no `App`.
pub fn init(cx: &App) {
    SYSTEM.with(|s| *s.borrow_mut() = Some(cx.text_system().clone()));
}

/// The width of `text` on one line, in pixels. Without a text system (unit
/// tests) it is an estimate.
pub fn width(text: &str, family: Option<&str>, weight: FontWeight, size: f32) -> f32 {
    SYSTEM.with(|s| match &*s.borrow() {
        Some(system) => {
            let font = Font {
                family: family.map_or_else(
                    // What a window without a family of its own draws with.
                    || gpui::TextStyle::default().font_family,
                    |f| SharedString::from(f.to_owned()),
                ),
                weight,
                ..gpui::font(SharedString::default())
            };
            let id = system.resolve_font(&font);
            text.chars()
                .map(|c| {
                    system
                        .advance(id, px(size), c)
                        .map_or(size * LETTER, |a| f32::from(a.width))
                })
                .sum()
        }
        None => text.chars().count() as f32 * size * LETTER,
    })
}

/// A letter's usual width, in ems.
const LETTER: f32 = 0.55;

/// The smallest text, in window pixels, of anything drawn smaller than it
/// was designed (a table fitted to a small window, a canvas scaled down).
pub const TEXT_FLOOR: f32 = 11.;

/// A drawing at this scale or more of its designed size is drawn as
/// designed, text and all: the styles' tables are a little under their
/// mockups' size in the window the mockups were made for (1600 × 900), and
/// nothing may move there.
const AS_DESIGNED: f32 = 0.88;

/// A text designed at `size` pixels in a drawing `k` times its designed
/// size. Down to [`AS_DESIGNED`] it follows the drawing. In a smaller one
/// it shrinks down to [`TEXT_FLOOR`] and no further (a design's own smaller
/// print is brought up to it); larger text stops a little above the floor,
/// so the small print still reads as smaller.
pub fn floored(size: f32, k: f32) -> f32 {
    if !floors(k) {
        return size * k;
    }
    let least = TEXT_FLOOR + ((size - 13.) * 0.5).clamp(0., 1.5);
    (size * k).max(least)
}

/// The scale at which a box is drawn to hold text of `size` in a drawing
/// at `k`: the drawing's, or the one [`floored`] stops the text at.
pub fn floor_scale(size: f32, k: f32) -> f32 {
    if !floors(k) {
        return k;
    }
    floored(size, k) / size
}

thread_local! {
    /// Set while a drawing that has no room for larger text is built.
    static CROWDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether text stops shrinking in a drawing at `k`: in one smaller than
/// designed, unless it is being built [`crowded`].
pub fn floors(k: f32) -> bool {
    k < AS_DESIGNED && !CROWDED.get()
}

/// Builds a drawing whose text follows its scale all the way down when
/// `on`: a table with more seats than fit around it at a readable size
/// stays a faithful miniature instead of a pile of boxes. The elements
/// have to take their sizes while `build` runs, not in a later paint.
pub fn crowded<R>(on: bool, build: impl FnOnce() -> R) -> R {
    let was = CROWDED.replace(on || CROWDED.get());
    let built = build();
    CROWDED.set(was);
    built
}

/// One line that ends in an ellipsis where its box ends. GPUI's `truncate`
/// measures the text once, at its full length, and never again: in a box
/// that turns out narrower the line is cut in the middle of a letter, with
/// no ellipsis. Text that may wrap is measured at every width.
pub trait OneLine: Styled + Sized {
    fn one_line(self) -> Self {
        self.whitespace_normal()
            .overflow_hidden()
            .line_clamp(1)
            .text_ellipsis()
    }
}

impl<E: Styled> OneLine for E {}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn small_drawings_keep_text_readable() {
        use super::{TEXT_FLOOR, crowded, floor_scale, floored};
        // At the designed size and above, nothing changes.
        assert_eq!(floored(12., 1.), 12.);
        assert_eq!(floored(12., 1.5), 18.);
        assert_eq!(floored(10., 1.), 10.);
        // Smaller, text stops at the floor, and larger text above it.
        assert_eq!(floored(10., 0.9), 9.);
        assert_eq!(floor_scale(13., 0.9), 0.9);
        // A crowded drawing is a miniature, text and all.
        crowded(true, || {
            assert_eq!(floored(12., 0.5), 6.);
            assert_eq!(floor_scale(12., 0.5), 0.5);
        });
        assert_eq!(floored(12., 0.5), 11.);
        assert_eq!(floored(12., 0.4), TEXT_FLOOR);
        assert_eq!(floored(10., 0.4), TEXT_FLOOR);
        assert_eq!(floored(30., 0.4), 12.5);
        assert!(floored(15., 0.4) > floored(13., 0.4));
        for size in [10., 10.5, 11.5, 12.5, 13., 17., 18., 24., 30.] {
            for k in [0.3, 0.45, 0.6, 0.8, 0.87] {
                assert!(floored(size, k) >= TEXT_FLOOR, "{size} at {k}");
            }
        }
        assert_eq!(floor_scale(25., 0.25), 0.5);
        assert_eq!(floor_scale(22., 0.8), 0.8);
        assert_eq!(floor_scale(10., 0.9), 0.9);
    }

    /// `truncate()` cuts text without an ellipsis in a box that turns out
    /// narrower than the text: use [`super::OneLine::one_line`].
    #[test]
    fn no_text_uses_gpui_truncate() {
        fn walk(dir: &Path, bad: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let path = e.unwrap().path();
                if path.is_dir() {
                    walk(&path, bad);
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap();
                for (i, line) in text.lines().enumerate() {
                    // In two parts, so this line is not a hit.
                    if line.contains(concat!(".trunc", "ate()")) {
                        bad.push(format!("{}:{}", path.display(), i + 1));
                    }
                }
            }
        }
        let mut bad = Vec::new();
        walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut bad);
        assert!(bad.is_empty(), "use `one_line`: {}", bad.join(", "));
    }
}
