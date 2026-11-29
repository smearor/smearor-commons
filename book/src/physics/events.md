# Events

A step's outputs are two typed streams — `World::contacts()` and
`World::rested()` — read them after `step`, they're replaced next
step.

## `Contact` + `ContactKind`

```rust
pub struct Contact<U> {
    /// Canonical pair — the lower `BodyId` first.
    pub pair: (BodyId, BodyId),
    /// Lifecycle of the pair this step.
    pub kind: ContactKind,
    /// Contact normal (unit `U` vector), oriented a → b.
    pub normal: Vec2<U>,
    /// Contact points (1–2), world space — the first `count`
    /// entries are the manifold.
    pub points: [Vec2<U>; 2],
    /// How many entries of `points` are valid.
    pub count: usize,
    /// Penetration depth along `normal`.
    pub depth: PenetrationDepth,
}
```

- `Began` — the pair touched this step for the first time (or again
  after separation — a recollision is a fresh `Began`).
- `Persisted` — the pair stayed in contact; the manifold is refreshed.
  A pair the broadphase skipped as *sleeping* (both bodies frozen and
  untouched) also surfaces as `Persisted`, carrying the last manifold —
  an identical pose would reproduce an identical contact anyway.
- `Ended` — the pair separated this step, emitted **once** with the
  last known manifold, so a consumer can still draw the separation.
  Removing a body emits `Ended` for each of its live contacts the same
  way.

<figure class="diagram">
  <img src="img/contact-lifecycle.svg" alt="Three stages of one contact pair: overlapping circles emit Began, then Persisted while touching, then a single Ended carrying the last manifold once separated">
  <figcaption>one pair walks Began → Persisted* → Ended — after <code>Ended</code> the cache forgets it and stays silent</figcaption>
</figure>

## The cache, and why `BTreeMap`

A `ContactCache` remembers live pairs between steps; classification is
a set-difference over fresh vs. cached pairs. It is a `BTreeMap`, not
a `HashMap` — hash iteration order would leak into `contacts()` and
break the determinism contract. `contacts()` is sorted by canonical
pair; identical runs emit identical event lists.

## `rested()`

The other flank: `BodyId`s whose `resting` flag *flipped to true*
this step. Sustained rest reports nothing; waking and re-settling
fires again. Pair it with `contacts()` to drive both "a tile landed"
sound and "the pile settled" UI.
