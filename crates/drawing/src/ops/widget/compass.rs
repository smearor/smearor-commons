//! The [`Compass`] spec — a rotary direction indicator: rim ring,
//! tick bars, soft-target dots and a needle.

use crate::ops::ControlState;
use smearor_commons_color::Color;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;

/// A compass-style rotary control: a rim ring carries tick bars at
/// `ticks` (binding positions) and hollow dots at `targets` (soft,
/// non-binding positions); `needle` points at the current value.
/// Angles follow the same y-down-clockwise convention as
/// [`StrokeArc`](crate::ops::StrokeArc) — `0` points right; a
/// north-up dial offsets by `-90°`.
///
/// Unlike [`Dial`](crate::ops::Dial) — a value arc sweeping a
/// fraction of a range — `Compass` marks absolute angular positions
/// and draws a needle, fitting full-turn rotation pickers.
#[derive(Debug, Clone, PartialEq)]
pub struct Compass<'a> {
    /// Face geometry — the rim ring every mark anchors to.
    pub face: Circle<Pixels>,
    /// Tick-bar angles — binding positions (`AllowedRotations`-style
    /// vocabulary).
    pub ticks: &'a [RotationRad],
    /// Hollow-dot angles — preferred, non-binding positions
    /// (`PreferredRotations`-style suggestions).
    pub targets: &'a [RotationRad],
    /// The needle direction.
    pub needle: RotationRad,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — rim, ticks, dots and needle.
    pub accent: Color<f64>,
    /// The face's backdrop color — the disc the marks sit on.
    pub track: Color<f64>,
}

impl<'a> Compass<'a> {
    /// Creates a compass.
    pub fn new(
        face: Circle<Pixels>,
        ticks: &'a [RotationRad],
        targets: &'a [RotationRad],
        needle: RotationRad,
        state: ControlState,
        accent: Color<f64>,
        track: Color<f64>,
    ) -> Self {
        Self {
            face,
            ticks,
            targets,
            needle,
            state,
            accent,
            track,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::Vec2;

    /// The spec carries the dial geometry verbatim.
    #[test]
    fn spec_holds_angles() {
        let ticks = [RotationRad::new(0.0), RotationRad::new(1.5)];
        let targets = [RotationRad::new(0.7)];
        let compass = Compass::new(
            Circle::new(Vec2::<Pixels>::new(50.0, 50.0), 40.0),
            &ticks,
            &targets,
            RotationRad::new(0.3),
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.2, 0.2),
            Color::<f64>::new(0.9, 0.9, 0.9),
        );
        assert_eq!(compass.ticks, &ticks);
        assert_eq!(compass.targets, &targets);
        assert_eq!(compass.needle, RotationRad::new(0.3));
    }
}
