# Rates & Limiting

## `FrameRate` — the shared fps newtype

```rust
pub struct FrameRate(pub f64);

impl FrameRate {
    pub const DEFAULT: Self = Self(60.0);
    pub const fn new(fps: f64) -> Self;
    pub fn frame_budget(self) -> Duration;   // 1 / fps
    pub fn exceeds(self, other: Self) -> bool;
}
```

Everything timing-related speaks `FrameRate` — a UI slider, a config
value, a compositor hint. `frame_budget()` is the duration one frame
may take under the cap; `exceeds` compares without float fuzz.

## `FrameLimiter` — the render throttle

A lock-free budget gate (`Send + Sync`) for render callbacks:
`acquire()` returns `true` at most once per `rate.frame_budget()` and
records the instant, so the next frame becomes due one budget later.
`invalidate()` forces the next `acquire()` due immediately — call it
when the scene changed for non-time reasons (input, resize, zoom), so
skipping a frame never delays feedback.

<figure class="diagram">
  <img src="img/frame-budget.svg" alt="Timeline of acquire calls against a 16.7 ms budget — the first call and every call after a full budget are due; calls inside the budget are throttled; invalidate forces the next call due">
  <figcaption><code>acquire()</code> is due once per <code>frame_budget()</code> — <code>invalidate()</code> makes the next call due regardless of elapsed time</figcaption>
</figure>

`set_rate` takes `&self` (the cap is an atomic bit pattern), so a
controls slider retunes a running loop; already-elapsed time counts
toward the *new* budget.

## `FrameMeter` — what actually arrived

The complementary instrument: `record()` a frame as it happens (or
`record_frames(n)` for batch paths), then read:

- `sample()` — rate over the sampling window; `average()` — since
  epoch; `last_rate()` — the most recent window
- `record_frame_time(dt)` — feeds the `FrameStats` track
- `stats()` → `FrameStats { samples, mean, max, smoothed, overruns }` —
  `overruns` counts frames exceeding the `set_target` budget: the jank
  counter
- `reset()` — restart both tracks

`FrameCount` is the u64 newtype for totals; `AtomicFrameCount` the
thread-safe counter behind `record_frames`.
