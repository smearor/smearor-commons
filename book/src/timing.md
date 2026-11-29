# smearor-commons-timing

Frame-timing vocabulary for the Smearor ecosystem — pure `std`
(`Instant`/`Duration`), no GUI, no backend, no drawing dependency.
One shared `FrameRate` newtype, a throttle for render loops, a meter
for what actually arrives, clocks for per-frame deltas and domain
time, and a fixed-timestep accumulator for deterministic simulation.

## What's inside

- [Rates & Limiting](./timing/rates.md) — `FrameRate`, the
  `FrameLimiter` budget gate, `FrameMeter` + `FrameStats` and the
  `FrameCount`/`AtomicFrameCount` counters
- [Clocks](./timing/clocks.md) — `DeltaClock` + `DeltaTick` with EMA
  `Smoothing`, `Timer` deadlines, `ScaledClock` domain time that can
  pause and scale
- [Fixed Timestep](./timing/timestep.md) — the `FixedTimestep`
  accumulator: `push`, `MAX_TICKS`, `leftover`, `alpha`

```mermaid
flowchart LR
    rate["FrameRate (fps)"] --> limiter["FrameLimiter.acquire → due?"]
    limiter --> paint["render callback"]
    meter["FrameMeter.record"] --> stats["FrameStats + achieved fps"]
    dt["wall time"] --> clock["DeltaClock.tick → DeltaTick"]
    dt --> step["FixedTimestep.push → n ticks"]
    scaled["ScaledClock"] --> domain["domain time: pause / scale"]
```

## The pieces at a glance

| Type | Role |
|---|---|
| `FrameRate` | the fps newtype everything shares — slider, config, compositor hint |
| `FrameLimiter` | turns a rate into render decisions — `acquire()` says *due*, `invalidate()` forces it |
| `FrameMeter` | counts arrived frames, reports achieved rate + `FrameStats` (mean/max/smoothed/overruns) |
| `DeltaClock` | per-frame wall delta as `DeltaTick` — raw `dt` plus EMA-`smoothed` |
| `Timer` | one-shot deadline for cooldowns and debounces |
| `ScaledClock` | domain time that pauses and scales — game time, scrub positions, replays |
| `FixedTimestep` | banks wall time, releases whole `tick`s — stable integrators at any render rate |

The limiter and the meter are deliberately separate halves: one
*decides* whether to paint, the other *measures* what happened — so a
CPU-bound rasterizer can throttle while a HUD shows the achieved rate
through the same vocabulary.
