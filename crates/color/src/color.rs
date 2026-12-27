use crate::Alpha;
use crate::CssNamedColor;
use crate::HexColor;
use crate::Luminance;
use crate::LuminanceWeights;
use crate::ParseColorError;
use crate::function_color;
use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// Generic RGBA color with four components of type `T`.
///
/// Use `Color<f64>` or `Color<f32>` for normalized channel values in
/// `[0.0, 1.0]` (CSS/GTK/cairo operations) and `Color<u8>` for
/// pixel-native channel values in `[0, 255]` (software rendering).
///
/// Conversions between the instantiations are provided via `From`/`Into`.
/// Parsing and formatting use `FromStr`/`Display`. Parsing accepts all
/// common hex forms (`#RGB`, `#RGBA`, `#RRGGBB` and `#RRGGBBAA` - the
/// leading `#` is mandatory, see [`HexColor`]) and the CSS Color Level 4
/// named colors (`"red"`, `"rebeccapurple"`, `"transparent"`, ASCII
/// case-insensitive, see [`CssNamedColor`]).
///
/// Semantic color types (`FigureColor`, `LineColor`, `PawnColor`, ...)
/// stay in consumer crates as thin newtype wrappers around `Color<T>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color<T> {
    /// Red component.
    pub r: T,
    /// Green component.
    pub g: T,
    /// Blue component.
    pub b: T,
    /// Alpha component.
    pub a: T,
}

// ---------------------------------------------------------------------------
// Color<f64> — normalized channels for CSS/GTK operations
// ---------------------------------------------------------------------------

impl Color<f64> {
    /// Creates a new opaque color from RGB components (alpha = 1.0).
    pub const fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// Creates a new color from RGBA components.
    pub const fn new_rgba(r: f64, g: f64, b: f64, a: f64) -> Self {
        Self { r, g, b, a }
    }

    /// Black.
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0);

    /// White.
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0);

    /// Pure red - the maximum `r` channel.
    pub const RED: Self = Self::new(1.0, 0.0, 0.0);

    /// Pure green - the maximum `g` channel.
    pub const GREEN: Self = Self::new(0.0, 1.0, 0.0);

    /// Pure blue - the maximum `b` channel.
    pub const BLUE: Self = Self::new(0.0, 0.0, 1.0);

    /// The perceived luminance with custom `weights` (0.0-1.0).
    pub fn luminance(&self, weights: LuminanceWeights) -> Luminance {
        Luminance::new(self.r * weights.r + self.g * weights.g + self.b * weights.b)
    }

    /// The perceived luminance with ITU-R BT.709 weights (0.0-1.0).
    pub fn luminance_709(&self) -> Luminance {
        self.luminance(LuminanceWeights::REC_709)
    }

    /// The perceived luminance with ITU-R BT.601 weights (0.0-1.0).
    pub fn luminance_601(&self) -> Luminance {
        self.luminance(LuminanceWeights::REC_601)
    }

    /// Linear blend toward `other` by `t` (0 = self, 1 = other).
    /// All four channels are interpolated; `t` is clamped to `[0, 1]`.
    pub fn lerp(&self, other: &Self, t: f64) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }

    /// Porter-Duff `over` with the alpha carried by both colors:
    /// `self` composited over `under`. The sibling of `Color<u8>::alpha_over`,
    /// which instead takes an external coverage alpha - here the source's
    /// own alpha channel decides how much it covers (GLSL `alphaOver`
    /// semantics for straight-alpha shader compositing).
    ///
    /// `out.a = src.a + dst.a * (1 - src.a)`; channels are weighted by
    /// their own alpha, unpremultiplied by `out.a`. A fully transparent
    /// pair yields transparent black.
    pub fn alpha_over(&self, under: &Self) -> Self {
        let out_a = self.a + under.a * (1.0 - self.a);
        if out_a < 1e-6 {
            return Self::new_rgba(0.0, 0.0, 0.0, 0.0);
        }
        let blend = |s: f64, d: f64| (s * self.a + d * under.a * (1.0 - self.a)) / out_a;
        Self::new_rgba(blend(self.r, under.r), blend(self.g, under.g), blend(self.b, under.b), out_a)
    }

    /// The color scaled so its largest channel is `1.0` - the
    /// brightest displayable color at this hue ratio (the gamut
    /// edge). Black stays black.
    pub fn normalized(&self) -> Self {
        let max = self.r.max(self.g).max(self.b);
        if max <= 0.0 {
            *self
        } else {
            Self::new(self.r / max, self.g / max, self.b / max)
        }
    }

    /// Lightens the color by blending each channel toward white by
    /// `factor` (0 = unchanged, 1 = white). Alpha is preserved.
    pub fn lighten(&self, factor: f64) -> Self {
        let factor = factor.clamp(0.0, 1.0);
        Self {
            r: self.r + (1.0 - self.r) * factor,
            g: self.g + (1.0 - self.g) * factor,
            b: self.b + (1.0 - self.b) * factor,
            a: self.a,
        }
    }

    /// Darkens the color by blending each channel toward black by
    /// `factor` (0 = unchanged, 1 = black). Alpha is preserved.
    pub fn darken(&self, factor: f64) -> Self {
        let factor = factor.clamp(0.0, 1.0);
        Self {
            r: self.r * (1.0 - factor),
            g: self.g * (1.0 - factor),
            b: self.b * (1.0 - factor),
            a: self.a,
        }
    }

    /// Adds `amount` to every color channel - an additive lift,
    /// unlike [`Self::lighten`]'s blend toward white. Channels are
    /// not clamped; use [`Self::clamp`] when the result must stay in
    /// `[0, 1]`.
    pub fn brighten(&self, amount: f64) -> Self {
        Self {
            r: self.r + amount,
            g: self.g + amount,
            b: self.b + amount,
            a: self.a,
        }
    }

    /// The color lifted to at least `min` luminance (BT.709) by
    /// blending toward white - dark colors stay readable on dark
    /// backgrounds. Alpha is preserved.
    pub fn with_min_luminance(&self, min: impl Into<Luminance>) -> Self {
        let min = min.into();
        let luminance = self.luminance_709();
        if luminance >= min {
            return *self;
        }
        self.lighten((min - luminance) / (Luminance::MAX - luminance))
    }

    /// Clamps all four channels to `[0.0, 1.0]`.
    pub fn clamp(&self) -> Self {
        Self {
            r: self.r.clamp(0.0, 1.0),
            g: self.g.clamp(0.0, 1.0),
            b: self.b.clamp(0.0, 1.0),
            a: self.a.clamp(0.0, 1.0),
        }
    }

    /// The color with its alpha channel replaced by `alpha` - for
    /// fades driven by an external opacity (disabled state, hover
    /// highlight) rather than the color's own alpha.
    pub fn with_alpha(&self, alpha: impl Into<Alpha>) -> Self {
        Self::new_rgba(self.r, self.g, self.b, alpha.into().as_f64())
    }

    /// The color with its alpha channel scaled by `factor` (0.0-1.0) -
    /// relative dimming that keeps the color's own alpha. Unlike
    /// [`Self::with_alpha`], a faded color stays faded when the slot
    /// already carries transparency.
    pub fn fade(&self, factor: impl Into<Alpha>) -> Self {
        Self::new_rgba(self.r, self.g, self.b, self.a * factor.into().as_f64())
    }
    /// The color with its alpha forced fully opaque - `self`'s
    /// channels kept, transparency dropped (the `Alpha::OPAQUE`
    /// special case of [`Self::with_alpha`]).
    pub fn opaque(&self) -> Self {
        self.with_alpha(Alpha::OPAQUE)
    }
    /// The color with its alpha forced fully transparent - `self`'s
    /// channels kept, opacity dropped (the `Alpha::TRANSPARENT`
    /// counterpart of [`Self::opaque`]).
    pub fn transparent(&self) -> Self {
        self.with_alpha(Alpha::TRANSPARENT)
    }
}

