//! [`cairo_path`] - builds a GSK path by replaying cairo path
//! construction on a recording surface - plus the path cache the
//! painters share: GSK tessellates a `gsk::Path` once per path
//! object, so re-creating identical geometry every frame forces
//! periodic re-tessellation stalls. Paths are built in local
//! coordinates and moved via the snapshot transform, so a cached
//! path serves every position.

use crate::cairo::FontKey;
use crate::cairo::ToyFont;
use crate::cairo::centered_text_path;
use crate::gsk::Quantized;
use cairo::Content;
use cairo::Context;
use cairo::RecordingSurface;
use gtk4::graphene::Point;
use gtk4::gsk::Path;
use gtk4::gsk::PathBuilder;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Star;
use smearor_commons_geometry::Vec2;
use std::cell::RefCell;
use std::collections::HashMap;

/// What a cached path describes - every builder tags its entry
/// with the parameters that shape it. Coordinates stay local;
/// positions travel on the transform, not in the key. The variants
/// double as the cache keys - `#[non_exhaustive]` keeps them
/// constructible only through the methods below.
#[non_exhaustive]
#[derive(Hash, PartialEq, Eq)]
pub enum PathShape {
    /// Circle at the origin - the key is the quantized radius.
    Circle(Quantized),
    /// A text run's glyph outlines at a font size - centered like
    /// the caller's extents centering.
    Text(Box<str>, Quantized),
    /// A text run's glyph outlines in a [`ToyFont`] selection at
    /// `size` - the text variant whose key carries the font
    /// ([`PathShape::Text`] assumes one face per (text, size)).
    FontText(Box<str>, FontKey, Quantized),
    /// An arc stroke's outline - center, radius, the two angles.
    Arc([Quantized; 5]),
    /// A closed wedge - center, radius, the two angles.
    Sector([Quantized; 5]),
    /// A regular star's outline at the origin - spike count, both
    /// radii and the first tip's bearing.
    Star([Quantized; 4]),
    /// A caller-defined shape - the parameter pack the caller's
    /// geometry depends on (see [`PathShape::custom`]).
    Custom(Box<[Quantized]>),
}

impl PathShape {
    /// `build`'s result memoized under `self` - `None` (a cairo
    /// failure) is never stored, so a transient error can't wedge
    /// the painter for good.
    fn cached(self, build: impl FnOnce() -> Option<Path>) -> Option<Path> {
        PATHS.with(|paths| {
            if let Some(path) = paths.borrow().get(&self) {
                return Some(path.clone());
            }
            let path = build()?;
            let mut paths = paths.borrow_mut();
            if paths.len() >= 1024 {
                paths.clear();
            }
            paths.insert(self, path.clone());
            Some(path)
        })
    }

    /// A circle of `radius` at the origin - quantized to eighth
    /// pixels, cached, and translated into place by the caller's
    /// snapshot transform.
    pub fn circle(radius: Distance<Pixels>) -> Option<Path> {
        Self::Circle(radius.into()).cached(|| {
            let builder = PathBuilder::new();
            builder.add_circle(&Point::new(0.0, 0.0), radius.as_f64() as f32);
            Some(builder.to_path())
        })
    }

    /// `key_text`'s outlines cached per (text, font size) - the
    /// memoized form of a glyph-path builder: the recording surface
    /// and font lookups run once per distinct label. `build`
    /// performs the font selection, sizing and `text_path` on the
    /// context.
    pub fn text(key_text: &str, size: Distance<Pixels>, build: impl FnOnce(&Context)) -> Option<Path> {
        Self::Text(key_text.into(), size.into()).cached(|| cairo_path(build))
    }

