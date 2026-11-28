//! `DEMO_STATS` instrumentation — per-op call counts and timings,
//! a pass-through when the env var is absent.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Instant;

use smearor_commons_drawing::prelude::*;

/// `DEMO_STATS` gate — resolved once; when unset [`timed`] is a pass-through.
fn stats_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("DEMO_STATS").is_ok())
}

thread_local! {
    /// Per-op accumulated raster time for `DEMO_BENCH` — call count and total nanoseconds.
    static OP_TIMES: RefCell<BTreeMap<&'static str, (u64, u128)>> = const { RefCell::new(BTreeMap::new()) };
}

/// Times one composite op for `DEMO_STATS` — a pass-through when the env
/// var is absent so the live demo pays nothing for the instrumentation.
pub(super) fn timed<T: DrawOps>(t: &mut T, name: &'static str, draw: impl FnOnce(&mut T) -> Result<(), T::Error>) -> Result<(), T::Error> {
    if !stats_enabled() {
        return draw(t);
    }
    let started = Instant::now();
    let out = draw(t);
    OP_TIMES.with(|times| {
        let mut times = times.borrow_mut();
        let entry = times.entry(name).or_default();
        entry.0 += 1;
        entry.1 += started.elapsed().as_nanos();
    });
    out
}

/// Prints the `DEMO_STATS` per-op table — total share first.
pub fn dump_stats() {
    OP_TIMES.with(|times| {
        let mut rows: Vec<(&'static str, u64, u128)> = times.borrow().iter().map(|(n, (c, ns))| (*n, *c, *ns)).collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.2));
        for (name, calls, nanos) in rows {
            eprintln!(
                "{name:20} calls={calls:6}  total={:10.3} ms  avg={:8.1} us",
                nanos as f64 / 1e6,
                nanos as f64 / calls as f64 / 1e3
            );
        }
    });
}