// ---------------------------------------------------------------------------
// Color<f32> — normalized channels for GTK/GDK operations
// ---------------------------------------------------------------------------

impl Color<f32> {
    /// Creates a new opaque color from RGB components (alpha = 1.0).
    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// Creates a new color from RGBA components.
    pub const fn new_rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Black.
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0);

    /// White.
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0);

    /// Pure red - the maximum `r` channel.
    pub const RED: Self = Self::new(1.0, 0.0, 0.0);

    /// Pure green - the maximum `g` channel.
    pub const GREEN: Self = Self::new(0.0, 1.0, 0.0);

    /// Pure blue - the maximum `b` channel.
    pub const BLUE: Self = Self::new(0.0, 0.0, 1.0);

    /// The perceived luminance with custom `weights` (0.0-1.0).
    pub fn luminance(&self, weights: LuminanceWeights) -> Luminance {
        Luminance::new(f64::from(self.r) * weights.r + f64::from(self.g) * weights.g + f64::from(self.b) * weights.b)
    }

    /// The perceived luminance with ITU-R BT.709 weights (0.0-1.0).
    pub fn luminance_709(&self) -> Luminance {
        self.luminance(LuminanceWeights::REC_709)
    }

    /// The perceived luminance with ITU-R BT.601 weights (0.0-1.0).
    pub fn luminance_601(&self) -> Luminance {
        self.luminance(LuminanceWeights::REC_601)
    }

    /// Linear blend toward `other` by `t` (0 = self, 1 = other).
    /// All four channels are interpolated; `t` is clamped to `[0, 1]`.
    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }

    /// The color scaled so its largest channel is `1.0` - the
    /// brightest displayable color at this hue ratio (the gamut
    /// edge). Black stays black.
    pub fn normalized(&self) -> Self {
        let max = self.r.max(self.g).max(self.b);
        if max <= 0.0 {
            *self
        } else {
            Self::new(self.r / max, self.g / max, self.b / max)
        }
    }

    /// Lightens the color by blending each channel toward white by
    /// `factor` (0 = unchanged, 1 = white). Alpha is preserved.
    pub fn lighten(&self, factor: f32) -> Self {
        let factor = factor.clamp(0.0, 1.0);
        Self {
            r: self.r + (1.0 - self.r) * factor,
            g: self.g + (1.0 - self.g) * factor,
            b: self.b + (1.0 - self.b) * factor,
            a: self.a,
        }
    }

    /// Darkens the color by blending each channel toward black by
    /// `factor` (0 = unchanged, 1 = black). Alpha is preserved.
    pub fn darken(&self, factor: f32) -> Self {
        let factor = factor.clamp(0.0, 1.0);
        Self {
            r: self.r * (1.0 - factor),
            g: self.g * (1.0 - factor),
            b: self.b * (1.0 - factor),
            a: self.a,
        }
    }

    /// Adds `amount` to every color channel - an additive lift,
    /// unlike [`Self::lighten`]'s blend toward white. Channels are
    /// not clamped; use [`Self::clamp`] when the result must stay in
    /// `[0, 1]`.
    pub fn brighten(&self, amount: f32) -> Self {
        Self {
            r: self.r + amount,
            g: self.g + amount,
            b: self.b + amount,
            a: self.a,
        }
    }

    /// The color lifted to at least `min` luminance (BT.709) by
    /// blending toward white - dark colors stay readable on dark
    /// backgrounds. Alpha is preserved.
    pub fn with_min_luminance(&self, min: impl Into<Luminance>) -> Self {
        let min = min.into();
        let luminance = self.luminance_709();
        if luminance >= min {
            return *self;
        }
        self.lighten(((min - luminance) / (Luminance::MAX - luminance)) as f32)
    }

    /// Clamps all four channels to `[0.0, 1.0]`.
    pub fn clamp(&self) -> Self {
        Self {
            r: self.r.clamp(0.0, 1.0),
            g: self.g.clamp(0.0, 1.0),
            b: self.b.clamp(0.0, 1.0),
            a: self.a.clamp(0.0, 1.0),
        }
    }

    /// The color with its alpha channel replaced by `alpha` - for
    /// fades driven by an external opacity (disabled state, hover
    /// highlight) rather than the color's own alpha.
    pub fn with_alpha(&self, alpha: impl Into<Alpha>) -> Self {
        Self::new_rgba(self.r, self.g, self.b, alpha.into().as_f32())
    }

    /// The color with its alpha channel scaled by `factor` (0.0-1.0) -
    /// relative dimming that keeps the color's own alpha. Unlike
    /// [`Self::with_alpha`], a faded color stays faded when the slot
    /// already carries transparency.
    pub fn fade(&self, factor: impl Into<Alpha>) -> Self {
        Self::new_rgba(self.r, self.g, self.b, self.a * factor.into().as_f32())
    }
    /// The color with its alpha forced fully opaque - `self`'s
    /// channels kept, transparency dropped (the `Alpha::OPAQUE`
    /// special case of [`Self::with_alpha`]).
    pub fn opaque(&self) -> Self {
        self.with_alpha(Alpha::OPAQUE)
    }
    /// The color with its alpha forced fully transparent - `self`'s
    /// channels kept, opacity dropped (the `Alpha::TRANSPARENT`
    /// counterpart of [`Self::opaque`]).
    pub fn transparent(&self) -> Self {
        self.with_alpha(Alpha::TRANSPARENT)
    }
}

