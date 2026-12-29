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
