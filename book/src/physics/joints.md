# Joints

A `Joint` binds two bodies — a durable relation the solver enforces
every step. Two solver strategies share the type: `Spring` applies an
explicit damped force each step (soft, cheap), while `Rigid`,
`Hinge`, `Slide` and `Distance` are *solved constraints* —
sequential-impulse rows inside the `iterations` loop, warm-started
like contacts.

## JointKind — five relations

| Kind | Enforced | Free | Rows |
|---|---|---|---|
| `Spring(cfg)` | nothing hard — `F = −k·(dist−L)·n̂ − c·v_rel·n̂` per step | everything | explicit pass, no rows |
| `Rigid` | anchor coincidence + relative angle | — | 2 linear + 1 angular |
| `Hinge` | anchor coincidence | relative angle — a pivot | 2 linear |
| `Slide { axis }` | rail offset ⊥ `axis` + relative angle | sliding along `axis` | 1 linear + 1 angular |
| `Distance { min, max }` | anchor distance stays in the band | inside the band | 1 one-sided linear |

<figure class="diagram">
  <img src="img/joint-kinds.svg" alt="Five joint miniatures: Spring — two bodies joined by a coil between their anchors with a rest-length bracket; Hinge — body b pivoted on a shared anchor with a free rotation arc; Rigid — the same pivot plus a locked relative-angle mark; Slide — body b riding a dashed axis through a fixed offset brace with a ghost at a second rail position; Distance — min and max dashed rings around body a's anchor, body b resting inside the band">
  <figcaption>the five <code>JointKind</code>s — anchors (yellow dots) are sampled world-side each step; green marks the locked parts, dashed gray the free motion</figcaption>
</figure>

## Creating

`World::insert_joint` samples the rest state once into `captured` —
the relative-angle offset for `Rigid`/`Slide`, the rail offset for
`Slide` — so a joint inserted in an already-correct pose is born
satisfied.

```rust
let leash = world.insert_joint(Joint::new(
    card, Vec2::new(0.0, 0.0),
    finger, Vec2::new(0.0, 0.0),
    JointKind::Spring(SpringConfig::critically_damped(
        Stiffness::new(10.0), Mass::new(1.0), Distance::new(30.0))),
));
```

- `collide_connected` defaults to `false` — the pair is filtered out
  of the narrowphase. Without the filter the contact solver pushes
  the joined bodies apart while the joint pulls them together: a
  per-step tug of war (Box2D's `collideConnected` exists for the same
  reason).
- Removing either body auto-removes its joints inside `World::remove`
  — mirroring collider-unregister; `remove_joint`, `joint(id)`,
  `joints()` and `joints_mut()` round out the API.
- `joint.world_distance(&world)` returns the anchor separation —
  the tear-off hook for consumers that break a joint past a
  threshold.

## The spring (stage A)

`SpringConfig` carries `Stiffness` k, `SpringDamping` c — a force
coefficient on relative approach velocity, deliberately *not* the
dimensionless exponential-decay `Damping` on bodies — and the
`Distance<U>` rest length (`0.0` targets anchor coincidence, a
wobbling cluster). `critically_damped(k, m_eff, L)` computes
`c = 2·√(k·m_eff)` from the *effective* mass `1/(invM_a + invM_b)` —
a kinematic end contributes `invM = 0`, so a leash on a kinematic
driver gets `m_eff = m_a`, not `m_a/2`.

The pass runs once per step, after the contact warm start and before
the iterations loop: `J = F·dt` at both world anchors via
`apply_impulse_at` — torque through the lever comes free, and
kinematic/static ends absorb nothing by construction
(`InverseMass::ZERO`). Explicit integration holds while
`k·dt/m_eff < 2` — stiffer springs want substeps (`step(dt/4)`).

## The solved constraints (stage B)

Setup builds each constraint's rows once per step — the `Collision`
counterpart: world anchors, lever arms, `K` denominators
`invM_a + invM_b + invI·(r×n̂)²`, the signed violation and a stable
`RowFeature` per row. Inside `iterations` the joint pass runs *before*
the contact pass (hard contacts get the last word of each iteration),
and the early-out is `applied = joints | contacts` — a converged half
can't cancel the other's loop.

- `Hinge`/`Rigid`/`Slide` rows are **two-sided equalities** —
  unclamped accumulators, they push *and* pull.
- `Distance` rows are **one-sided**, like contacts: active only
  outside `min..max`, accumulator clamped `≥ 0`. `RowFeature` keeps
  the `DistanceMax`/`DistanceMin` sides distinct — a violation that
  flips sides between steps finds no seed and cold-starts instead of
  applying a backwards impulse.

`joint_seed` warm-start mirrors `warm` exactly — `JointSeed`s sorted
by `JointId`, accumulated impulses re-applied at setup before the
first iteration, and serde-carried so a snapshot replays
bit-identically.

`correct_joint_positions` runs after the contact Baumgarte pass:
`β·(|err| − slop)` inverse-mass-weighted along each linear axis, plus
`β·err` on the angular row *without* slop — angle drift is monotonic,
never micro-jitter, so it always corrects (contacts deliberately stay
linear-only; a joint holds a durable relation where drift would
accumulate). `SolverConfig::joint_position_correction = false`
bypasses the whole pass for consumers that only want the velocity
solve.

## Rest rule

A joint pair skips building only when *both* endpoints `resting` is
true **and** every row error sits under the slops. A joint with a
moving `Kinematic`/`Static` side always rebuilds — those endpoints
never carry `resting` — so a driven leash on a sleeping card wakes
and follows instead of freezing.

## `JointId` — same generational arena as `BodyId`

`JointArena` mirrors `BodyArena`: `ArenaIndex` + `GenerationCounter`,
tombstoned removals, stale ids return `None`, iteration in `JointId`
order — and it serializes like `warm`: joints steer the following
steps' dynamics, so the snapshot must carry them for a bit-identical
replay.
