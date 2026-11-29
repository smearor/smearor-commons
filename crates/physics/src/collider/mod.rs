//! Collider types — the collision shapes of a body, carrying extents
//! only; orientation lives on `Body::angle`.

mod circle;
mod collider;
mod convex;
mod obb;

pub use circle::Circle;
pub use collider::Collider;
pub use convex::Convex;
pub use obb::Obb;
