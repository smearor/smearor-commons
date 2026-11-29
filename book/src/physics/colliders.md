# Colliders

```rust
pub enum Collider<U> {
    /// Round body — the common case for tiles and pucks.
    Circle(Circle<U>),
    /// Oriented box — extents only; the world orientation lives
    /// on `Body::angle`.
    Obb(Obb<U>),
    /// Convex polygon — the general case (hexes, cut-outs).
    Convex(Convex<U>),
}
```

Every collider stores *local extents* and expands to a world-space
`Polygon<U>` via `polygon(position, angle)` — the same geometry type
the solver and renderers already share. `aabb(position, angle)` feeds
the broadphase.

## Validated constructors

- `Circle::new(radius)` — rejects non-positive radius.
- `Obb::new(half_extents)` — rejects non-positive half extents.
- `Convex::new(vertices)` — the strictest: `< 3` vertices or a
  collinear outline → `DegenerateCollider`; mixed-sign edge cross
  products → `NonConvexCollider` (a vertex order that silently poisons
  SAT normals is caught at construction). Clockwise input is
  normalized to CCW automatically.

## `Material`

```rust
pub struct Material {
    /// Bounciness `e ∈ [0, 1]` — combined per pair via `max`.
    pub restitution: Fraction,
    /// Coulomb coefficient `μ ≥ 0` — combined via `sqrt(μa·μb)`.
    pub friction: Friction,
    /// Fraction of velocity lost per second (box2d factor form).
    pub damping: Damping,
}
```

`Material::default()` is frictionless, restitution-less and
undamped — the conservative baseline for tiles.
