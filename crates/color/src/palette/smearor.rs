//! The Smearor brand palette - the five accent colors of the
//! Reactive Graph design system, in the order
//! <https://design.reactive-graph.io/docs/fundamentals/palette.html>
//! prescribes ("we use the colors in the defined order").

use crate::Color;
use crate::StaticPalette;
use crate::palette_definition;
use crate::static_palette;

palette_definition! {
    /// The five Smearor brand colors, in the order the Reactive
    /// Graph design system defines them. Iterating the slots in
    /// declaration order cycles the brand accents correctly.
    pub enum SmearorColor {
        /// Malachite `#04e762` - brand color 1.
        Malachite => "malachite",
        /// Selective yellow `#f5b700` - brand color 2.
        SelectiveYellow => "selective-yellow",
        /// Celestial blue `#00a1e4` - brand color 3.
        CelestialBlue => "celestial-blue",
        /// Mexican pink `#dc0073` - brand color 4.
        MexicanPink => "mexican-pink",
        /// Chartreuse `#89fc00` - brand color 5.
        Chartreuse => "chartreuse"
    }
}

/// The sRGB values of the [`SmearorColor`] slots, in brand order.
pub static SMEAROR: StaticPalette<SmearorColor, u8> = static_palette! {
    SmearorColor::Malachite => Color::<u8>::new(4, 231, 98),
    SmearorColor::SelectiveYellow => Color::<u8>::new(245, 183, 0),
    SmearorColor::CelestialBlue => Color::<u8>::new(0, 161, 228),
    SmearorColor::MexicanPink => Color::<u8>::new(220, 0, 115),
    SmearorColor::Chartreuse => Color::<u8>::new(137, 252, 0),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_is_complete() {
        assert!(SMEAROR.is_complete());
        assert_eq!(SMEAROR.len(), 5);
    }

    #[test]
    fn entries_follow_the_brand_order() {
        let slots: Vec<SmearorColor> = SMEAROR.iter().map(|(slot, _)| *slot).collect();
        assert_eq!(
            slots,
            vec![
                SmearorColor::Malachite,
                SmearorColor::SelectiveYellow,
                SmearorColor::CelestialBlue,
                SmearorColor::MexicanPink,
                SmearorColor::Chartreuse,
            ]
        );
    }

    #[test]
    fn slots_hold_the_documented_srgb_values() {
        assert_eq!(SMEAROR.get(&SmearorColor::Malachite), Some(&Color::<u8>::new(4, 231, 98)));
        assert_eq!(SMEAROR.get(&SmearorColor::SelectiveYellow), Some(&Color::<u8>::new(245, 183, 0)));
        assert_eq!(SMEAROR.get(&SmearorColor::CelestialBlue), Some(&Color::<u8>::new(0, 161, 228)));
        assert_eq!(SMEAROR.get(&SmearorColor::MexicanPink), Some(&Color::<u8>::new(220, 0, 115)));
        assert_eq!(SMEAROR.get(&SmearorColor::Chartreuse), Some(&Color::<u8>::new(137, 252, 0)));
    }
}
