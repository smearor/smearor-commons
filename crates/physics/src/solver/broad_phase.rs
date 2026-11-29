//! Uniform-grid pair enumeration — bodies are binned into a fixed
//! grid over the step's world bounds (cell size = the largest body
//! extent) and only cell neighbors pair up: O(n) instead of the naive
//! O(n²) sweep. [`BroadPhase`] holds the scratch buffers so a `step`
//! allocates nothing per call.

use crate::ArenaIndex;
use crate::Body;
use crate::Mobility;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// A candidate arena-index pair in stable order.
type Pair = (ArenaIndex, ArenaIndex);

/// The broadphase scratch state — AABB bounds plus the two pair lists
/// a step produces, kept allocated across steps.
#[derive(Debug)]
pub(crate) struct BroadPhase<U = ()> {
    /// Per-slot `(min, max)` bounds of this step's pose.
    bounds: Vec<Option<(Vec2<U>, Vec2<U>)>>,
    /// Per-slot `(is_dynamic, sleepable)` — the pair filter reads
    /// these compact flags instead of touching the ~200-byte `Body`
    /// structs per candidate pair.
    flags: Vec<Option<(bool, bool)>>,
    /// Pairs that reach the narrowphase.
    candidates: Vec<Pair>,
    /// Overlapping pairs skipped because both sides are provably
    /// frozen this step (resting or `Static` with an untouched
    /// pose) — their contacts carry over in the cache instead of
    /// re-testing.
    sleeping: Vec<Pair>,
    /// Per-slot poses at the last `pairs` call — the dirty check for
    /// `sleeping`: `prev_position` cannot detect external teleports
    /// (it is overwritten at step start before the broadphase runs),
    /// so pose changes are detected against this snapshot instead.
    last_poses: Vec<Option<(Vec2<U>, RotationRad)>>,
    /// Grid membership, `(flat cell, body index)`, sorted — the cell
    /// runs of this step. Any two overlapping bodies necessarily
    /// share a covered cell, so the pairs inside one run are the full
    /// candidate set regardless of cell size.
    entries: Vec<(u32, ArenaIndex)>,
    /// Deduplicated candidate pairs from the cell runs, sorted —
    /// the same pair order the naive sweep produced.
    pair_list: Vec<Pair>,
    /// Body extents for the median cell size — scratch.
    extents: Vec<f64>,
}

impl<U> BroadPhase<U> {
    /// An empty broadphase.
    pub(crate) fn new() -> Self {
        Self {
            bounds: Vec::new(),
            flags: Vec::new(),
            candidates: Vec::new(),
            sleeping: Vec::new(),
            last_poses: Vec::new(),
            entries: Vec::new(),
            pair_list: Vec::new(),
            extents: Vec::new(),
        }
    }

