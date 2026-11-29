# Fixed Timestep

Physics wants fixed `dt`; frames arrive at whatever cadence the
compositor gives. Behind `feature = "timing"`, `World::step_with`
glues the two via `smearor-commons-timing`'s `FixedTimestep`
accumulator:

```rust
use smearor_commons_timing::FixedTimestep;

let mut timestep = FixedTimestep::new(Duration::from_millis(16));

// per frame — whatever the display actually delivered
let ticks = world.step_with(&mut timestep, frame_dt);
```

`step_with` returns how many fixed ticks ran: `frame_dt` accumulates,
`ticks = acc / tick` steps run, the leftover stays banked. A stalled
frame is capped at `FixedTimestep::MAX_TICKS` (8) instead of spiraling
— the sim time lost is deliberately dropped.

<figure class="diagram">
  <img src="img/fixed-timestep.svg" alt="A 40 ms frame partitioned into two 16 ms ticks plus an 8 ms banked leftover; below, a body's previous and current poses are lerped by alpha 0.5 for the drawn position">
  <figcaption>40 ms of frame time → two <code>step()</code> ticks + 8 ms banked; the leftover fraction <code>α</code> interpolates <code>prev → cur</code></figcaption>
</figure>

## Render interpolation

Fixed ticks make bodies jump discretely; `Body::prev_position` /
`prev_angle` snapshot the pose before each step so a renderer can
blend `prev → cur` by the accumulator remainder:

```rust
let alpha = timestep.alpha();   // 0.0..1.0 leftover fraction
let draw_pos = body.prev_position.lerp(body.position, alpha);
```

The same-split invariant holds: 3 × 16 ms and 1 × 48 ms run the same
ticks and produce bit-identical poses (`frame_partition_invariant`
test).
