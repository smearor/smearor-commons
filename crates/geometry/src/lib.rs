//! Generic 2D geometry primitives for the Smearor ecosystem.
//!
//! Pure mathematics without framework dependencies: unit-tagged vectors,
//! rotations, rectangles and shapes. `serde` is unconditional;
//! `async-graphql`/`schemars` scalar and schema derives and conversions
//! to `gtk4`, `cairo` and `smithay` types live behind optional feature
//! gates.
//!
//! The unit newtypes ([`Millimeters`], [`Pixels`],
//! [`SquareMillimeters`], [`PixelsPerMm`], [`UnitsPerMm`]) keep raw
//! `f64` values unconfusable and double as the `Vec2<U>` unit markers.
//!
//! One model serves both domain math and framework boundaries:
//! [`Vec2`]`<U, T>` and [`Rect`]`<U, T>` are generic over the
//! coordinate space `U` *and* the numeric component type `T` (default
//! `f64`). `Vec2<Millimeters>` is a tagged domain point;
//! `Vec2<(), i32>` is the *unit-erased* boundary form that converts
//! into smithay `Point<i32, K>` of any space kind `K`, graphene `f32`
//! primitives or `i32` texture extents. [`Position`], [`Size`] and
//! [`Rectangle`] are readable aliases for these erased forms -
//! the same type, not parallel representations.
//!
//! Partitions come in two flavors: the regular [`Grid`] splits an
//! extent into equal cells, while [`VoronoiDiagram`] builds the
//! irregular partition of a site list - bounded [`Polygon`] cells
//! clipped against [`HalfPlane`] bisectors, their shared
//! [`VoronoiRidge`]s and the dual [`Delaunay`] triangulation over
//! [`Triangle`]s.

mod annulus;
mod arc;
mod barycentric;
mod camera;
mod circle;
mod circle_overlap;
mod control_polygon;
mod corners;
mod distance;
#[cfg(feature = "glib")]
mod glib_property;
mod grid;
mod half_plane;
mod hexagon;
mod line;
mod octagon;
mod octagon_wedges;
mod partition;
mod polygon;
mod polygon_orientation;
mod polyline;
mod position;
mod projection;
mod quantities;
mod rect;
mod rectangle;
mod scanline;
mod segment;
mod semicircle;
mod size;
mod sphere;
mod star;
mod transforms;
mod triangle;
mod units;
mod vec2;
mod vec3;
mod vec4;
mod voronoi;

pub use annulus::Annulus;
pub use arc::Arc;
pub use barycentric::Barycentric;
pub use camera::Camera;
pub use circle::Circle;
pub use circle_overlap::CircleOverlap;
pub use control_polygon::ControlPolygon;
pub use corners::Corners;
pub use distance::Distance;
pub use grid::Cell;
pub use grid::Col;
pub use grid::Grid;
pub use grid::Row;
pub use grid::SpanGrid;
pub use half_plane::HalfPlane;
pub use hexagon::Hexagon;
pub use line::Line;
pub use octagon::Octagon;
pub use octagon_wedges::OctagonWedges;
pub use partition::Partition;
pub use polygon::Polygon;
pub use polygon_orientation::PolygonOrientation;
pub use polyline::Polyline;
pub use position::Position;
pub use projection::Projection;
pub use quantities::AspectRatio;
pub use quantities::EighthTurn;
pub use quantities::Factor;
pub use quantities::Fraction;
pub use quantities::Interval;
pub use quantities::QuarterTurn;
pub use quantities::Rotation;
pub use quantities::RotationDirection;
pub use quantities::RotationRad;
pub use quantities::ScaleFactor;
pub use quantities::SixthTurn;
pub use quantities::SmoothingAlpha;
pub use quantities::Step;
pub use quantities::Turn;
pub use rect::Rect;
pub use rectangle::Rectangle;
pub use scanline::Scanline;
pub use segment::Segment;
pub use semicircle::Semicircle;
pub use size::Size;
#[cfg(feature = "gtk4")]
pub use size::WidgetSizeExt;
pub use sphere::Sphere;
pub use star::Star;
#[cfg(feature = "gtk4")]
pub use transforms::CenteredTransform;
pub use transforms::FitTransform;
pub use transforms::QuarterTurnView;
pub use transforms::RigidTransform;
pub use transforms::SimilarityTransform;
pub use triangle::Triangle;
pub use units::Degrees;
pub use units::DegreesPerPixel;
pub use units::Millimeters;
pub use units::Pixels;
pub use units::PixelsPerMm;
pub use units::Radians;
pub use units::SquareMillimeters;
pub use units::UnitsPerMm;
pub use vec2::Vec2;
pub use vec2::serde_pair;
pub use vec2::serde_pair_option;
pub use vec2::serde_points;
pub use vec3::Vec3;
pub use vec4::Vec4;
pub use voronoi::Delaunay;
pub use voronoi::DelaunayEdge;
pub use voronoi::Site;
pub use voronoi::SitePair;
pub use voronoi::VoronoiCell;
pub use voronoi::VoronoiDiagram;
pub use voronoi::VoronoiRidge;
