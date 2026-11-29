# Snapshots

`serde` is unconditional — `World<U>` serializes whole, and the
snapshot is *replayable*: a restored world continues bit-identically.

## What survives — and what doesn't

Serialized: the `BodyArena` **including generations and the free
list** — `BodyId`s stay stable, tombstones stay tombstones, slot reuse
replays the same generation bump — and the `JointArena` the same way.
Every body's pose, velocities, `prev_*`, `resting` flag, collider,
material, plus `SolverConfig` and the **warm-start seeds** (`WarmSeed`
per live pair, `JointSeed` per live joint) — the accumulated impulses
steer the next steps' dynamics, so the snapshot must carry them to
continue bit-identically.

Skipped as transient step outputs: `contacts`, `rested`, and the
`ContactCache` — a pair that was touching before the snapshot
re-emits `Began` after load. That is deliberate: snapshot consumers
get a fresh event baseline rather than a resurrected `Persisted`.

```rust
let json = serde_json::to_string(&world)?;
let mut restored: World<()> = serde_json::from_str(&json)?;
// ids, poses, velocities identical — step() continues deterministically
```

## The float-roundtrip caveat

`serde_json`'s default parser can lose 1 ULP on `f64`; the
bit-identical roundtrip requires enabling serde_json's
`float_roundtrip` feature somewhere in the dependency graph (physics'
own test suite pulls it in as a dev-dependency). Bincode and other
binary formats are exact regardless.
