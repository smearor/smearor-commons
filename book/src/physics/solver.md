# Solver

`World::step(dt)` runs one fixed-size pass — the same seven steps in
the same order every tick, which is what makes the simulation
replayable.

```mermaid
flowchart TD
    s1["Damping &amp; kinematic velocities"] --> s2["Integrate position/angle (snapshot prev)"]
    s2 --> s3["Broadphase: uniform grid + AABB prefilter"]
    s3 --> s4["Narrowphase: Collision manifolds (joint pairs filtered)"]
    s4 --> s5["Warm start: contact + joint seeds"]
    s5 --> s6["Spring impulses (explicit, once per step)"]
    s6 --> s7["Iterations: joint rows, then contacts"]
    s7 --> s8["Baumgarte positional correction (contacts + joints)"]
    s8 --> s9["Contact lifecycle &amp; rest bookkeeping"]
```

## Broadphase

Uniform grid over the step's world bounds — every body is binned
into the cells its `aabb` covers and only pairs sharing a cell reach
the filter stage: O(n) instead of a pair sweep. Two details keep the
output identical to a sorted index scan:

- The cell size is the **median** body extent — one huge static edge
  (a table wall) cannot collapse the world into a single cell — and
  below 64 bounded bodies the plain sorted sweep runs instead, where
  grid setup would cost more than it saves.
- The pair list comes out sorted and deduplicated — the exact
  `(a, b)` order a naive sweep would emit, which the determinism
  contract keys on.

Two filters then classify each pair against compact per-slot flags
(no `Body` loads): pairs of two non-`Dynamic` bodies never reach the
narrowphase, and **sleepable** pairs — both sides `resting`/`Static`
*and* untouched since the last call — skip it too and surface as
`sleeping`, so the contact cache keeps them `Persisted` instead of
emitting `Ended`. A teleport or an `apply_impulse` wake re-enters the
test next step.

<figure class="diagram">
  <img src="img/uniform-grid.svg" alt="Bodies binned into a uniform grid — the highlighted query body's AABB covers four cells, and only the bodies sharing those cells become pair candidates">
  <figcaption>a query body pairs up only with bodies inside the cells its <code>aabb</code> covers — everything else is skipped without a distance test</figcaption>
</figure>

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

Before the first pass the solver **warm-starts** persisting
contacts: each manifold point carries a feature id (`incident edge
× 2 + endpoint` on polygons, the segment index for circle×polygon,
`0` for circle×circle) and last step's accumulated normal impulse is
re-applied at the current pose. A settled contact starts converged —
the iteration count becomes a cap rather than the working point, and
the loop breaks on the first pass that applies nothing.

Per contact point per iteration (`SolverConfig.iterations` ≈ 8):

- **Effective mass** `K = invM1 + invM2 + invI1·(r1×n)² + invI2·(r2×n)²`
  — off-center hits trade linear for angular velocity,
  `Δω = invI·cross(r, j·n)`.
- **Restitution** `e = max(e_a, e_b)`.
- **Accumulated impulses** — each point accumulates its normal
  impulse (`Collision.accumulated`); a stored impulse that overshot
  bleeds back toward the impact's target separating velocity
  `e·|vn_impact|`, never below zero. The accumulator is what the
  next step's warm start re-applies.
- **Coulomb friction** `|j_t| ≤ μ·j_n` with `μ = sqrt(μ_a·μ_b)`;
  `μ = 0` is a frictionless pair.
- **Baumgarte** positional correction at `β ≈ 0.2` above the `Slop`
  threshold — linear only, it sinks penetration without adding spin.

[Joints](./joints.md) share the loop: `Rigid`/`Hinge`/`Slide`/
`Distance` decompose into solver rows (same `K` denominators, same
accumulated-impulse scheme via `joint_seed`) that run *before* the
contact pass each iteration — hard contacts keep the last word, and
the early-out short-circuits on `joints | contacts` together.
Positional correction handles them too, additionally correcting the
angular rows `Rigid`/`Slide` carry (angle drift is monotonic, so no
slop applies — unlike contacts, which stay linear-only).

## Damping

`v *= 1 / (1 + dt·damping)`, `ω` likewise — the box2d factor form,
which is stable at any `dt` (unlike a naive `v -= dt·d·v`).

## Curl

`Curl` is a consumer-side coefficient, not a solver term: a
spinning body's flight direction turns `ω·curl` rad per second,
in the spin's sense — the Magnus-style drift of a cut shot.
`Curl::turn(spin, dt)` yields the `RotationRad` the consumer
rotates `body.velocity` by per step, so the bend preserves speed
and composes with damping; `0` keeps the classic straight glide.

<figure class="diagram">
  <img src="img/curl.svg" alt="A spinning body's velocity rotates by omega times curl every step, arcing its flight away from the straight line a curl of zero would keep">
  <figcaption>the bend is a rotation of v, not a force - |v| stays</figcaption>
</figure>

## Determinism

`f64` operations in `BodyId` order, tombstone-stable iteration, no
hash iteration anywhere (the contact cache is a pair-sorted `Vec`
merged linearly each step — the `BTreeMap` answer to hash-order
leaks, only cheaper). Two runs of the same command stream are
bit-identical — verified by the `deterministic_replay*` tests.