// ---------------------------------------------------------------------------
// Color<u8> — pixel-native color for software rendering
// ---------------------------------------------------------------------------

impl Color<u8> {
    /// Creates a new opaque color from RGB components (alpha = 255).
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Creates a new color from RGBA components.
    pub const fn new_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Black.
    pub const BLACK: Self = Self::new(0, 0, 0);

    /// White.
    pub const WHITE: Self = Self::new(255, 255, 255);

    /// Pure red - the maximum `r` channel.
    pub const RED: Self = Self::new(255, 0, 0);

    /// Pure green - the maximum `g` channel.
    pub const GREEN: Self = Self::new(0, 255, 0);

    /// Pure blue - the maximum `b` channel.
    pub const BLUE: Self = Self::new(0, 0, 255);

    /// Creates an opaque color from a packed `0xRRGGBB` value -
    /// `const`-usable, e.g. in `static_palette!` definitions.
    pub const fn from_rgb_u32(value: u32) -> Self {
        Self {
            r: ((value >> 16) & 0xFF) as u8,
            g: ((value >> 8) & 0xFF) as u8,
            b: (value & 0xFF) as u8,
            a: 255,
        }
    }

    /// Creates a color from a packed `0xRRGGBBAA` value -
    /// `const`-usable, e.g. in `static_palette!` definitions.
    pub const fn from_rgba_u32(value: u32) -> Self {
        Self {
            r: ((value >> 24) & 0xFF) as u8,
            g: ((value >> 16) & 0xFF) as u8,
            b: ((value >> 8) & 0xFF) as u8,
            a: (value & 0xFF) as u8,
        }
    }

