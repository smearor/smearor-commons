//! The [`TileLines`] collection — a status tile's ordered text rows.

use crate::ops::TileText;

/// Maximum number of text lines a [`crate::ops::StatusTile`] stacks.
pub const TILE_MAX_LINES: usize = 4;

/// The text lines of a [`crate::ops::StatusTile`], top to bottom —
/// at most [`TILE_MAX_LINES`].
///
/// Pushed slots occupy their layout position even when the text is
/// empty: an empty line draws nothing but still counts toward the
/// tile's [`crate::ops::TileLayout`]. Push only the lines that should
/// participate in the layout.
#[derive(Clone, Copy)]
pub struct TileLines<'a> {
    slots: [Option<TileText<'a>>; TILE_MAX_LINES],
    len: usize,
}

impl<'a> TileLines<'a> {
    /// An empty line stack.
    pub const fn new() -> Self {
        Self {
            slots: [None; TILE_MAX_LINES],
            len: 0,
        }
    }

    /// Appends a line; beyond [`TILE_MAX_LINES`] the line is dropped.
    pub fn push(&mut self, line: TileText<'a>) {
        if self.len < TILE_MAX_LINES {
            self.slots[self.len] = Some(line);
            self.len += 1;
        }
    }

    /// The number of pushed lines.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether no lines were pushed.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The line at `index`, if pushed.
    pub fn get(&self, index: usize) -> Option<TileText<'a>> {
        if index < self.len { self.slots[index] } else { None }
    }

    /// A mutable reference to the line at `index`, if pushed.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut TileText<'a>> {
        if index < self.len { self.slots[index].as_mut() } else { None }
    }

    /// Iterates the pushed lines top to bottom.
    pub fn iter(&self) -> impl Iterator<Item = TileText<'a>> + '_ {
        self.slots[..self.len].iter().flatten().copied()
    }
}

impl<'a> Default for TileLines<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, const N: usize> From<[TileText<'a>; N]> for TileLines<'a> {
    fn from(lines: [TileText<'a>; N]) -> Self {
        let mut this = Self::new();
        for line in lines {
            this.push(line);
        }
        this
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_color::Color;

    fn line(text: &str) -> TileText<'_> {
        TileText::new(text, Color::<f64>::new(1.0, 1.0, 1.0))
    }

    #[test]
    fn push_caps_at_max_lines() {
        let mut lines = TileLines::new();
        for i in 0..6 {
            lines.push(line(if i % 2 == 0 { "a" } else { "b" }));
        }
        assert_eq!(lines.len(), TILE_MAX_LINES);
        assert_eq!(lines.iter().count(), TILE_MAX_LINES);
    }

    #[test]
    fn get_mut_edits_in_place() {
        let mut lines = TileLines::from([line("a"), line("b")]);
        lines.get_mut(0).unwrap().anchor = Some(smearor_commons_geometry::Fraction::HALF);
        assert_eq!(lines.get(0).unwrap().anchor, Some(smearor_commons_geometry::Fraction::HALF));
        assert!(lines.get(2).is_none());
    }
}
