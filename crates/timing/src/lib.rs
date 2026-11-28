//! Frame-timing vocabulary for the Smearor ecosystem.
//!
//! [`FrameRate`] is the unit newtype (frames per second) everything
//! shares: a UI slider, a config value, a compositor hint.
//! [`FrameLimiter`] turns a rate into render decisions — software
//! rasterizers and other CPU-bound painters consult it to skip frames
//! nobody would see. [`FrameMeter`] is the complementary instrument:
//! it counts frames as they actually arrive and reports the achieved
//! rate for metrics readouts. [`FixedTimestep`] goes the other direction:
//! simulation code (games, deterministic animation) accumulates wall
//! time and consumes it in fixed `tick` slices, keeping integrators
//! stable at any render rate.
//!
//! Pure `std` (`Instant`/`Duration`) — no GUI, no backend, no drawing
//! dependency, so consumers from GTK demos to headless sims can share
//! the same timing vocabulary.

mod fixed_timestep;
mod frame_limiter;
mod frame_meter;
mod frame_rate;

pub use fixed_timestep::FixedTimestep;
pub use frame_limiter::FrameLimiter;
pub use frame_meter::FrameMeter;
pub use frame_rate::FrameRate;
