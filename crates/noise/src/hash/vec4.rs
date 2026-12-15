//! `Hash<Vec4<()>>` impls - the GLSL `hash41`/`hash42`/`hash43`/`hash44`
//! recipes.
//!
//! MIT License, <https://www.shadertoy.com/view/4djSRW> - Copyright (c)
//! 2014 David Hoskins.

use crate::Hash;
use crate::Scalar;
use crate::hash::dot4;
use crate::hash::fract;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::Vec3;
use smearor_commons_geometry::Vec4;

/// The `hash4x` multiplier constants - not a `const`, `T` varies.
fn recipe<T: Scalar>() -> Vec4<(), T> {
    Vec4::<(), T>::new(T::from_f64(0.1031), T::from_f64(0.1030), T::from_f64(0.0973), T::from_f64(0.1099))
}

/// Shared `hash4x` fold: `(xxyz + yzzw) * zywx`, componentwise fract.
fn fold4<T: Scalar>(p4: Vec4<(), T>) -> Vec4<(), T> {
    Vec4::<(), T>::new(
        fract((p4.x + p4.y) * p4.z),
        fract((p4.x + p4.z) * p4.y),
        fract((p4.y + p4.z) * p4.w),
        fract((p4.z + p4.w) * p4.x),
    )
}

/// Shared `hash4x` recipe: fract-multipliers, `wzxy` dot mix, fold.
fn hash4<T: Scalar>(p4: Vec4<(), T>) -> Vec4<(), T> {
    let mut p4 = p4.component_mul(&recipe()).map(fract);
    p4 = p4 + Vec4::<(), T>::new(T::ONE, T::ONE, T::ONE, T::ONE) * dot4(&p4, &p4.wzxy().map(|c| c + T::from_f64(33.33)));
    fold4(p4)
}

/// GLSL `hash41` - scalar broadcast to four components.
impl<T: Scalar> Hash<Vec4<(), T>> for T {
    fn hash(&self) -> Vec4<(), T> {
        hash4(Vec4::<(), T>::new(*self, *self, *self, *self))
    }
}

/// GLSL `hash42` - `p.xyxy` broadcast to four components.
impl<T: Scalar> Hash<Vec4<(), T>> for Vec2<(), T> {
    fn hash(&self) -> Vec4<(), T> {
        hash4(Vec4::<(), T>::new(self.x, self.y, self.x, self.y))
    }
}

/// GLSL `hash43` - `p.xyzx` broadcast to four components.
impl<T: Scalar> Hash<Vec4<(), T>> for Vec3<(), T> {
    fn hash(&self) -> Vec4<(), T> {
        hash4(Vec4::<(), T>::new(self.x, self.y, self.z, self.x))
    }
}

/// GLSL `hash44` - full `p4` input.
impl<T: Scalar> Hash<Vec4<(), T>> for Vec4<(), T> {
    fn hash(&self) -> Vec4<(), T> {
        hash4(*self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_range(v: Vec4<()>) {
        for c in [v.x, v.y, v.z, v.w] {
            assert!((0.0..1.0).contains(&c), "component {c} out of range");
        }
    }

    #[test]
    fn hash4x_outputs_are_in_unit_range() {
        for i in -100..100 {
            let f = i as f64 * 0.731;
            in_range(Hash::<Vec4<()>>::hash(&f));
            in_range(Hash::<Vec4<()>>::hash(&Vec2::new(f, -f)));
            in_range(Hash::<Vec4<()>>::hash(&Vec3::new(f, f * 0.5, -f)));
            in_range(Hash::<Vec4<()>>::hash(&Vec4::<()>::new(f, -f, 0.25, f * 2.0)));
        }
    }

    #[test]
    fn hash4x_stays_in_unit_range_for_f32() {
        fn in_range(v: Vec4<(), f32>) {
            for c in [v.x, v.y, v.z, v.w] {
                assert!((0.0..1.0).contains(&c), "component {c} out of range");
            }
        }
        for i in -100..100 {
            let f = i as f32 * 0.731;
            in_range(Hash::<Vec4<(), f32>>::hash(&f));
            in_range(Hash::<Vec4<(), f32>>::hash(&Vec2::<(), f32>::new(f, -f)));
            in_range(Hash::<Vec4<(), f32>>::hash(&Vec3::<(), f32>::new(f, f * 0.5, -f)));
            in_range(Hash::<Vec4<(), f32>>::hash(&Vec4::<(), f32>::new(f, -f, 0.25, f * 2.0)));
        }
    }
}