    /// `text`'s glyph outlines in `font` at `size`, centered on the
    /// origin like [`centered_text_path`] - memoized per
    /// (text, font, size): unlike [`PathShape::text`], the font
    /// selection rides the key, so sibling painters on different
    /// faces cannot collide. `size` diverges from `font.size` when
    /// a caller scales single glyphs (ring text's per-glyph
    /// [`GlyphStyle`](crate::GlyphStyle)).
    pub fn font_text(text: &str, font: &ToyFont, size: Distance<Pixels>) -> Option<Path> {
        Self::FontText(text.into(), FontKey::from(font), size.into()).cached(|| {
            cairo_path(|ctx| {
                font.apply(ctx);
                ctx.set_font_size(size.as_f64());
                centered_text_path(ctx, text);
            })
        })
    }

    /// `cairo_path` memoized on the arc's parameters - for strokes
    /// whose angles and radius never move between frames.
    pub fn arc(center: Vec2<Pixels>, radius: Distance<Pixels>, a0: RotationRad, a1: RotationRad) -> Option<Path> {
        let shape = Self::Arc([center.x.into(), center.y.into(), radius.into(), a0.into(), a1.into()]);
        shape.cached(|| cairo_path(move |ctx| ctx.arc(center.x, center.y, radius.as_f64(), a0.as_f64(), a1.as_f64())))
    }

    /// The wedge `a0..a1` around `center` - an arc plus the lines
    /// back to the center, as one closed path, memoized on its
    /// parameters.
    pub fn sector(center: Vec2<Pixels>, radius: Distance<Pixels>, a0: RotationRad, a1: RotationRad) -> Option<Path> {
        let shape = Self::Sector([center.x.into(), center.y.into(), radius.into(), a0.into(), a1.into()]);
        shape.cached(|| {
            cairo_path(move |ctx| {
                ctx.move_to(center.x, center.y);
                ctx.arc(center.x, center.y, radius.as_f64(), a0.as_f64(), a1.as_f64());
                ctx.close_path();
            })
        })
    }

    /// A regular star's outline at the origin - `spikes` tips on
    /// `outer` alternating with valleys on `inner`, the first tip
    /// aimed at `angle` (the symmetric [`Star`] silhouette).
    /// Translate via the snapshot transform, like
    /// [`PathShape::circle`].
    pub fn star(star: &Star<Pixels>) -> Option<Path> {
        Self::Star([star.spikes.into(), star.outer.into(), star.inner.into(), star.angle.into()]).cached(|| {
            cairo_path(|ctx| {
                let vertices = star.vertices();
                let Some(first) = vertices.first() else { return };
                ctx.move_to(first.x, first.y);
                for vertex in &vertices[1..] {
                    ctx.line_to(vertex.x, vertex.y);
                }
                ctx.close_path();
            })
        })
    }

    /// `cairo_path` memoized under `parts` - the extension point
    /// for painters whose cache key is not a named shape: pack
    /// every parameter the geometry depends on (each `impl
    /// Into<Quantized>`: floats and unit-tagged scalars snap to
    /// eighth pixels, integers pass through), and `build` performs
    /// the cairo path construction.
    pub fn custom(parts: &[Quantized], build: impl FnOnce(&Context)) -> Option<Path> {
        Self::Custom(parts.into()).cached(|| cairo_path(build))
    }
}

thread_local! {
    /// The geometry the frame painters reuse. Bounded: on overflow
    /// the cache flushes - stale entries from a resized scene age
    /// out instead of accumulating.
    static PATHS: RefCell<HashMap<PathShape, Path>> = RefCell::new(HashMap::new());
}

/// The [`Path`] resulting from `build`'s cairo calls on a
/// recording surface - `arc`, `text_path` and polylines keep the
/// exact geometry (and direction) a cairo rasterizer emits, so a
/// GSK painter and a cairo backend cannot drift apart on arc
/// direction or glyph outlines. `None` when cairo fails.
pub fn cairo_path(build: impl FnOnce(&Context)) -> Option<Path> {
    let surface = RecordingSurface::create(Content::ColorAlpha, None).ok()?;
    let ctx = Context::new(&surface).ok()?;
    build(&ctx);
    let path = ctx.copy_path().ok()?;
    let builder = PathBuilder::new();
    builder.add_cairo_path(&path);
    Some(builder.to_path())
}
