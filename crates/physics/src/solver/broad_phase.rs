//! Naive O(n²) pair enumeration with an AABB prefilter — sufficient
//! for `n ≲ 100` bodies on a board; a uniform grid is the documented
//! P4 upgrade. [`BroadPhase`] holds the scratch buffers so a `step`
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
}

impl<U> BroadPhase<U> {
    /// An empty broadphase.
    pub(crate) fn new() -> Self {
        Self {
            bounds: Vec::new(),
            candidates: Vec::new(),
            sleeping: Vec::new(),
            last_poses: Vec::new(),
        }
    }

    /// Enumerates candidate arena-index pairs in stable order —
    /// `(candidates, sleeping)`. Skipped: pairs of two non-`Dynamic`
    /// bodies (two immovable objects have nothing to resolve), pairs
    /// of two frozen bodies (resting or `Static` with an untouched
    /// pose — reported as `sleeping` so the contact cache keeps them
    /// `Persisted` instead of emitting `Ended`), and pairs whose
    /// rotated-bounds AABBs do not overlap.
    pub(crate) fn pairs(&mut self, bodies: &[Option<Body<U>>]) -> (&[Pair], &[Pair])
    where
        U: Copy,
    {
        self.bounds.clear();
        self.bounds.extend(
            bodies
                .iter()
                .map(|slot| slot.as_ref().map(|body| body.collider.aabb(body.position, body.angle))),
        );
        self.candidates.clear();
        self.sleeping.clear();
        for (a_index, a) in self.bounds.iter().enumerate() {
            let (Some((a_min, a_max)), Some(a_body)) = (a, &bodies[a_index]) else {
                continue;
            };
            let a_dynamic = a_body.mobility.is_dynamic();
            let a_sleepable = sleepable(a_body, self.last_poses.get(a_index));
            for (b_index, b) in self.bounds.iter().enumerate().skip(a_index + 1) {
                let (Some((b_min, b_max)), Some(b_body)) = (b, &bodies[b_index]) else {
                    continue;
                };
                if !a_dynamic && !b_body.mobility.is_dynamic() {
                    continue;
                }
                if a_max.x < b_min.x || b_max.x < a_min.x || a_max.y < b_min.y || b_max.y < a_min.y {
                    continue;
                }
                // only *overlapping* frozen pairs are reported as
                // sleeping — the check must stay behind the AABB test,
                // else every frozen pair lands in the list (O(n²) for
                // a fully settled scene instead of ~contact count).
                if a_sleepable && sleepable(b_body, self.last_poses.get(b_index)) {
                    self.sleeping.push((ArenaIndex::new(a_index), ArenaIndex::new(b_index)));
                    continue;
                }
                self.candidates.push((ArenaIndex::new(a_index), ArenaIndex::new(b_index)));
            }
        }
        self.last_poses.clear();
        self.last_poses
            .extend(bodies.iter().map(|slot| slot.as_ref().map(|body| (body.position, body.angle))));
        (&self.candidates, &self.sleeping)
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
