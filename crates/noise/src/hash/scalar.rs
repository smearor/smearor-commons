//! `Hash<T>` impls - the GLSL `hash11`/`hash12`/`hash13` recipes.
//!
//! MIT License, <https://www.shadertoy.com/view/4djSRW> - Copyright (c)
//! 2014 David Hoskins.

use crate::Hash;
use crate::Scalar;
use crate::hash::dot3;
use crate::hash::fract;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::Vec3;

/// GLSL `hash11` - scalar in, scalar out.
impl<T: Scalar> Hash<T> for T {
    fn hash(&self) -> T {
        let mut p = fract(*self * T::from_f64(0.1031));
        p = p * (p + T::from_f64(33.33));
        p = p * (p + p);
        fract(p)
    }
}

/// GLSL `hash12` - `p3 = fract(p.xyx * .1031)`, `yzx` mix, `xy*z` fold.
impl<T: Scalar> Hash<T> for Vec2<(), T> {
    fn hash(&self) -> T {
        let mut p3 = self.xyx().map(|c| fract(c * T::from_f64(0.1031)));
        let dot = dot3(&p3, &p3.yzx().map(|c| c + T::from_f64(33.33)));

        p3 = p3.map(|c| c + dot);
        fract((p3.x + p3.y) * p3.z)
    }
}

/// GLSL `hash13` - `p3.zyx + 31.32` mix, `xy*z` fold.
impl<T: Scalar> Hash<T> for Vec3<(), T> {
    fn hash(&self) -> T {
        let mut p3 = self.map(|c| fract(c * T::from_f64(0.1031)));
        let dot = dot3(&p3, &p3.zyx().map(|c| c + T::from_f64(31.32)));

        p3 = p3.map(|c| c + dot);
        fract((p3.x + p3.y) * p3.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash1x_outputs_are_in_unit_range() {
        for i in -100..100 {
            let f = i as f64 * 0.731;
            let a: f64 = f.hash();
            assert!((0.0..1.0).contains(&a));
            let b: f64 = Vec2::new(f, -f).hash();
            assert!((0.0..1.0).contains(&b));
            let c: f64 = Vec3::new(f, f * 0.5, -f).hash();
            assert!((0.0..1.0).contains(&c));
        }
    }

    #[test]
    fn hash1x_stays_in_unit_range_for_f32() {
        for i in -100..100 {
            let f = i as f32 * 0.731;
            let a: f32 = f.hash();
            assert!((0.0..1.0).contains(&a));
            let b: f32 = Vec2::<(), f32>::new(f, -f).hash();
            assert!((0.0..1.0).contains(&b));
            let c: f32 = Vec3::<(), f32>::new(f, f * 0.5, -f).hash();
            assert!((0.0..1.0).contains(&c));
        }
    }
}