    /// Porter-Duff "over" compositing: `self` modulated to the effective
    /// alpha `alpha` blended on top of `dst`. Rasterizers use `alpha` to
    /// fold per-pixel coverage into the source color's own alpha.
    /// Returns fully transparent when the combined alpha is negligible.
    pub fn alpha_over(&self, dst: &Self, alpha: impl Into<Alpha>) -> Self {
        let src_alpha = alpha.into().as_f32();
        let dst_alpha = Alpha::from(dst.a).as_f32();
        let out_alpha = src_alpha + dst_alpha * (1.0 - src_alpha);
        if out_alpha < 0.001 {
            return Self::default();
        }
        let blend = |s: u8, d: u8| ((s as f32 * src_alpha + d as f32 * dst_alpha * (1.0 - src_alpha)) / out_alpha).round() as u8;
        Self::new_rgba(blend(self.r, dst.r), blend(self.g, dst.g), blend(self.b, dst.b), (out_alpha * 255.0).round() as u8)
    }

    /// The color with its alpha channel replaced by `alpha` - for
    /// fades driven by an external opacity (disabled state, hover
    /// highlight) rather than the color's own alpha.
    pub fn with_alpha(&self, alpha: impl Into<Alpha>) -> Self {
        Self::new_rgba(self.r, self.g, self.b, alpha.into().as_u8())
    }

    /// The color with its alpha channel scaled by `factor` (0.0-1.0) -
    /// relative dimming that keeps the color's own alpha. Unlike
    /// [`Self::with_alpha`], a faded color stays faded when the slot
    /// already carries transparency.
    pub fn fade(&self, factor: impl Into<Alpha>) -> Self {
        Self::new_rgba(self.r, self.g, self.b, (Alpha::from(self.a) * factor.into().as_f64()).as_u8())
    }
    /// The color with its alpha forced fully opaque - `self`'s
    /// channels kept, transparency dropped (the `Alpha::OPAQUE`
    /// special case of [`Self::with_alpha`]).
    pub fn opaque(&self) -> Self {
        self.with_alpha(Alpha::OPAQUE)
    }
    /// The color with its alpha forced fully transparent - `self`'s
    /// channels kept, opacity dropped (the `Alpha::TRANSPARENT`
    /// counterpart of [`Self::opaque`]).
    pub fn transparent(&self) -> Self {
        self.with_alpha(Alpha::TRANSPARENT)
    }

    /// The perceived luminance with custom `weights` (0.0-1.0).
    ///
    /// Computed via the normalized `f64` channels.
    pub fn luminance(&self, weights: LuminanceWeights) -> Luminance {
        Color::<f64>::from(*self).luminance(weights)
    }

    /// The perceived luminance with ITU-R BT.709 weights (0.0-1.0).
    pub fn luminance_709(&self) -> Luminance {
        Color::<f64>::from(*self).luminance_709()
    }

    /// The perceived luminance with ITU-R BT.601 weights (0.0-1.0).
    pub fn luminance_601(&self) -> Luminance {
        Color::<f64>::from(*self).luminance_601()
    }

    /// Linear blend toward `other` by `t` (0 = self, 1 = other), via
    /// the normalized `f64` channels. All four channels are
    /// interpolated; `t` is clamped to `[0, 1]`.
    pub fn lerp(&self, other: &Self, t: f64) -> Self {
        Self::from(Color::<f64>::from(*self).lerp(&Color::<f64>::from(*other), t))
    }

    /// Lightens the color by blending each channel toward white by
    /// `factor` (0 = unchanged, 1 = white). Alpha is preserved.
    pub fn lighten(&self, factor: f64) -> Self {
        Self::from(Color::<f64>::from(*self).lighten(factor))
    }

    /// Darkens the color by blending each channel toward black by
    /// `factor` (0 = unchanged, 1 = black). Alpha is preserved.
    pub fn darken(&self, factor: f64) -> Self {
        Self::from(Color::<f64>::from(*self).darken(factor))
    }

    /// Adds `amount` (in normalized channel units, `1.0` = full
    /// range) to every color channel - an additive lift, unlike
    /// [`Self::lighten`]'s blend toward white. Out-of-range results
    /// saturate at the channel bounds.
    pub fn brighten(&self, amount: f64) -> Self {
        Self::from(Color::<f64>::from(*self).brighten(amount).clamp())
    }

    /// The color lifted to at least `min` luminance (BT.709) by
    /// blending toward white - dark colors stay readable on dark
    /// backgrounds. Alpha is preserved.
    pub fn with_min_luminance(&self, min: impl Into<Luminance>) -> Self {
        Self::from(Color::<f64>::from(*self).with_min_luminance(min))
    }

    /// The squared Euclidean distance to `other` over the RGB
    /// channels (alpha ignored).
    ///
    /// Squared distances are monotone with true distances - suitable
    /// for nearest-color comparisons without a square root.
    pub const fn squared_rgb_distance(&self, other: &Self) -> u32 {
        let r = self.r as i32 - other.r as i32;
        let g = self.g as i32 - other.g as i32;
        let b = self.b as i32 - other.b as i32;
        (r * r + g * g + b * b) as u32
    }
}

impl Default for Color<f64> {
    /// Fully transparent black.
    fn default() -> Self {
        Self::new_rgba(0.0, 0.0, 0.0, 0.0)
    }
}

impl Default for Color<f32> {
    /// Fully transparent black.
    fn default() -> Self {
        Self::new_rgba(0.0, 0.0, 0.0, 0.0)
    }
}

impl Default for Color<u8> {
    /// Fully transparent black.
    fn default() -> Self {
        Self::new_rgba(0, 0, 0, 0)
    }
}