    /// Enumerates candidate arena-index pairs in stable order —
    /// `(candidates, sleeping)`. Skipped: pairs of two non-`Dynamic`
    /// bodies (two immovable objects have nothing to resolve), pairs
    /// of two frozen bodies (resting or `Static` with an untouched
    /// pose — reported as `sleeping` so the contact cache keeps them
    /// `Persisted` instead of emitting `Ended`), and pairs whose
    /// rotated-bounds AABBs do not overlap. Pair order matches the
    /// naive index sweep exactly: candidates and sleeping come out
    /// `(a, b)`-sorted.
    pub(crate) fn pairs(&mut self, bodies: &[Option<Body<U>>]) -> (&[Pair], &[Pair])
    where
        U: Copy,
    {
        self.bounds.clear();
        self.flags.clear();
        for (index, slot) in bodies.iter().enumerate() {
            self.bounds.push(slot.as_ref().map(|body| body.collider.aabb(body.position, body.angle)));
            self.flags.push(
                slot.as_ref()
                    .map(|body| (body.mobility.is_dynamic(), sleepable(body, self.last_poses.get(index)))),
            );
        }
        self.candidates.clear();
        self.sleeping.clear();
        self.pair_list.clear();
        self.entries.clear();
        let bounded = self.bounds.iter().flatten().count();
        if bounded < GRID_THRESHOLD {
            // small scenes: the index sweep is already sorted and
            // skips the grid setup — identical pair order, classified
            // directly without the intermediate pair list
            for a in 0..self.bounds.len() {
                if self.bounds[a].is_none() {
                    continue;
                }
                for b in a + 1..self.bounds.len() {
                    if self.bounds[b].is_some() {
                        self.classify(ArenaIndex::new(a), ArenaIndex::new(b));
                    }
                }
            }
            self.last_poses.clear();
            self.last_poses
                .extend(bodies.iter().map(|slot| slot.as_ref().map(|body| (body.position, body.angle))));
            return (&self.candidates, &self.sleeping);
        }
        if let Some((origin, cols, rows, cell)) = grid_layout(&self.bounds, &mut self.extents) {
            // Bin every body into the cells its bounds cover — pushed
            // in slot order, so members of one cell arrive
            // index-sorted.
            bin_bodies(&self.bounds, origin, cols, rows, cell, &mut self.entries);
            self.entries.sort_unstable();
            // Pairs inside one cell run — already index-ordered, so
            // (member[x], member[y]) is canonical.
            let mut run_from = 0;
            while run_from < self.entries.len() {
                let cell = self.entries[run_from].0;
                let mut run_to = run_from + 1;
                while run_to < self.entries.len() && self.entries[run_to].0 == cell {
                    run_to += 1;
                }
                for x in run_from..run_to {
                    for y in x + 1..run_to {
                        self.pair_list.push((self.entries[x].1, self.entries[y].1));
                    }
                }
                run_from = run_to;
            }
            self.pair_list.sort_unstable();
            self.pair_list.dedup();
        }
        // The filter chain is identical for both enumeration paths —
        // the grid only changes *which* pairs are enumerated, not how
        // they are classified.
        for i in 0..self.pair_list.len() {
            let (a_index, b_index) = self.pair_list[i];
            self.classify(a_index, b_index);
        }
        self.last_poses.clear();
        self.last_poses
            .extend(bodies.iter().map(|slot| slot.as_ref().map(|body| (body.position, body.angle))));
        (&self.candidates, &self.sleeping)
    }
}

/// The cap on total grid cells — a huge world with small bodies
/// would otherwise allocate a quadratic cell count; doubling the
/// cell size keeps pair finding correct (it only coarsens pruning).
const MAX_GRID_CELLS: u64 = 16_384;

/// Below this many bounded bodies the plain index sweep is cheaper
/// than the grid's setup — both paths emit the same sorted pair list.
const GRID_THRESHOLD: usize = 64;

/// Bins every body's bounds into the cells they cover — pushed in
/// slot order, so members of one cell arrive index-sorted.
fn bin_bodies<U: Copy>(bounds: &[Option<(Vec2<U>, Vec2<U>)>], origin: Vec2<U>, cols: u32, rows: u32, cell: f64, entries: &mut Vec<(u32, ArenaIndex)>) {
    for (index, bound) in bounds.iter().enumerate() {
        let Some((min, max)) = bound else {
            continue;
        };
        let column_from = cell_coordinate(min.x, origin.x, cell, cols);
        let column_to = cell_coordinate(max.x, origin.x, cell, cols);
        let row_from = cell_coordinate(min.y, origin.y, cell, rows);
        let row_to = cell_coordinate(max.y, origin.y, cell, rows);
        for row in row_from..=row_to {
            for column in column_from..=column_to {
                entries.push((row * cols + column, ArenaIndex::new(index)));
            }
        }
    }
}

