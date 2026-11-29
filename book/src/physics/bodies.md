# Bodies

A `Body` is a simulation object in a `World<U>`: world-space pose
(`position` + `angle`), linear and angular velocities, the previous
pose for render interpolation, plus the `collider`, `material` and
`mobility` the solver reads.

## Mobility — the hierarchy stays explicit

```rust
pub enum Mobility {
    /// Mass-driven; the solver moves it.
    Dynamic { mass: Mass, inertia: MomentOfInertia },
    /// Scripted; infinite mass, moves other bodies.
    Kinematic,
    /// Immovable; a collider without motion.
    Static,
}
```

The enum *is* the invariant: inverse mass/inertia are derived
(`mobility.inverse_mass()` / `inverse_inertia()` — `Kinematic`/`Static`
return `InverseMass::ZERO` = infinite mass), so a dynamic body can
never end up `mass == 0` by construction. `Body::dynamic` validates
positivity (`InvalidMass` carries the rejected `Mass`/
`MomentOfInertia` values).

## `BodyId` — generational arena

`World` stores bodies in a `BodyArena`: slot + generation. A stale id
— one whose slot was reused — returns `None` instead of resurrecting
the wrong body, and tombstones keep the iteration order stable across
removals and snapshots.

```rust
let id = world.insert(Body::static_body(collider, Material::default()));
world.remove(id);            // tombstones the slot
assert!(world.body(id).is_none());   // stale id — dead for good
```

## Resting

A dynamic body below `SolverConfig.rest_threshold` (a `Speed`) and
`rest_angular_threshold` (an `AngularVelocity`) for `rest_steps`
consecutive steps flips `resting`, freezes `v = ω = 0` and lands once
in `World::rested()` — a flank, not a level. A purely *spinning* body
does not count as resting; any contact or impulse wakes it.

## Manipulating bodies

- `World::apply_impulse(id, impulse, point)` — adds linear velocity
  *and* angular velocity via `offset = point − position`; a no-op on
  kinematic/static bodies and missing ids.
- `World::set_kinematic_state(id, state)` — deterministic scripted
  motion: the world derives `v = Δp/dt`, `ω = Δθ/dt` at the next step,
  so scripted bodies push dynamic ones with a real velocity instead of
  teleporting.
- `Body::velocity_at(offset)` — `v + ω×r`, the velocity of a material
  point (used internally for contact velocities; public for tooling).
