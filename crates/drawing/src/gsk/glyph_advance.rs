//! One glyph's text and its measured advance - the per-glyph
//! metric painters that lay text along curves (ring text,
//! tracked runs) compose.

use crate::cairo::FontKey;
use crate::cairo::ToyFont;
use cairo::Content;
use cairo::Context;
use cairo::RecordingSurface;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::Quantized;

/// The memoized advance table: (text, quantized size, font key)
/// -> glyphs. `for_text` callers carry `None` - embedding the
/// font in the key is their business; `for_font` keys the
/// `ToyFont` in.
type AdvanceCache = HashMap<(Box<str>, Quantized, Option<FontKey>), Rc<Vec<GlyphAdvance>>>;

thread_local! {
    /// The measured advances per (text, size, font) - unbounded
    /// like the path map was before capping; advances are tiny,
    /// one entry per distinct label.
    static ADVANCES: RefCell<AdvanceCache> = RefCell::new(HashMap::new());
}

/// One glyph's text and its measured horizontal advance.
#[derive(Debug, Clone)]
pub struct GlyphAdvance {
    /// The glyph's text - one `char` as a string, so the glyph can
    /// be re-pathed ([`super::PathShape::text`]) or re-measured.
    pub text: String,
    /// The horizontal advance `Context::text_extents` reported -
    /// the pen's step to the next glyph.
    pub advance: Distance<Pixels>,
}

impl GlyphAdvance {
    /// `text`'s per-glyph advances at `size`, memoized - the
    /// measuring `Context` setup is not free. `measure` selects
    /// the font/size on the provided scratch context and returns
    /// the glyph list (or `None`, making `fallback` the advance
    /// for every char - uniform widths, the positioning of a
    /// monospaced guess). The font stays out of the cache key -
    /// callers measuring on different faces at equal (text, size)
    /// collide; [`Self::for_font`] keys the font in.
    pub fn for_text(text: &str, size: Distance<Pixels>, fallback: Distance<Pixels>, measure: impl FnOnce(&Context) -> Option<Vec<Self>>) -> Rc<Vec<Self>> {
        Self::cached(text, size, None, fallback, measure)
    }

    /// `for_text` under a [`ToyFont`] - the font selection applies
    /// on the measuring context itself and rides the cache key as
    /// a [`FontKey`], so sibling painters on different faces
    /// cannot collide on (text, size). The fallback advance is
    /// `size * 0.6`.
    pub fn for_font(text: &str, font: &ToyFont) -> Rc<Vec<Self>> {
        let size = Distance::<Pixels>::new(font.size.as_f64());
        let fallback = size * 0.6;
        Self::cached(text, size, Some(FontKey::from(font)), fallback, |ctx| {
            font.apply(ctx);
            Some(
                text.chars()
                    .map(|ch| {
                        let text = ch.to_string();
                        let advance = ctx.text_extents(&text).map(|extents| Distance::new(extents.x_advance())).unwrap_or(fallback);
                        GlyphAdvance { text, advance }
                    })
                    .collect(),
            )
        })
    }

    /// The memoized core of `for_text`/`for_font` - `font` is
    /// `None` for callers that select their font inside `measure`
    /// (keyed on text and size alone) or `FontKey` for `for_font`.
    fn cached(
        text: &str,
        size: Distance<Pixels>,
        font: Option<FontKey>,
        fallback: Distance<Pixels>,
        measure: impl FnOnce(&Context) -> Option<Vec<Self>>,
    ) -> Rc<Vec<Self>> {
        let key = (Box::<str>::from(text), Quantized::from(size), font);
        ADVANCES.with(|advances| {
            if let Some(cached) = advances.borrow().get(&key) {
                return cached.clone();
            }
            let measured = RecordingSurface::create(Content::ColorAlpha, None)
                .ok()
                .and_then(|surface| Context::new(&surface).ok())
                .and_then(|ctx| measure(&ctx))
                .unwrap_or_else(|| {
                    text.chars()
                        .map(|ch| GlyphAdvance {
                            text: ch.to_string(),
                            advance: fallback,
                        })
                        .collect()
                });
            let measured = Rc::new(measured);
            advances.borrow_mut().insert(key, measured.clone());
            measured
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::FontSlant;
    use cairo::FontWeight;
    use std::cell::Cell;

    /// `for_text` keys on (text, size): the second lookup returns
    /// the same `Rc` and the `measure` closure never runs twice.
    #[test]
    fn for_text_memoizes_per_text_and_size() {
        let calls = Cell::new(0);
        let measure = |_: &Context| {
            calls.set(calls.get() + 1);
            Some(
                "ab".chars()
                    .map(|ch| GlyphAdvance {
                        text: ch.to_string(),
                        advance: Distance::new(4.0),
                    })
                    .collect(),
            )
        };
        let size = Distance::new(12.0);
        let first = GlyphAdvance::for_text("ab", size, Distance::new(3.0), measure);
        let second = GlyphAdvance::for_text("ab", size, Distance::new(3.0), measure);
        assert_eq!(calls.get(), 1);
        assert!(Rc::ptr_eq(&first, &second));
    }

    /// A `measure` that fails leaves every glyph on the fallback
    /// advance - uniform widths, the monospaced guess.
    #[test]
    fn for_text_falls_back_when_measure_fails() {
        let fallback = Distance::new(7.5);
        let glyphs = GlyphAdvance::for_text("abc", Distance::new(12.0), fallback, |_| None);
        assert_eq!(glyphs.len(), 3);
        assert_eq!(glyphs[1].text, "b");
        assert!(glyphs.iter().all(|glyph| glyph.advance == fallback));
    }

    /// Distinct (text, size) pairs each measure once - the memo
    /// table does not share across keys.
    #[test]
    fn for_text_separates_text_and_size() {
        let calls = Cell::new(0);
        for (text, size) in [("ab", 12.0), ("ab", 14.0), ("cd", 12.0)] {
            GlyphAdvance::for_text(text, Distance::new(size), Distance::new(3.0), |_: &Context| {
                calls.set(calls.get() + 1);
                None
            });
        }
        assert_eq!(calls.get(), 3);
    }

    /// `for_font` measures real toy-API extents headless - one
    /// advance per char - and memoizes on the `FontKey`.
    #[test]
    fn for_font_measures_and_memoizes() {
        let font = ToyFont::new("Sans", Pixels::new(12.0), FontSlant::Normal, FontWeight::Normal);
        let first = GlyphAdvance::for_font("ab", &font);
        let second = GlyphAdvance::for_font("ab", &font);
        assert_eq!(first.len(), 2);
        assert_eq!(first[0].text, "a");
        assert!(first.iter().all(|glyph| glyph.advance > Distance::ZERO));
        assert!(Rc::ptr_eq(&first, &second));
    }

    /// The font-less `for_text` namespace must not shadow
    /// `for_font`'s `FontKey`-keyed entries: seed (text, size,
    /// None) with an unmistakable fallback, then check `for_font`
    /// still returns measured advances, not the seeded 999s.
    #[test]
    fn for_font_does_not_collide_with_for_text() {
        let seeded_fallback = Distance::new(999.0);
        let size = Distance::new(12.0);
        let seeded = GlyphAdvance::for_text("T", size, seeded_fallback, |_| None);
        assert!(seeded.iter().all(|glyph| glyph.advance == seeded_fallback));
        let font = ToyFont::new("Sans", Pixels::new(12.0), FontSlant::Normal, FontWeight::Normal);
        let measured = GlyphAdvance::for_font("T", &font);
        assert!(measured.iter().all(|glyph| glyph.advance != seeded_fallback));
    }
}