// ---------------------------------------------------------------------------
// Parsing / formatting trait implementations
// ---------------------------------------------------------------------------

impl FromStr for Color<f64> {
    type Err = ParseColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Color::<u8>::from_str(s)?.into())
    }
}

impl FromStr for Color<f32> {
    type Err = ParseColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Color::<u8>::from_str(s)?.into())
    }
}

/// Parses a `#`-prefixed hex color, a functional `rgb()`/`rgba()`/
/// `hsl()`/`hsla()` notation or a CSS named color.
impl FromStr for Color<u8> {
    type Err = ParseColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.starts_with('#') {
            return s.parse::<HexColor>().map(HexColor::into_color);
        }
        if function_color::is_function_notation(s) {
            return function_color::parse_function(s).map(Color::<u8>::from);
        }
        s.parse::<CssNamedColor>()
            .map(Self::from)
            .map_err(|_| ParseColorError::InvalidColor { input: s.into() })
    }
}

impl Display for Color<f64> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        HexColor::from(Color::<u8>::from(*self)).fmt(f)
    }
}

impl Display for Color<f32> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        HexColor::from(Color::<u8>::from(*self)).fmt(f)
    }
}

impl Display for Color<u8> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        HexColor::from(*self).fmt(f)
    }
}

// ---------------------------------------------------------------------------
// Cross-type conversions
// ---------------------------------------------------------------------------

impl From<[u8; 4]> for Color<u8> {
    fn from(c: [u8; 4]) -> Self {
        Self {
            r: c[0],
            g: c[1],
            b: c[2],
            a: c[3],
        }
    }
}

impl From<Color<u8>> for [u8; 4] {
    fn from(c: Color<u8>) -> Self {
        [c.r, c.g, c.b, c.a]
    }
}

impl From<Color<u8>> for Color<f64> {
    fn from(c: Color<u8>) -> Self {
        Self {
            r: c.r as f64 / 255.0,
            g: c.g as f64 / 255.0,
            b: c.b as f64 / 255.0,
            a: c.a as f64 / 255.0,
        }
    }
}

impl From<Color<f64>> for Color<u8> {
    fn from(c: Color<f64>) -> Self {
        Self {
            r: (c.r * 255.0).round() as u8,
            g: (c.g * 255.0).round() as u8,
            b: (c.b * 255.0).round() as u8,
            a: (c.a * 255.0).round() as u8,
        }
    }
}

impl From<Color<u8>> for Color<f32> {
    fn from(c: Color<u8>) -> Self {
        Self {
            r: c.r as f32 / 255.0,
            g: c.g as f32 / 255.0,
            b: c.b as f32 / 255.0,
            a: c.a as f32 / 255.0,
        }
    }
}

impl From<Color<f32>> for Color<u8> {
    fn from(c: Color<f32>) -> Self {
        Self {
            r: (c.r * 255.0).round() as u8,
            g: (c.g * 255.0).round() as u8,
            b: (c.b * 255.0).round() as u8,
            a: (c.a * 255.0).round() as u8,
        }
    }
}

impl From<Color<f32>> for Color<f64> {
    fn from(c: Color<f32>) -> Self {
        Self {
            r: c.r as f64,
            g: c.g as f64,
            b: c.b as f64,
            a: c.a as f64,
        }
    }
}

impl From<Color<f64>> for Color<f32> {
    fn from(c: Color<f64>) -> Self {
        Self {
            r: c.r as f32,
            g: c.g as f32,
            b: c.b as f32,
            a: c.a as f32,
        }
    }
}

// ---------------------------------------------------------------------------
// Serde — canonical wire format is the hex string `"#rrggbb(aa)"`
// ---------------------------------------------------------------------------

impl Serialize for Color<f64> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl Serialize for Color<f32> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl Serialize for Color<u8> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Color<f64> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(serde::de::Error::custom)
    }
}

impl<'de> Deserialize<'de> for Color<f32> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(serde::de::Error::custom)
    }
}

impl<'de> Deserialize<'de> for Color<u8> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(serde::de::Error::custom)
    }
}

/// The schema mirrors the serde wire format: the hex string
/// `"#rgb"`, `"#rgba"`, `"#rrggbb"` or `"#rrggbbaa"`.
#[cfg(feature = "schemars")]
impl<T> schemars::JsonSchema for Color<T> {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Color".into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "pattern": "^#([0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}([0-9a-fA-F]{2})?)$",
        })
    }

    fn inline_schema() -> bool {
        true
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::Variant<'_>> for Color<f64> {
    type Error = zbus::Error;

    /// An `s` variant parsed as CSS color.
    fn try_from(value: &zbus::Variant<'_>) -> Result<Self, Self::Error> {
        value.downcast_ref::<&str>()?.parse().map_err(|_| zbus::Error::IncorrectType)
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for Color<f64> {
    type Error = zbus::Error;

    /// An `a{sv}` property entry carrying the value - delegates to
    /// the [`zbus::Variant`]-level decode.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        Self::try_from(&**value)
    }
}

#[cfg(feature = "glib")]
impl glib::variant::StaticVariantType for Color<f64> {
    fn static_variant_type() -> std::borrow::Cow<'static, glib::VariantTy> {
        <String as glib::variant::StaticVariantType>::static_variant_type()
    }
}