/// The grid for this step's bounds: world origin, column/row count
/// and cell size. `None` when no body has bounds. The cell size is
/// the median body extent — robust against one huge static body
/// degenerating the grid to a single cell — grown until the cell
/// count fits [`MAX_GRID_CELLS`].
fn grid_layout<U: Copy>(bounds: &[Option<(Vec2<U>, Vec2<U>)>], extents: &mut Vec<f64>) -> Option<(Vec2<U>, u32, u32, f64)> {
    let mut origin = Vec2::new(f64::INFINITY, f64::INFINITY);
    let mut corner = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut extent = 0.0_f64;
    let mut any = false;
    for bound in bounds.iter().flatten() {
        any = true;
        origin.x = origin.x.min(bound.0.x);
        origin.y = origin.y.min(bound.0.y);
        corner.x = corner.x.max(bound.1.x);
        corner.y = corner.y.max(bound.1.y);
        extent = extent.max(bound.1.x - bound.0.x).max(bound.1.y - bound.0.y);
    }
    if !any {
        return None;
    }
    let mut cell = cell_size(bounds, extents, extent);
    let span = corner - origin;
    let mut cols = ((span.x / cell).ceil() as u32).max(1);
    let mut rows = ((span.y / cell).ceil() as u32).max(1);
    while u64::from(cols) * u64::from(rows) > MAX_GRID_CELLS {
        cell *= 2.0;
        cols = ((span.x / cell).ceil() as u32).max(1);
        rows = ((span.y / cell).ceil() as u32).max(1);
    }
    Some((origin, cols, rows, cell))
}

/// The grid cell size — the median body extent, so a single giant
/// static floor does not collapse every body into one cell (and a
/// body much smaller than the median still only covers the cells it
/// overlaps). `fallback` is the max extent for degenerate inputs.
fn cell_size<U: Copy>(bounds: &[Option<(Vec2<U>, Vec2<U>)>], extents: &mut Vec<f64>, fallback: f64) -> f64 {
    extents.clear();
    extents.extend(bounds.iter().flatten().map(|(min, max)| (max.x - min.x).max(max.y - min.y)));
    extents.sort_unstable_by(f64::total_cmp);
    extents.get(extents.len() / 2).copied().unwrap_or(fallback).max(f64::EPSILON)
}

/// The cell coordinate of `value` along one axis — the world bounds
/// start at `origin`, so every covered value is ≥ `origin` and the
/// truncation is a floor; clamped to the grid edge.
fn cell_coordinate(value: f64, origin: f64, cell: f64, count: u32) -> u32 {
    (((value - origin) / cell) as u32).min(count - 1)
}

impl<U> BroadPhase<U> {
    /// Routes one enumerated pair into `candidates` or `sleeping` —
    /// the filter reads the compact per-slot `flags`/`bounds` instead
    /// of the fat `Body` structs.
    fn classify(&mut self, a_index: ArenaIndex, b_index: ArenaIndex) {
        let (Some((a_dynamic, a_sleepable)), Some((b_dynamic, b_sleepable))) = (self.flags[a_index.as_usize()], self.flags[b_index.as_usize()]) else {
            return;
        };
        if !a_dynamic && !b_dynamic {
            return;
        }
        let (Some((a_min, a_max)), Some((b_min, b_max))) = (&self.bounds[a_index.as_usize()], &self.bounds[b_index.as_usize()]) else {
            return;
        };
        if a_max.x < b_min.x || b_max.x < a_min.x || a_max.y < b_min.y || b_max.y < a_min.y {
            return;
        }
        // only *overlapping* frozen pairs are reported as sleeping —
        // the check must stay behind the AABB test, else every frozen
        // pair lands in the list (O(n²) for a fully settled scene
        // instead of ~contact count).
        if a_sleepable && b_sleepable {
            self.sleeping.push((a_index, b_index));
            return;
        }
        self.candidates.push((a_index, b_index));
    }
}

/// Whether a body cannot change its contact state this step — resting
/// or immovable, and nobody touched its pose since the last `pairs`
/// call (`last` is that snapshot). A woken or moved body is not
/// sleepable: `apply_impulse` clears `resting`, integration and
/// external pose writes diverge from `last`.
fn sleepable<U>(body: &Body<U>, last: Option<&Option<(Vec2<U>, RotationRad)>>) -> bool {
    (body.resting || matches!(body.mobility, Mobility::Static)) && last.copied().flatten() == Some((body.position, body.angle))
}

