# Fixed Timestep

`FixedTimestep` banks wall-clock time and releases it in fixed `tick`
slices — the classic *accumulator* pattern that keeps integrators
stable at any render rate.

<figure class="diagram">
  <img src="img/accumulator.svg" alt="push adds elapsed wall time to a leftover bank; whole 16 ms ticks are released as step calls while the sub-tick remainder stays banked as the alpha fraction; beyond 8 ticks the excess is discarded">
  <figcaption><code>push(elapsed)</code> banks time → whole ticks release → the sub-tick remainder stays as <code>leftover</code>, or <code>alpha</code> = leftover/tick</figcaption>
</figure>

## The contract

```rust
let mut stepper = FixedTimestep::new(Duration::from_millis(16));

let ticks = stepper.push(frame_dt);   // whole ticks due, ≤ MAX_TICKS
for _ in 0..ticks {
    sim.step(stepper.tick());
}
let alpha = stepper.alpha();          // leftover / tick in 0..=1
```

- `push(elapsed) -> u32` — adds to `leftover`, returns how many whole
  `tick`s became due
- `tick()` / `leftover()` — the configured slice and the banked
  remainder
- `alpha()` — `leftover / tick`, the interpolation weight toward the
  next state for render smoothing (see the physics crate's
  `prev → cur` blend)
- `MAX_TICKS = 8` — the spiral-of-death guard: a push releasing more
  than 8 ticks returns `MAX_TICKS` and **discards** the excess, so a
  stalled frame can never queue unbounded catch-up work

## Why fixed ticks

Integrating `v·dt` with arbitrary `dt` makes the same input produce
different trajectories depending on frame pacing. Banked fixed ticks
decouple *simulation time* from *frame time*: 3 × 16 ms and 1 × 48 ms
run the same three ticks — which is what determinism and replay need.
