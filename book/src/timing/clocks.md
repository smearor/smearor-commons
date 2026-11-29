# Clocks

## `DeltaClock` — per-frame wall deltas

`tick()` returns a `DeltaTick { dt, smoothed }`: the raw wall time
since the previous tick, and its exponential moving average for
jitter-tolerant integration.

<figure class="diagram">
  <img src="img/ema-smoothing.svg" alt="Jittery raw frame deltas as bars with a nearly flat EMA line through them — the smoothed value absorbs frame-time spikes">
  <figcaption>raw <code>dt</code> jitters frame to frame; the EMA (α = <code>Smoothing::DEFAULT</code> 0.1) gives integrators a steady estimate</figcaption>
</figure>

`Smoothing` is the EMA weight `α ∈ [0, 1]`: `OFF` freezes the estimate
at the first sample, `FULL` disables smoothing (`smoothed == dt`),
`DEFAULT` is `0.1`. The first tick seeds the EMA with its raw `dt`.
`elapsed()` reports wall time since construction; `reset()` restarts
both tracks.

## `Timer` — one-shot deadlines

```rust
let timer = Timer::new(Duration::from_millis(200));
timer.is_expired();   // past the deadline?
timer.remaining();    // time left (saturates at zero)
timer.progress();     // elapsed / duration in 0.0..=1.0
timer.restart(d);     // restart with a new duration
```

The cooldown/debounce primitive — `progress` doubles as the eased
weight for UI effects like a fading highlight.

## `ScaledClock` — domain time that pauses and scales

Wall time always advances; domain time shouldn't. `ScaledClock`
carries a `scale` factor and a running flag — `elapsed()` reports
scaled domain time, `real_elapsed()` the untouched wall time:

- `pause()` freezes `elapsed()` (but not `real_elapsed()`)
- `resume()` continues accumulating under the current scale
- `set_scale(2.0)` doubles playback; `0.5` half-speed; `0.0` a pause
  that keeps the running flag
- `reset()` zeroes both tracks

<figure class="diagram">
  <img src="img/scaled-clock.svg" alt="Cumulative elapsed time over wall time: real time climbs linearly while domain time runs at 1x, flattens during pause, resumes at half speed, then doubles">
  <figcaption>domain time (cyan) runs 1×, pauses flat, resumes at 0.5×, then 2× — wall time (gray) never notices</figcaption>
</figure>

Game time, scrub positions, replay speed — anywhere a clock must not
simply follow the wall.