impl<U> Default for BroadPhase<U> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Collider;
    use crate::Damping;
    use crate::Friction;
    use crate::Mass;
    use crate::Material;
    use crate::MomentOfInertia;
    use crate::collider::Circle;
    use smearor_commons_geometry::Fraction;

    fn material() -> Material {
        Material::new(Fraction::new(0.5), Friction::ZERO, Damping::ZERO)
    }

    fn circle(x: f64, y: f64, radius: f64) -> Body<()> {
        let mut body = Body::dynamic(Mass::new(1.0), MomentOfInertia::new(1.0), Collider::from(Circle::new(radius).unwrap()), material()).unwrap();
        body.position = Vec2::new(x, y);
        body
    }

    /// The reference scan the grid must reproduce — the naive O(n²)
    /// sweep over the same bounds, independently reimplemented.
    fn exhaustive(slots: &[Option<Body<()>>], last: &[Option<(Vec2<()>, RotationRad)>]) -> (Vec<Pair>, Vec<Pair>) {
        let mut candidates = Vec::new();
        let mut sleeping = Vec::new();
        for a in 0..slots.len() {
            for b in a + 1..slots.len() {
                let (Some(a_body), Some(b_body)) = (&slots[a], &slots[b]) else {
                    continue;
                };
                if !a_body.mobility.is_dynamic() && !b_body.mobility.is_dynamic() {
                    continue;
                }
                let (a_min, a_max) = a_body.collider.aabb(a_body.position, a_body.angle);
                let (b_min, b_max) = b_body.collider.aabb(b_body.position, b_body.angle);
                if a_max.x < b_min.x || b_max.x < a_min.x || a_max.y < b_min.y || b_max.y < a_min.y {
                    continue;
                }
                if sleepable(a_body, last.get(a)) && sleepable(b_body, last.get(b)) {
                    sleeping.push((ArenaIndex::new(a), ArenaIndex::new(b)));
                    continue;
                }
                candidates.push((ArenaIndex::new(a), ArenaIndex::new(b)));
            }
        }
        (candidates, sleeping)
    }

    #[test]
    fn grid_pairs_match_exhaustive_scan() {
        // a deterministic scattered scene with tombstone gaps and a
        // static wall, plus a second call with every dynamic frozen —
        // the grid's candidates and sleeping lists must equal the
        // exhaustive scan's
        let mut rng = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        let mut slots: Vec<Option<Body<()>>> = Vec::new();
        for _ in 0..64 {
            slots.push(Some(circle((next() % 400) as f64, (next() % 300) as f64, 4.0 + (next() % 8) as f64)));
            if next() % 5 == 0 {
                slots.push(None);
            }
        }
        let mut wall = Body::<()>::static_body(Collider::from(crate::Obb::new(Vec2::new(200.0, 10.0)).unwrap()), material());
        wall.position = Vec2::new(200.0, 320.0);
        slots.push(Some(wall));

        let mut broad = BroadPhase::new();
        let (candidates, sleeping) = broad.pairs(&slots);
        let (expected_candidates, expected_sleeping) = exhaustive(&slots, &[]);
        assert_eq!(candidates, expected_candidates.as_slice());
        assert_eq!(sleeping, expected_sleeping.as_slice());

        for body in slots.iter_mut().flatten() {
            body.resting = true;
        }
        let (candidates, sleeping) = broad.pairs(&slots);
        let last: Vec<Option<(Vec2<()>, RotationRad)>> = slots.iter().map(|slot| slot.as_ref().map(|body| (body.position, body.angle))).collect();
        let (expected_candidates, expected_sleeping) = exhaustive(&slots, &last);
        assert_eq!(candidates, expected_candidates.as_slice());
        assert_eq!(sleeping, expected_sleeping.as_slice());
    }
}
