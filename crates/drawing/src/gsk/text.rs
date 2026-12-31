//! Text primitives on a [`Snapshot`] - the `append_*` siblings of
//! [`crate::cairo`]'s `draw_*_text` ops. Glyph outlines become
//! cached [`PathShape`]s; positions and rotation ride the snapshot
//! transform, so a painter switching backends keeps identical
//! layout.

use crate::cairo::GlyphStyle;
use crate::cairo::TextRing;
use crate::cairo::ToyFont;
use crate::gsk::AppendPrimitiveOps;
use crate::gsk::GlyphAdvance;
use crate::gsk::PathShape;
use gtk4::Snapshot;
use gtk4::gdk::RGBA;
use gtk4::graphene::Point;
use gtk4::gsk::FillRule;
use gtk4::gsk::LineJoin;
use gtk4::gsk::Stroke;
use gtk4::gsk::Transform;
use gtk4::prelude::SnapshotExt;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use std::f64::consts::FRAC_PI_2;

/// The `append_*` text primitives on a [`Snapshot`] - the GSK
/// counterparts of `CairoTarget`'s `draw_*_text` ops.
pub trait AppendTextOps {
    /// Curved text riding `ring`'s radius - coin-rim style: every
    /// glyph tangent with its top pointing outward, `ring.at`
    /// centers the span, `glyph_at` picks each glyph's ink and
    /// scale ([`GlyphStyle`]). `outline` strokes under the fill at
    /// `alpha * 0.9` - the node-side counterpart of
    /// `draw_ring_text`, mirroring its tracking/span/pen math.
    fn append_ring_text(
        &self,
        text: &str,
        ring: TextRing,
        font: &ToyFont,
        outline: Color<f64>,
        alpha: impl Into<Alpha>,
        glyph_at: impl Fn(usize) -> GlyphStyle,
    );
}

impl AppendTextOps for Snapshot {
    fn append_ring_text(
        &self,
        text: &str,
        ring: TextRing,
        font: &ToyFont,
        outline: Color<f64>,
        alpha: impl Into<Alpha>,
        glyph_at: impl Fn(usize) -> GlyphStyle,
    ) {
        let alpha = alpha.into();
        let glyphs = GlyphAdvance::for_font(text, font);
        if glyphs.is_empty() {
            return;
        }
        let size = Distance::<Pixels>::new(font.size.as_f64());
        let radius = ring.radius.as_f64();
        let tracking = size.as_f64() * 0.08;
        let span: f64 = glyphs.iter().map(|glyph| glyph.advance.as_f64() + tracking).sum::<f64>() - tracking;
        let stroke = Stroke::new((size.as_f64() * 0.09) as f32);
        stroke.set_line_join(LineJoin::Round);
        let mut cursor = ring.at.as_f64() - span / (2.0 * radius);
        for (index, glyph) in glyphs.iter().enumerate() {
            let theta = cursor + glyph.advance.as_f64() / (2.0 * radius);
            cursor += (glyph.advance.as_f64() + tracking) / radius;
            if glyph.text == " " {
                continue;
            }
            let style = glyph_at(index);
            let Some(path) = PathShape::font_text(&glyph.text, font, size * style.scale.as_f64()) else {
                continue;
            };
            let transform = Transform::new()
                .translate(&Point::new((ring.center.x + radius * theta.cos()) as f32, (ring.center.y + radius * theta.sin()) as f32))
                .rotate((theta + FRAC_PI_2).to_degrees() as f32);
            // The stroke paints under the fill - the outline idiom
            // `append_path`'s fill-then-stroke order cannot express.
            self.with_transform(&transform, |snapshot| {
                snapshot.append_stroke(&path, &stroke, &RGBA::from(outline.with_alpha(alpha * 0.9)));
                snapshot.append_fill(&path, FillRule::Winding, &RGBA::from(style.ink.with_alpha(alpha)));
            });
        }
    }
}
