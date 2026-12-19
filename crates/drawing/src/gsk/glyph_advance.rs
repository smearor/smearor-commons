//! One glyph's text and its measured advance - the per-glyph
//! metric painters that lay text along curves (ring text,
//! tracked runs) compose.

use cairo::Content;
use cairo::Context;
use cairo::RecordingSurface;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::Quantized;

/// The memoized advance table: (text, quantized size) -> glyphs.
type AdvanceCache = HashMap<(Box<str>, Quantized), Rc<Vec<GlyphAdvance>>>;

thread_local! {
    /// The measured advances per (text, size) - unbounded like the
    /// path map was before capping; advances are tiny, one entry
    /// per distinct label.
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
    /// monospaced guess).
    pub fn for_text(text: &str, size: Distance<Pixels>, fallback: Distance<Pixels>, measure: impl FnOnce(&Context) -> Option<Vec<Self>>) -> Rc<Vec<Self>> {
        let key = (Box::<str>::from(text), Quantized::from(size));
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
