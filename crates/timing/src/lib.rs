//! Frame-timing vocabulary for the Smearor ecosystem.
//!
//! [`FrameRate`] is the unit newtype (frames per second) everything
//! shares: a UI slider, a config value, a compositor hint.
//! [`FrameLimiter`] turns a rate into render decisions — software
//! rasterizers and other CPU-bound painters consult it to skip frames
//! nobody would see. [`FrameMeter`] is the complementary instrument:
//! it counts frames as they actually arrive and reports the achieved
//! rate plus frame-time statistics for metrics readouts. [`DeltaClock`]
//! samples the per-frame wall-clock delta a loop consumes (EMA-smoothed
//! for jitter-tolerant integration), [`Timer`] is the one-shot deadline
//! for cooldowns and debounces, and [`ScaledClock`] carries domain time
//! that can pause and scale — game time, scrub positions, replays.
//! [`FixedTimestep`] goes the other direction:
//! simulation code (games, deterministic animation) accumulates wall
//! time and consumes it in fixed `tick` slices, keeping integrators
//! stable at any render rate. [`Stat`] is the average+peak accumulator
//! behind periodic pipeline metrics; [`ReportWindow`] paces their
//! emission to a fixed cadence.
//!
//! Pure `std` (`Instant`/`Duration`) — no GUI, no backend, no drawing
//! dependency, so consumers from GTK demos to headless sims can share
//! the same timing vocabulary.

mod atomic_frame_count;
mod delta_clock;
mod delta_tick;
mod fixed_timestep;
mod frame_count;
mod frame_limiter;
mod frame_meter;
mod frame_rate;
mod frame_stats;
mod milliseconds;
mod report_window;
mod scaled_clock;
mod smoothing;
mod stat;
mod timer;

pub use atomic_frame_count::AtomicFrameCount;
pub use delta_clock::DeltaClock;
pub use delta_tick::DeltaTick;
pub use fixed_timestep::FixedTimestep;
pub use frame_count::FrameCount;
pub use frame_limiter::FrameLimiter;
pub use frame_meter::FrameMeter;
pub use frame_rate::FrameRate;
pub use frame_stats::FrameStats;
pub use milliseconds::Milliseconds;
pub use report_window::ReportWindow;
pub use scaled_clock::ScaledClock;
pub use smoothing::Smoothing;
pub use stat::Stat;
pub use timer::Timer;
