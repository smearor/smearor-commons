//! The [`TileLayout`] vocabulary — how many lines a status tile
//! stacks, and where they anchor.

use crate::ops::FontScale;
use smearor_commons_geometry::Fraction;

/// Icon center anchors by text-line count `0..=4` — the icon row
/// shrinks upward as text lines claim the tile's lower area.
const TILE_ICON_ANCHORS: [Fraction; 5] = [
    Fraction::new(0.45),
    Fraction::new(0.38),
    Fraction::new(0.35),
    Fraction::new(0.30),
    Fraction::new(0.26),
];

/// Baseline anchors per text-line index when an icon row is present.
const TILE_LINES_WITH_ICON: [&[Fraction]; 5] = [
    &[],
    &[Fraction::new(0.82)],
    &[Fraction::new(0.72), Fraction::new(0.92)],
    &[Fraction::new(0.60), Fraction::new(0.76), Fraction::new(0.90)],
    &[Fraction::new(0.52), Fraction::new(0.64), Fraction::new(0.77), Fraction::new(0.90)],
];

/// Baseline anchors per text-line index without an icon row.
const TILE_LINES_NO_ICON: [&[Fraction]; 5] = [
    &[],
    &[Fraction::new(0.62)],
    &[Fraction::new(0.40), Fraction::new(0.75)],
    &[Fraction::new(0.30), Fraction::new(0.58), Fraction::new(0.86)],
    &[Fraction::new(0.26), Fraction::new(0.47), Fraction::new(0.69), Fraction::new(0.90)],
];

/// Per-line font size rules, top to bottom — later lines render
/// smaller, matching the main-over-info hierarchy.
const TILE_LINE_SCALES: [FontScale; 4] = [
    FontScale::new(0.22, 10.0, 16.0),
    FontScale::new(0.16, 8.0, 12.0),
    FontScale::new(0.14, 7.0, 11.0),
    FontScale::new(0.12, 6.0, 10.0),
];

/// A status tile's vertical layout — how many content lines it
/// stacks, derived from [`crate::ops::TileLines::len`].
///
/// The layout owns the per-line-count anchor table and per-line
/// [`FontScale`] defaults; individual slots may still override both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileLayout {
    /// A single line — centered on its own, or paired below an icon.
    OneLine,
    /// Two lines — e.g. icon over label, or title over subtitle.
    TwoLines,
    /// Three lines — icon over main over info (the classic tile).
    ThreeLines,
    /// Four lines — the densest supported tile stack.
    FourLines,
}

impl TileLayout {
    /// The layout for `line_count` pushed lines — clamped to the
    /// supported range; zero lines (icon-only) behaves as one row.
    pub fn from_line_count(line_count: usize) -> Self {
        match line_count {
            0 | 1 => Self::OneLine,
            2 => Self::TwoLines,
            3 => Self::ThreeLines,
            _ => Self::FourLines,
        }
    }

    /// The icon slot's default center anchor for this layout —
    /// the icon row rises as line count grows.
    pub fn icon_anchor(&self, line_count: usize) -> Fraction {
        TILE_ICON_ANCHORS[line_count.min(TILE_ICON_ANCHORS.len() - 1)]
    }

    /// The default baseline anchors for this layout's lines,
    /// `has_icon` selects the table.
    pub fn line_anchors(&self, has_icon: bool) -> &'static [Fraction] {
        let table = if has_icon { &TILE_LINES_WITH_ICON } else { &TILE_LINES_NO_ICON };
        table[self.line_count()]
    }

    /// The default [`FontScale`] for the line at `index`.
    pub fn line_scale(&self, index: usize) -> FontScale {
        TILE_LINE_SCALES[index.min(TILE_LINE_SCALES.len() - 1)]
    }

    fn line_count(&self) -> usize {
        match self {
            Self::OneLine => 1,
            Self::TwoLines => 2,
            Self::ThreeLines => 3,
            Self::FourLines => 4,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchors_match_line_count() {
        for lines in 1..=4 {
            let layout = TileLayout::from_line_count(lines);
            assert_eq!(layout.line_anchors(false).len(), lines);
            assert_eq!(layout.line_anchors(true).len(), lines);
        }
    }

    #[test]
    fn icon_two_lines_preserves_classic_anchors() {
        let layout = TileLayout::TwoLines;
        assert_eq!(layout.line_anchors(true), &[Fraction::new(0.72), Fraction::new(0.92)]);
        assert_eq!(layout.icon_anchor(2), Fraction::new(0.35));
    }
}