#[cfg(feature = "glib")]
impl glib::variant::FromVariant for Color<f64> {
    /// An `s` variant parsed as CSS color.
    fn from_variant(value: &glib::Variant) -> Option<Self> {
        value.get::<String>().and_then(|text| text.parse().ok())
    }
}

#[cfg(feature = "glib")]
impl glib::variant::ToVariant for Color<f64> {
    /// Encoded as `s`.
    fn to_variant(&self) -> glib::Variant {
        self.to_string().to_variant()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `with_alpha` replaces the alpha channel, keeping rgb.
    #[test]
    fn with_alpha_replaces_alpha() {
        let color = Color::<f64>::new_rgba(0.2, 0.4, 0.6, 0.5).with_alpha(Alpha::new(0.8));
        assert_eq!(color, Color::<f64>::new_rgba(0.2, 0.4, 0.6, 0.8));
        assert_eq!(Color::<f32>::WHITE.with_alpha(0.5_f32), Color::<f32>::new_rgba(1.0, 1.0, 1.0, 0.5));
        assert_eq!(Color::<u8>::WHITE.with_alpha(Alpha::new(0.5)), Color::<u8>::new_rgba(255, 255, 255, 128));
    }

    /// `fade` scales the existing alpha instead of replacing it.
    #[test]
    fn fade_scales_alpha() {
        assert_eq!(Color::<f64>::new_rgba(0.2, 0.4, 0.6, 0.5).fade(Alpha::new(0.4)), Color::<f64>::new_rgba(0.2, 0.4, 0.6, 0.2));
        assert_eq!(Color::<f32>::WHITE.fade(Alpha::new(0.4)), Color::<f32>::new_rgba(1.0, 1.0, 1.0, 0.4));
        assert_eq!(Color::<u8>::new_rgba(255, 0, 0, 128).fade(Alpha::new(0.5)), Color::<u8>::new_rgba(255, 0, 0, 64));
        // An already transparent color stays transparent.
        assert_eq!(Color::<u8>::new_rgba(255, 0, 0, 0).fade(Alpha::new(0.5)).a, 0);
    }

    /// `alpha_over` composites an effective-alpha source over dst.
    #[test]
    fn alpha_over_full_source_wins() {
        let red = Color::<u8>::new(255, 0, 0);
        let dst = Color::<u8>::new_rgba(0, 0, 255, 128);
        // Full effective alpha replaces dst entirely.
        assert_eq!(red.alpha_over(&dst, 255u8), Color::<u8>::new_rgba(255, 0, 0, 255));
        // Zero effective alpha keeps dst (channels unmixed, dst alpha kept).
        assert_eq!(red.alpha_over(&dst, 0.0), dst);
        // Zero over zero degenerates to transparent.
        assert_eq!(red.alpha_over(&Color::<u8>::default(), Alpha::TRANSPARENT), Color::<u8>::default());
    }

    /// `alpha_over` at half coverage mixes channels but keeps dst alpha.
    #[test]
    fn alpha_over_half_alpha_blends_channels() {
        let white = Color::<u8>::new(255, 255, 255);
        let result = white.alpha_over(&Color::<u8>::new_rgba(0, 0, 0, 255), 128u8);
        assert_eq!(result.a, 255, "output alpha should be fully opaque");
        assert!(result.r > 0 && result.r < 255, "red should be blended");
    }

    #[test]
    fn f64_new_sets_alpha_to_one() {
        assert_eq!(Color::<f64>::new(0.5, 0.25, 0.75).a, 1.0);
    }

    /// `brighten` shifts every color channel additively and keeps alpha.
    #[test]
    fn f64_brighten_adds_to_each_channel() {
        let color = Color::<f64>::new_rgba(0.2, 0.4, 0.6, 0.5).brighten(0.1);
        assert!((color.r - 0.3).abs() < 1e-12 && (color.g - 0.5).abs() < 1e-12 && (color.b - 0.7).abs() < 1e-12);
        assert_eq!(color.a, 0.5, "alpha stays untouched");
    }

    #[test]
    fn f64_new_rgba_preserves_alpha() {
        assert_eq!(Color::<f64>::new_rgba(0.1, 0.2, 0.3, 0.4).a, 0.4);
    }

    #[test]
    fn f64_black_and_white_constants() {
        assert_eq!(Color::<f64>::BLACK, Color::<f64>::new(0.0, 0.0, 0.0));
        assert_eq!(Color::<f64>::WHITE, Color::<f64>::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn f64_to_u8_round_trip() {
        let color = Color::<f64>::new_rgba(1.0, 0.0, 1.0, 0.0);
        let bytes: Color<u8> = color.into();
        assert_eq!(bytes, Color::<u8>::new_rgba(255, 0, 255, 0));
        let restored: Color<f64> = bytes.into();
        assert_eq!(restored, color);
    }

    #[test]
    fn f32_to_u8_conversion() {
        let c: Color<u8> = Color::<f32>::new(1.0, 0.0, 1.0).into();
        assert_eq!(c, Color::<u8>::new_rgba(255, 0, 255, 255));
    }

    #[test]
    fn u8_from_and_to_array() {
        let color: Color<u8> = [128, 64, 32, 255].into();
        assert_eq!(<[u8; 4]>::from(color), [128, 64, 32, 255]);
    }

    #[test]
    fn u8_to_f64_conversion() {
        let f: Color<f64> = Color::<u8>::new_rgba(128, 64, 32, 255).into();
        assert_eq!(f.r, 128.0 / 255.0);
        assert_eq!(f.a, 1.0);
    }

    #[test]
    fn from_str_rrggbb() {
        let color: Color<f64> = "#FF6B4A".parse().unwrap();
        assert_eq!(color, Color::<f64>::new(1.0, 0x6B as f64 / 255.0, 0x4A as f64 / 255.0));
    }

    #[test]
    fn from_str_rrggbbaa() {
        let color: Color<f64> = "#FF6B4A80".parse().unwrap();
        assert_eq!(color.a, 0x80 as f64 / 255.0);
    }

    #[test]
    fn from_str_shorthand_rgb() {
        let color: Color<f64> = "#F0A".parse().unwrap();
        assert_eq!(color, Color::<f64>::new(1.0, 0.0, 0xAA as f64 / 255.0));
    }

    #[test]
    fn from_str_shorthand_rgba() {
        let color: Color<f64> = "#F0AF".parse().unwrap();
        assert_eq!(color.a, 1.0);
    }

    #[test]
    fn from_str_without_hash_is_rejected() {
        assert!("FF6B4A".parse::<Color<f64>>().is_err());
    }

    #[test]
    fn from_str_f32() {
        let color: Color<f32> = "#FF0000".parse().unwrap();
        assert_eq!(color, Color::<f32>::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn from_str_u8() {
        let color: Color<u8> = "#FF6B4A80".parse().unwrap();
        assert_eq!(color, Color::<u8>::new_rgba(0xFF, 0x6B, 0x4A, 0x80));
    }

    #[test]
    fn from_str_named_color() {
        let color: Color<f64> = "rebeccapurple".parse().unwrap();
        assert_eq!(color, Color::<f64>::new(0x66 as f64 / 255.0, 0x33 as f64 / 255.0, 0x99 as f64 / 255.0));
        assert_eq!("darkkhaki".parse::<Color<u8>>().unwrap(), Color::<u8>::new(0xBD, 0xB7, 0x6B));
    }

    #[test]
    fn from_str_named_color_case_insensitive() {
        assert_eq!("DarkKhaki".parse::<Color<u8>>().unwrap(), Color::<u8>::new(0xBD, 0xB7, 0x6B));
        assert_eq!("DARKSLATEGREY".parse::<Color<u8>>().unwrap(), "darkslategray".parse().unwrap());
    }

    #[test]
    fn from_str_transparent() {
        assert_eq!("transparent".parse::<Color<u8>>().unwrap(), Color::<u8>::new_rgba(0, 0, 0, 0));
    }

    #[test]
    fn from_str_invalid() {
        assert!(Color::<f64>::from_str("#FF").is_err());
        assert!(Color::<f64>::from_str("#FFGGFF").is_err());
        assert!(Color::<f64>::from_str("invalid").is_err());
        assert!(Color::<f64>::from_str("currentcolor").is_err());
    }

    #[test]
    fn display_opaque() {
        assert_eq!(Color::<f64>::new(1.0, 0.0, 1.0).to_string(), "#ff00ff");
    }

    #[test]
    fn display_with_alpha() {
        assert_eq!(Color::<f64>::new_rgba(1.0, 0.0, 1.0, 0.5).to_string(), "#ff00ff80");
    }

    #[test]
    fn display_u8() {
        assert_eq!(Color::<u8>::new_rgba(255, 0, 255, 128).to_string(), "#ff00ff80");
    }

    #[test]
    fn round_trip_parse_display() {
        let original = Color::<f64>::new_rgba(0x12 as f64 / 255.0, 0x34 as f64 / 255.0, 0x56 as f64 / 255.0, 0x78 as f64 / 255.0);
        let parsed: Color<f64> = original.to_string().parse().unwrap();
        assert_eq!(original, parsed);
    }

    #[test]
    fn luminance_709_black_and_white() {
        assert_eq!(Color::<f64>::BLACK.luminance_709(), Luminance::new(0.0));
        assert!((Color::<f64>::WHITE.luminance_709().as_f64() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn luminance_601_weights() {
        let color = Color::<f64>::new(1.0, 0.0, 0.0);
        assert!((color.luminance_601().as_f64() - 0.299).abs() < 1e-9);
        assert!((Color::<f64>::WHITE.luminance_601().as_f64() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn normalized_scales_the_max_channel_to_one() {
        let color = Color::<f64>::new(0.2, 0.5, 0.1).normalized();
        assert!((color.g - 1.0).abs() < 1e-12);
        assert!((color.r - 0.4).abs() < 1e-12);
        assert_eq!(Color::<f64>::BLACK.normalized(), Color::<f64>::BLACK);
    }

    #[test]
    fn lerp_midpoint() {
        let half = Color::<f64>::BLACK.lerp(&Color::<f64>::WHITE, 0.5);
        assert!((half.r - 0.5).abs() < 1e-9);
        assert!((half.a - 1.0).abs() < 1e-9);
    }

    #[test]
    fn lerp_clamps_t() {
        assert_eq!(Color::<f64>::BLACK.lerp(&Color::<f64>::WHITE, 2.0), Color::<f64>::WHITE);
        assert_eq!(Color::<f64>::BLACK.lerp(&Color::<f64>::WHITE, -1.0), Color::<f64>::BLACK);
    }

    #[test]
    fn squared_rgb_distance_measures_rgb_only() {
        let black = Color::<u8>::new(0, 0, 0);
        let white = Color::<u8>::new(255, 255, 255);
        assert_eq!(black.squared_rgb_distance(&white), 3 * 255 * 255);
        assert_eq!(black.squared_rgb_distance(&black), 0);
        // Alpha does not count toward the distance.
        assert_eq!(Color::<u8>::new_rgba(1, 2, 3, 0).squared_rgb_distance(&Color::<u8>::new_rgba(1, 2, 3, 255)), 0);
    }

    #[test]
    fn lighten_preserves_alpha() {
        let color = Color::<f64>::new_rgba(0.0, 0.0, 0.0, 0.5).lighten(0.5);
        assert!((color.r - 0.5).abs() < 1e-9);
        assert_eq!(color.a, 0.5);
    }

    #[test]
    fn darken_preserves_alpha() {
        let color = Color::<f64>::new_rgba(1.0, 1.0, 1.0, 0.5).darken(0.5);
        assert!((color.r - 0.5).abs() < 1e-9);
        assert_eq!(color.a, 0.5);
    }

    #[test]
    fn with_min_luminance_lifts_dark_color() {
        let lifted = Color::<f64>::BLACK.with_min_luminance(0.5);
        assert!(lifted.luminance_709() >= Luminance::new(0.5));
    }

    #[test]
    fn with_min_luminance_keeps_bright_color() {
        let bright = Color::<f64>::new(0.9, 0.9, 0.9);
        assert_eq!(bright.with_min_luminance(0.5), bright);
    }

    #[test]
    fn f32_lerp_and_luminance() {
        let half = Color::<f32>::BLACK.lerp(&Color::<f32>::WHITE, 0.5);
        assert!((half.r - 0.5).abs() < 1e-6);
        assert!((Color::<f32>::WHITE.luminance_709().as_f64() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn serde_hex_round_trip() {
        let color = Color::<f64>::new(1.0, 0.0, 0.0);
        let json = serde_json::to_string(&color).unwrap();
        assert_eq!(json, "\"#ff0000\"");
        let parsed: Color<f64> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, color);
    }

    #[test]
    fn from_rgb_u32_unpacks_channels() {
        assert_eq!(Color::<u8>::from_rgb_u32(0xEDD49E), Color::<u8>::new(0xED, 0xD4, 0x9E));
        assert_eq!(Color::<u8>::from_rgb_u32(0x000000), Color::<u8>::BLACK);
    }

    #[test]
    fn from_rgba_u32_unpacks_channels() {
        assert_eq!(Color::<u8>::from_rgba_u32(0xEDD49E80), Color::<u8>::new_rgba(0xED, 0xD4, 0x9E, 0x80));
    }

    #[test]
    fn from_rgb_u32_is_const_usable() {
        const COLOR: Color<u8> = Color::<u8>::from_rgb_u32(0xEDD49E);
        assert_eq!(COLOR, Color::<u8>::new(0xED, 0xD4, 0x9E));
    }

    /// `Color<u8>` luminance delegates through the normalized channels.
    #[test]
    fn u8_luminance_601_weights() {
        assert!((Color::<u8>::new(255, 0, 0).luminance_601().as_f64() - 0.299).abs() < 1e-9);
        assert!((Color::<u8>::WHITE.luminance_601().as_f64() - 1.0).abs() < 1e-9);
        assert_eq!(Color::<u8>::BLACK.luminance_601(), Luminance::MIN);
    }

    /// `Color<u8>::lighten` matches the f64 blend, rounded to u8.
    #[test]
    fn u8_lighten_brightens_dark_colour() {
        let brown = Color::<u8>::new(0x70, 0x4B, 0x1C);
        assert_eq!(brown.lighten(0.45).to_string(), "#b09c82");
    }

    /// `Color<u8>::brighten` saturates at the channel bounds.
    #[test]
    fn u8_brighten_saturates() {
        assert_eq!(Color::<u8>::new(200, 10, 10).brighten(0.5).r, 255);
        assert_eq!(Color::<u8>::new(10, 200, 10).brighten(-0.4).g, 98);
    }

    #[test]
    #[cfg(feature = "glib")]
    fn color_f64_glib_variant_round_trip() {
        use glib::variant::FromVariant;
        use glib::variant::ToVariant;

        let Some(expected): Option<Color<f64>> = "#ff0000".parse().ok() else {
            return;
        };
        assert_eq!(Color::<f64>::from_variant(&expected.to_variant()), Some(expected));
        assert_eq!(Color::<f64>::from_variant(&"".to_variant()), None);
    }
}
