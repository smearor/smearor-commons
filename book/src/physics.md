# smearor-commons-physics

Deterministic 2D rigid-body simulation for the table domain — pure
`std`, headless and unit-tagged: a `World<U>` steps generational bodies
through a fixed pipeline and reports typed contact events.

## What's inside

- [Bodies](./physics/bodies.md) — `Body`, the `Mobility` kinds, the
  generational `BodyId` arena, rest state
- [Colliders](./physics/colliders.md) — `Circle`, `Obb` and `Convex`
  colliders, `Material` combine rules
- [Joints](./physics/joints.md) — `Joint` binds two bodies: `Spring`
  as an explicit damped force, `Rigid`/`Hinge`/`Slide`/`Distance` as
  warm-started solver rows, `collide_connected` narrowphase filter
- [Solver](./physics/solver.md) — the fixed pipeline: uniform-grid
  broadphase with sleeping pairs, SAT narrowphase, warm-started
  sequential impulses with rotation, Coulomb friction, Baumgarte
  correction
- [Events](./physics/events.md) — `Contact` + `ContactKind`
  (`Began`/`Persisted`/`Ended`) and the `rested()` flank
- [Fixed Timestep](./physics/timestep.md) — `step_with` accumulator
  glue and `prev → cur` render interpolation
- [Snapshots](./physics/snapshots.md) — serde world snapshots with
  stable `BodyId`s and preserved tombstones

```mermaid
flowchart LR
    forces["damping + kinematics"] --> integrate["integrate poses"]
    integrate --> broad["AABB broadphase"]
    broad --> narrow["narrowphase: circle/SAT"]
    narrow --> warm["warm start + spring impulses"]
    warm --> impulses["sequential impulses: joints + contacts"]
    impulses --> positions["Baumgarte correction"]
    positions --> events["contact lifecycle + rest"]
```

## Design anchors

- **One rotation source** — colliders store *extents only*; position
  and `angle` live on `Body`. A collider type that cached its own
  orientation could disagree with the body's pose and silently break
  SAT.
- **Generational arena, not ECS** — `BodyId` is `ArenaIndex` +
  `GenerationCounter`; bodies are simulation objects iterated in
  stable `BodyId` order. A removal tombstones its slot — replay
  replays the same index reuse and the same `BodyId` sequence.
- **f64 core, typed everywhere** — the solver core is `f64` (enough
  for the table domain, SIMD-friendly); every boundary is a newtype
  (`Mass`, `Speed`, `PenetrationDepth`, `BaumgarteFactor`, …) or a
  geometry quantity (`Vec2<U>`, `Distance<U>`, `Radians`). Adjacent
  `f64`/`u32` fields can't be swapped silently.
- **Determinism as a contract** — `f64` operations in `BodyId`
  order, tombstones carried across snapshots. Two identical command
  streams produce bit-identical states — the property the floating
  board's event sourcing relies on.

## Feature gates

- `schemars` — `JsonSchema` for the public types
- `timing` — `World::step_with`, the `FixedTimestep` accumulator glue
- `async-graphql`, `zbus` — transport facades like every other crate

## At a glance

```rust
use smearor_commons_physics::*;
use std::time::Duration;

let mut world = World::<()>::default();
let tile = world.insert(
    Body::dynamic(Mass::new(1.0), MomentOfInertia::new(0.5),
                  Collider::Circle(Circle::new(10.0).unwrap()), Material::default())
        .unwrap(),
);
world.step(Duration::from_millis(16));
for contact in world.contacts() {
    println!("{:?} {:?} at {:?}", contact.pair, contact.kind, &contact.points[..contact.count]);
}
```
