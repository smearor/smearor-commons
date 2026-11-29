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

<figure class="diagram">
  <img src="img/colliders.svg" alt="Three collider miniatures: Circle — a circle with a radius arrow from its center; Obb — an axis-aligned box with half-extent arrows hx and hy and a dashed rotated ghost showing that the world angle lives on Body; Convex — a hexagon with vertices v0 through v5 numbered in CCW order and a winding arrow on the first edge">
  <figcaption>the three <code>Collider</code> variants — extents are local (yellow arrows); an <code>Obb</code>'s world orientation comes from <code>Body::angle</code>, not the collider</figcaption>
</figure>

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
