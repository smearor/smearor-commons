# Solver

`World::step(dt)` runs one fixed-size pass — the same seven steps in
the same order every tick, which is what makes the simulation
replayable.

```mermaid
flowchart TD
    s1["Damping &amp; kinematic velocities"] --> s2["Integrate position/angle (snapshot prev)"]
    s2 --> s3["Broadphase: pair sweep + AABB prefilter"]
    s3 --> s4["Narrowphase: Collision manifolds"]
    s4 --> s5["Sequential impulses (normal + friction)"]
    s5 --> s6["Baumgarte positional correction"]
    s6 --> s7["Contact lifecycle &amp; rest bookkeeping"]
```

## Broadphase

Pair sweep over `BodyId`-ordered bodies — dynamic pairs, plus
dynamic-vs-kinematic/static — prefiltered by each collider's world
`aabb`. Kinematic/static-vs-static pairs never reach the narrowphase.

## Narrowphase

Dispatched by collider combination:

| Pair | Algorithm |
|---|---|
| Circle × Circle | `geometry::Circle::overlap` — geometric fact from the geometry crate, adapted into the solver's manifold |
| Circle × Polygon | closest point on the polygon's `Segment`s (`Segment::nearest`); center-inside escapes over the min-distance face with `depth = radius + h` |
| Polygon × Polygon | SAT over both edge-normal sets — smallest-overlap axis gives the MTV; the incident edge contributes 1–2 support points (no face clipping) |

<figure class="diagram">
  <img src="img/sat-axis.svg" alt="Two overlapping convex polygons projected onto a test axis — the interval overlap between max(min) and min(max) is the separation depth on that axis">
  <figcaption>every candidate axis gets an <code>Interval</code> projection — the axis with the smallest overlap supplies <code>normal</code> and <code>depth</code></figcaption>
</figure>

The `PolygonContact`/`Collision` currency is physics-side by
contract: `normal` is oriented `a → b` (a solver convention), `depth`
is a `PenetrationDepth` newtype, and the 1–2-point manifold is a
physics simplification — geometry stays owner of the geometric facts
(`segments()`, `nearest()`, `bounding_box()`, `Interval` projections).

## Sequential impulses

<figure class="diagram">
  <img src="img/contact-manifold.svg" alt="A circle body hitting the corner of a rotated box — radius arms r_a and r_b connect each center to the contact point; the impulse along normal n produces spin because the lever is off-center">
  <figcaption>a corner contact: <code>r_a × n ≠ 0</code>, so part of the impulse becomes <code>ω</code> — a dead-center hit stays linear</figcaption>
</figure>

Per contact point per iteration (`SolverConfig.iterations` ≈ 8):

- **Effective mass** `K = invM1 + invM2 + invI1·(r1×n)² + invI2·(r2×n)²`
  — off-center hits trade linear for angular velocity,
  `Δω = invI·cross(r, j·n)`.
- **Restitution** `e = max(e_a, e_b)`.
- **Coulomb friction** `|j_t| ≤ μ·j_n` with `μ = sqrt(μ_a·μ_b)`;
  `μ = 0` is a frictionless pair.
- **Baumgarte** positional correction at `β ≈ 0.2` above the `Slop`
  threshold — linear only, it sinks penetration without adding spin.

## Damping

`v *= 1 / (1 + dt·damping)`, `ω` likewise — the box2d factor form,
which is stable at any `dt` (unlike a naive `v -= dt·d·v`).

## Determinism

`f64` operations in `BodyId` order, tombstone-stable iteration, no
hash iteration anywhere (the contact cache is a `BTreeMap`). Two runs
of the same command stream are bit-identical — verified by the
`deterministic_replay*` tests.
