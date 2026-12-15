//! `Field` - a scalar noise field sampled at a point.

/// A scalar noise field sampled at a point `P`, computing in scalar
/// `T` (`f64` by default, `f32` for GPU-adjacent pipelines).
///
/// Implemented by the simplex family ([`crate::Simplex2D`],
/// [`crate::Simplex3D`], the fractal variants), the Worley fields and
/// usable as the base field of [`crate::Fbm::at`].
pub trait Field<P, T = f64> {
    /// The field value at `p` - deterministic for a given field.
    fn at(&self, p: P) -> T;
}
