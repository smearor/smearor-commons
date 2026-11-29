//! [`World`] — the unit-generic simulation arena and its `step`
//! pipeline.

use crate::ArenaIndex;
use crate::Body;
use crate::BodyArena;
use crate::BodyId;
use crate::Contact;
use crate::ContactCache;
use crate::ContactKind;
use crate::Impulse;
use crate::Joint;
use crate::JointArena;
use crate::JointCapture;
use crate::JointId;
use crate::JointKind;
use crate::KinematicState;
use crate::Material;
use crate::Mobility;
use crate::SolverConfig;
use crate::Speed;
use crate::solver;
use crate::solver::BroadPhase;
use crate::solver::Collision;
use crate::solver::JointConstraint;
use crate::solver::JointSeed;
use crate::solver::Solver;
use crate::solver::WarmSeed;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Radians;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
#[cfg(feature = "timing")]
use smearor_commons_timing::FixedTimestep;
use std::time::Duration;

/// The simulation world in unit `U` — typically `Pixels` for board
/// spaces, `Millimeters` for physical ones or `()` when the consumer
/// keeps its own scale.
///
/// The world *proposes* poses — the simulation is advisory: consumers
/// read [`World::bodies`], [`World::contacts`] and [`World::rested`]
/// and decide clamps, layout persistence and rendering themselves.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct World<U = ()> {
    /// The generational body arena — tombstoned slots keep the
    /// `BodyId` order stable across [`World::remove`].
    bodies: BodyArena<U>,
    /// The generational joint arena — serialized like `warm`: joints
    /// steer the following steps' dynamics, so the snapshot must
    /// carry them for a bit-identical replay.
    #[serde(default)]
    joints: JointArena<U>,
    /// Contacts of the last [`World::step`] — a transient step
    /// output, not snapshot state.
    #[serde(skip)]
    contacts: Vec<Contact<U>>,
    /// Bodies that settled during the last [`World::step`] —
    /// a transient step output.
    #[serde(skip)]
    rested: Vec<BodyId>,
    /// Solver tuning constants.
    config: SolverConfig,
    /// The contact-pair lifecycle tracker — transient event state,
    /// so a freshly loaded world reports existing pairs as `Began`.
    #[serde(skip)]
    cache: ContactCache<U>,
    /// The live pairs' accumulated normal impulses — next step's
    /// warm-start seeds, sorted by pair. Serialized solver state:
    /// warm impulses steer the following steps' dynamics, so the
    /// snapshot must carry them for a bit-identical replay.
    #[serde(default)]
    warm: Vec<WarmSeed>,
    /// Rebuild buffer for `warm` — merged fresh per step.
    #[serde(skip)]
    warm_next: Vec<WarmSeed>,
    /// Broadphase scratch buffers — kept allocated across steps.
    #[serde(skip)]
    broad: BroadPhase<U>,
    /// This step's narrowphase collisions — solver input, not output.
    #[serde(skip)]
    collisions: Vec<Collision<U>>,
    /// Fresh contacts before lifecycle classification — scratch.
    #[serde(skip)]
    fresh: Vec<Contact<U>>,
    /// World polygons memoized per body for the step — scratch.
    #[serde(skip)]
    polygons: Vec<Option<Polygon<U>>>,
    /// Frozen pairs the broadphase skipped — scratch.
    #[serde(skip)]
    sleeping: Vec<(BodyId, BodyId)>,
    /// Index-ordered body pairs blocked from the narrowphase by
    /// `collide_connected == false` joints — rebuilt per step, sorted
    /// for binary search.
    #[serde(skip)]
    joint_blocklist: Vec<(ArenaIndex, ArenaIndex)>,
    /// The live joints' accumulated row impulses — next step's
    /// warm-start seeds, sorted by `JointId`. Serialized solver state
    /// like `warm`: joint impulses steer the following steps'
    /// dynamics, so the snapshot must carry them for a bit-identical
    /// replay.
    #[serde(default)]
    joint_seed: Vec<JointSeed>,
    /// Rebuild buffer for `joint_seed` — merged fresh per step.
    #[serde(skip)]
    joint_seed_next: Vec<JointSeed>,
    /// This step's built joint constraints — solver input, not output.
    #[serde(skip)]
    joint_constraints: Vec<JointConstraint<U>>,
}

impl<U> World<U> {
    /// An empty world tuned by `config` — [`SolverConfig::default`]
    /// via [`World::default`].
    pub fn new(config: SolverConfig) -> Self {
        Self {
            bodies: BodyArena::new(),
            joints: JointArena::new(),
            contacts: Vec::new(),
            rested: Vec::new(),
            config,
            cache: ContactCache::new(),
            warm: Vec::new(),
            warm_next: Vec::new(),
            broad: BroadPhase::new(),
            collisions: Vec::new(),
            fresh: Vec::new(),
            polygons: Vec::new(),
            sleeping: Vec::new(),
            joint_blocklist: Vec::new(),
            joint_seed: Vec::new(),
            joint_seed_next: Vec::new(),
            joint_constraints: Vec::new(),
        }
    }

    /// Adds a body; the returned [`BodyId`] stays valid for the
    /// body's whole lifetime and orders iteration deterministically.
    /// Tombstoned slots are reused with a bumped generation, so stale
    /// ids keep failing lookups instead of aliasing.
    pub fn insert(&mut self, body: Body<U>) -> BodyId {
        self.bodies.insert(body)
    }

    /// Removes a body, tombstoning its slot — the `BodyId` order of
    /// the survivors does not move. Joints touching the body are
    /// removed with it (a joint never dangles on a tombstoned slot);
    /// live contacts emit one [`ContactKind::Ended`] at the next step.
    pub fn remove(&mut self, id: BodyId) -> Option<Body<U>> {
        let removed = self.bodies.remove(id);
        if removed.is_some() {
            self.joints.remove_touching(id);
        }
        removed
    }

    /// The body behind `id` — `None` for stale or removed ids.
    pub fn body(&self, id: BodyId) -> Option<&Body<U>> {
        self.bodies.get(id)
    }

    /// Mutable access to the body behind `id` — `None` for stale or
    /// removed ids.
    pub fn body_mut(&mut self, id: BodyId) -> Option<&mut Body<U>> {
        self.bodies.get_mut(id)
    }

    /// All bodies in fixed `BodyId` order — the mapping/render
    /// iteration of the consumer.
    pub fn bodies(&self) -> impl Iterator<Item = (BodyId, &Body<U>)> {
        self.bodies.iter()
    }

    /// Adds a joint; the returned [`JointId`] stays valid for the
    /// joint's whole lifetime and orders iteration deterministically.
    /// `Rigid`/`Slide` kinds capture their lock-target offsets from the
    /// current endpoint poses here — that is why insertion goes through
    /// `World`, not the arena.
    pub fn insert_joint(&mut self, mut joint: Joint<U>) -> JointId
    where
        U: Copy,
    {
        joint.captured = self.capture_joint(&joint);
        self.joints.insert(joint)
    }

    /// Removes a joint, tombstoning its slot — `None` for stale or
    /// unknown ids.
    pub fn remove_joint(&mut self, id: JointId) -> Option<Joint<U>> {
        self.joints.remove(id)
    }

    /// The joint behind `id` — `None` for stale or removed ids.
    pub fn joint(&self, id: JointId) -> Option<&Joint<U>> {
        self.joints.get(id)
    }

    /// All joints in fixed `JointId` order.
    pub fn joints(&self) -> impl Iterator<Item = (JointId, &Joint<U>)> {
        self.joints.iter()
    }

    /// All joints mutably, in `JointId` order — the consumer's retune
    /// and re-anchor iteration.
    pub fn joints_mut(&mut self) -> impl Iterator<Item = (JointId, &mut Joint<U>)> {
        self.joints.iter_mut()
    }

    /// The pose offsets a joint locks against, sampled from the
    /// current endpoint poses — [`JointCapture::ZERO`] when a kind
    /// captures nothing or an endpoint is stale.
    fn capture_joint(&self, joint: &Joint<U>) -> JointCapture<U>
    where
        U: Copy,
    {
        let captures_angle = matches!(joint.kind, JointKind::Rigid | JointKind::Hinge | JointKind::Slide { .. });
        let (Some(body_a), Some(body_b)) = (self.bodies.get(joint.body_a), self.bodies.get(joint.body_b)) else {
            return JointCapture::ZERO;
        };
        let angle = if captures_angle {
            RotationRad::new(body_b.angle.as_f64() - body_a.angle.as_f64())
        } else {
            RotationRad::ZERO
        };
        let offset = match &joint.kind {
            JointKind::Slide { axis } => {
                let world_a = body_a.position + joint.anchor_a.rotated(body_a.angle);
                let world_b = body_b.position + joint.anchor_b.rotated(body_b.angle);
                let normal = Vec2::new(axis.as_f64().cos(), axis.as_f64().sin()).rotated(body_a.angle).perpendicular();
                Distance::new((world_b - world_a).dot::<f64>(&normal))
            }
            _ => Distance::ZERO,
        };
        JointCapture { angle, offset }
    }

    /// One discrete time step — the consumer decides the tick and
    /// fixed-timestep policy (the `timing` feature glues
    /// `FixedTimestep` on in P3). Pipeline per step, in order:
    ///
    /// 1. `Kinematic` bodies integrate the velocity their driver set.
    /// 2. `Dynamic` bodies get damped (`1/(1+dt·d)`) and integrate.
    /// 3. Broadphase: naive O(n²) pair list, non-`Dynamic` pairs
    ///    skipped.
    /// 4. Narrowphase: circle×circle contacts at the current poses —
    ///    pairs blocked by `collide_connected == false` joints skipped.
    /// 5. Explicit spring-damper impulses of `Spring` joints.
    /// 6. Sequential normal impulses, `config.iterations` times.
    /// 7. Baumgarte positional correction over the contacts.
    /// 8. Rest update — settle counters, `resting` freeze and the
    ///    `rested()` report of this step.
    pub fn step(&mut self, dt: Duration)
    where
        U: Copy,
    {
        let dt_seconds = dt.as_secs_f64();
        self.contacts.clear();
        self.rested.clear();

        for (_, body) in self.bodies.iter_mut() {
            body.prev_position = body.position;
            body.prev_angle = body.angle;
            match body.mobility {
                Mobility::Kinematic => {
                    body.position += body.velocity * dt_seconds;
                    body.angle = RotationRad::new(body.angle.as_f64() + body.angular_velocity.as_f64() * dt_seconds);
                }
                Mobility::Dynamic { .. } if !body.resting => {
                    let decay = body.material.damping.decay_factor(dt_seconds);
                    body.velocity = body.velocity * decay;
                    body.angular_velocity = body.angular_velocity * decay;
                    body.position += body.velocity * dt_seconds;
                    body.angle = RotationRad::new(body.angle.as_f64() + body.angular_velocity.as_f64() * dt_seconds).normalized();
                }
                _ => {}
            }
        }

        // World polygons are memoized per body — a body in k
        // candidate pairs expands once, not k times.
        self.polygons.clear();
        self.polygons.extend(
            self.bodies
                .slots()
                .iter()
                .map(|slot| slot.as_ref().and_then(|body| body.collider.polygon(body.position, body.angle))),
        );

        self.collisions.clear();
        self.fresh.clear();
        self.sleeping.clear();
        // Pairs blocked by `collide_connected == false` joints — the
        // contact solver would fight the constraint every step. Sorted
        // index pairs, binary-searched per candidate.
        self.joint_blocklist.clear();
        for (_, joint) in self.joints.iter() {
            if joint.collide_connected {
                continue;
            }
            let (a, b) = (joint.body_a.index(), joint.body_b.index());
            if self.bodies.get(joint.body_a).is_none() || self.bodies.get(joint.body_b).is_none() || a == b {
                continue;
            }
            self.joint_blocklist.push(if a < b { (a, b) } else { (b, a) });
        }
        self.joint_blocklist.sort_unstable();
        let (candidates, sleeping) = self.broad.pairs(self.bodies.slots());
        for &(a, b) in candidates {
            if self.joint_blocklist.binary_search(&(a, b)).is_ok() {
                continue;
            }
            let (Some(a_body), Some(b_body)) = (self.bodies.at(a), self.bodies.at(b)) else {
                continue;
            };
            if let Some(collision) = solver::collide(a, a_body, self.polygons[a.as_usize()].as_ref(), b, b_body, self.polygons[b.as_usize()].as_ref()) {
                self.collisions.push(collision);
            }
        }
        for &(a, b) in sleeping {
            self.sleeping.push((self.bodies.id_at(a), self.bodies.id_at(b)));
        }

        // Warm start — re-apply last step's accumulated normal
        // impulses to persisting contact features before the first
        // velocity pass, so a settled contact starts converged
        // instead of re-solving from zero each step.
        for collision in &mut self.collisions {
            let pair = (self.bodies.id_at(collision.a), self.bodies.id_at(collision.b));
            for i in 0..collision.count {
                let j = warm_j(&self.warm, pair, collision.features[i]);
                if j == 0.0 {
                    continue;
                }
                let Some((body_a, body_b)) = self.bodies.two_mut(collision.a, collision.b) else {
                    continue;
                };
                // the pre-warm impact velocity sets this point's
                // target separating velocity — a settled contact
                // (vn ≈ 0) targets 0, a still-falling one its bounce
                let radius_a = collision.points[i] - body_a.position;
                let radius_b = collision.points[i] - body_b.position;
                let impact: f64 = -(body_b.velocity_at(radius_b) - body_a.velocity_at(radius_a)).dot::<f64>(&collision.normal);
                collision.target[i] = Material::combined_restitution(&body_a.material, &body_b.material).as_f64() * impact.max(0.0);
                let impulse = collision.normal * j;
                body_a.apply_impulse_at(-impulse, collision.points[i] - body_a.position);
                body_b.apply_impulse_at(impulse, collision.points[i] - body_b.position);
                body_a.settle_or_wake(self.config.rest_threshold, self.config.rest_angular_threshold);
                body_b.settle_or_wake(self.config.rest_threshold, self.config.rest_angular_threshold);
                collision.accumulated[i] = j;
            }
        }

        // Explicit spring impulses — the soft joint contribution goes
        // in after the warm start and before the iterations, so the
        // converged contact passes land on top.
        solver::apply_spring_impulses(&self.joints, &mut self.bodies, dt, &self.config);

        // Solved joints — rows built at the current poses, warm seeds
        // re-applied, skipped pairs resting satisfied.
        solver::build_constraints(&self.joints, &mut self.bodies, &self.joint_seed, &self.config, &mut self.joint_constraints);

        // Joint pass first, contact pass second — hard contacts get
        // the last word of each iteration; both run unconditionally so
        // a converged subset cannot early-out the other.
        for _ in 0..self.config.iterations.as_u32() {
            let applied = self.bodies.resolve_joint_velocities(&mut self.joint_constraints, &self.config)
                | self.bodies.resolve_velocities(&mut self.collisions, &self.config);
            if !applied {
                break;
            }
        }

        // The lifecycle merge runs after the velocity passes —
        // alongside it this step's accumulated impulses become the
        // next step's warm seeds: fresh pairs take the solver's
        // accumulators, sleeping pairs keep their stored seed,
        // ended pairs drop theirs.
        self.fresh.extend(self.collisions.iter().map(|collision| Contact {
            pair: (self.bodies.id_at(collision.a), self.bodies.id_at(collision.b)),
            kind: ContactKind::Began,
            normal: collision.normal,
            points: collision.points,
            count: collision.count,
            depth: collision.depth,
        }));
        // Linear merge: the fresh seeds (collisions arrive
        // pair-sorted) and the sleeping pairs' carried seeds are
        // both in pair order.
        self.warm_next.clear();
        let mut collision_index = 0;
        let mut sleeping_index = 0;
        let mut seed_index = 0;
        loop {
            let collision_pair = self
                .collisions
                .get(collision_index)
                .map(|collision| (self.bodies.id_at(collision.a), self.bodies.id_at(collision.b)));
            let sleeping_pair = self.sleeping.get(sleeping_index).copied();
            let carry = match (collision_pair, sleeping_pair) {
                (None, None) => break,
                (Some(collision_pair), Some(sleeping_pair)) => sleeping_pair < collision_pair,
                (None, Some(_)) => true,
                (Some(_), None) => false,
            };
            if carry {
                // a frozen pair — carry its stored seed over (the
                // sleeping walk is monotonic over the sorted store)
                let Some(pair) = sleeping_pair else {
                    break;
                };
                while self.warm.get(seed_index).is_some_and(|seed| seed.pair < pair) {
                    seed_index += 1;
                }
                if let Some(seed) = self.warm.get(seed_index).filter(|seed| seed.pair == pair) {
                    self.warm_next.push(seed.clone());
                }
                sleeping_index += 1;
                continue;
            }
            let Some(collision) = self.collisions.get(collision_index) else {
                break;
            };
            let pair = (self.bodies.id_at(collision.a), self.bodies.id_at(collision.b));
            self.warm_next.push(WarmSeed {
                pair,
                impulses: [
                    (collision.features[0], collision.accumulated[0]),
                    (collision.features[1], collision.accumulated[1]),
                ],
                count: collision.count,
            });
            collision_index += 1;
        }
        std::mem::swap(&mut self.warm, &mut self.warm_next);
        self.cache.update(&mut self.fresh, &self.sleeping, &mut self.contacts);

        // Joint seeds follow the same lifecycle: constraints built
        // this step (JointId order — the arena iterates it) take the
        // solver's accumulators, skipped joints keep their stored
        // seed, ended joints drop theirs.
        self.joint_seed_next.clear();
        let mut constraint_index = 0;
        for (joint_id, _) in self.joints.iter() {
            if let Some(constraint) = self.joint_constraints.get(constraint_index).filter(|constraint| constraint.joint == joint_id) {
                constraint_index += 1;
                self.joint_seed_next.push(JointSeed::from_rows(joint_id, &constraint.rows));
                continue;
            }
            if let Ok(slot) = self.joint_seed.binary_search_by_key(&joint_id, |seed| seed.joint) {
                self.joint_seed_next.push(self.joint_seed[slot].clone());
            }
        }
        std::mem::swap(&mut self.joint_seed, &mut self.joint_seed_next);

        self.bodies.correct_positions(&self.collisions, &self.config);
        self.bodies.correct_joint_positions(&self.joint_constraints, &self.config);

        for (id, body) in self.bodies.iter_mut() {
            if !body.mobility.is_dynamic() || body.resting {
                continue;
            }
            let settled = Speed::new(body.velocity.magnitude_f64()) < self.config.rest_threshold
                && body.angular_velocity.abs() < self.config.rest_angular_threshold.abs();
            if settled {
                body.rest_counter.increment();
                if body.rest_counter.reached(self.config.rest_steps) {
                    body.resting = true;
                    body.velocity = Vec2::new(0.0, 0.0);
                    body.angular_velocity = Radians::ZERO;
                    self.rested.push(id);
                }
            } else {
                body.rest_counter.reset();
            }
        }
    }

    /// Frame-time in → fixed sim steps via
    /// [`FixedTimestep`]: pushes `frame_dt` into the accumulator and
    /// runs every due tick through [`World::step`]. Returns the steps
    /// run; `timestep.alpha()` is the render-interpolation weight for
    /// `prev_position`/`prev_angle` → current pose. The
    /// `MAX_TICKS`-cap inherits `timing`'s spiral-of-death guard.
    #[cfg(feature = "timing")]
    pub fn step_with(&mut self, timestep: &mut FixedTimestep, frame_dt: Duration) -> u32
    where
        U: Copy,
    {
        let ticks = timestep.push(frame_dt);
        for _ in 0..ticks {
            self.step(timestep.tick());
        }
        ticks
    }

    /// Contacts of the last [`World::step`] — consumer events for
    /// sounds, bump animations and clamp policies. The contact cache
    /// stamps every hit as `Began`/`Persisted`/`Ended` — `Ended`
    /// events carry the last manifold so separations can be drawn.
    pub fn contacts(&self) -> impl Iterator<Item = &Contact<U>> {
        self.contacts.iter()
    }

    /// Bodies that flipped to `resting` in the last [`World::step`] —
    /// the layout-persistence signal of the consumer.
    pub fn rested(&self) -> impl Iterator<Item = BodyId> {
        self.rested.iter().copied()
    }

    /// Applies an impulse at `point` — a throw or shove. Linear and
    /// angular: `Δv = J·invM`, `Δω = invI·cross(point − center, J)`.
    /// Invalid or non-`Dynamic` ids are a silent no-op; a `resting`
    /// body wakes.
    pub fn apply_impulse(&mut self, id: BodyId, impulse: Impulse<U>, point: Vec2<U>) {
        let Some(body) = self.body_mut(id) else { return };
        if body.mobility.inverse_mass() == crate::InverseMass::ZERO {
            return;
        }
        let lever = point - body.position;
        body.apply_impulse_at(impulse, lever);
        body.resting = false;
        body.rest_counter.reset();
    }

    /// Drives a `Kinematic` body — pose plus linear and angular
    /// velocity from outside (a drag loop or a finger on the touch
    /// surface). Non-`Kinematic` ids are a silent no-op.
    pub fn set_kinematic_state(&mut self, id: BodyId, state: KinematicState<U>) {
        let Some(body) = self.body_mut(id) else { return };
        if !matches!(body.mobility, Mobility::Kinematic) {
            return;
        }
        body.position = state.position;
        body.angle = state.angle;
        body.velocity = state.velocity;
        body.angular_velocity = state.angular_velocity;
    }
}

/// The stored warm-start impulse for `feature` of `pair` — `0.0`
/// when the pair is unknown or the feature unmatched (a cold contact
/// starts at zero either way).
fn warm_j(warm: &[WarmSeed], pair: (BodyId, BodyId), feature: u32) -> f64 {
    let Ok(slot) = warm.binary_search_by_key(&pair, |seed| seed.pair) else {
        return 0.0;
    };
    warm[slot].impulses[..warm[slot].count]
        .iter()
        .find(|(stored, _)| *stored == feature)
        .map_or(0.0, |(_, j)| *j)
}

impl<U> Default for World<U> {
    fn default() -> Self {
        Self::new(SolverConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Circle;
    use crate::Collider;
    use crate::Convex;
    use crate::Damping;
    use crate::Friction;
    use crate::Mass;
    use crate::Material;
    use crate::MomentOfInertia;
    use crate::Obb;
    use crate::PhysicsError;
    use crate::RestSteps;
    use crate::SpringConfig;
    use crate::SpringDamping;
    use crate::Stiffness;
    use smearor_commons_geometry::Fraction;

    const STEP: Duration = Duration::from_millis(16);
    const EPSILON: f64 = 1e-9;

    fn config(rest_steps: u32) -> SolverConfig {
        SolverConfig {
            rest_steps: RestSteps::new(rest_steps),
            ..SolverConfig::default()
        }
    }

    fn material(restitution: f64) -> Material {
        Material::new(Fraction::new(restitution), Friction::ZERO, Damping::ZERO)
    }

    fn dynamic_circle(x: f64, radius: f64, restitution: f64) -> Body<()> {
        let mut body = Body::dynamic(Mass::new(1.0), MomentOfInertia::new(1.0), Collider::from(Circle::new(radius).unwrap()), material(restitution)).unwrap();
        body.position = Vec2::new(x, 0.0);
        body
    }

    #[test]
    fn circle_head_on() {
        let mut world = World::default();
        let a = world.insert(dynamic_circle(-5.0, 10.0, 1.0));
        let b = world.insert(dynamic_circle(5.0, 10.0, 1.0));
        world.body_mut(a).unwrap().velocity = Vec2::new(100.0, 0.0);
        world.body_mut(b).unwrap().velocity = Vec2::new(-100.0, 0.0);
        world.step(Duration::ZERO);
        assert!((world.body(a).unwrap().velocity.x + 100.0).abs() < EPSILON);
        assert!((world.body(b).unwrap().velocity.x - 100.0).abs() < EPSILON);

        let mut world = World::default();
        let a = world.insert(dynamic_circle(-5.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(5.0, 10.0, 0.0));
        world.body_mut(a).unwrap().velocity = Vec2::new(100.0, 0.0);
        world.body_mut(b).unwrap().velocity = Vec2::new(-100.0, 0.0);
        world.step(Duration::ZERO);
        assert!(world.body(a).unwrap().velocity.x.abs() < EPSILON);
        assert!(world.body(b).unwrap().velocity.x.abs() < EPSILON);
    }

    #[test]
    fn restitution_combines_max() {
        let mut world = World::default();
        let a = world.insert(dynamic_circle(-5.0, 10.0, 0.2));
        let b = world.insert(dynamic_circle(5.0, 10.0, 0.9));
        world.body_mut(a).unwrap().velocity = Vec2::new(100.0, 0.0);
        world.step(Duration::ZERO);
        // j = (1 + 0.9)·100·m/2 → vb = 95, va = 5
        assert!((world.body(a).unwrap().velocity.x - 5.0).abs() < EPSILON);
        assert!((world.body(b).unwrap().velocity.x - 95.0).abs() < EPSILON);
    }

    #[test]
    fn kinematic_pushes_dynamic() {
        let mut world = World::default();
        let finger = world.insert(Body::kinematic(Collider::from(Circle::new(10.0).unwrap()), material(0.0)));
        let card = world.insert(dynamic_circle(19.0, 10.0, 0.0));
        world.body_mut(finger).unwrap().velocity = Vec2::new(100.0, 0.0);
        world.step(STEP);
        // e = 0 → the card adopts the finger's velocity, the finger is unimpressed
        assert!((world.body(card).unwrap().velocity.x - 100.0).abs() < 1e-6);
        assert!((world.body(finger).unwrap().velocity.x - 100.0).abs() < EPSILON);
    }

    #[test]
    fn damping_decays() {
        let mut world = World::<()>::default();
        let body = world.insert(
            Body::dynamic(
                Mass::new(1.0),
                MomentOfInertia::new(1.0),
                Collider::from(Circle::new(10.0).unwrap()),
                Material::new(Fraction::ZERO, Friction::ZERO, Damping::new(0.5)),
            )
            .unwrap(),
        );
        world.body_mut(body).unwrap().velocity = Vec2::new(100.0, 0.0);
        for _ in 0..3 {
            world.step(Duration::from_secs(1));
        }
        let decay = 1.0_f64 / (1.0 + 0.5);
        let expected = 100.0 * decay.powi(3);
        assert!((world.body(body).unwrap().velocity.x - expected).abs() < EPSILON);
    }

    #[test]
    fn rest_events() {
        let mut world = World::new(config(3));
        let body = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        world.body_mut(body).unwrap().velocity = Vec2::new(1.0, 0.0);
        for _ in 0..2 {
            world.step(STEP);
            assert!(!world.body(body).unwrap().resting);
        }
        world.step(STEP);
        assert!(world.body(body).unwrap().resting);
        assert_eq!(world.body(body).unwrap().velocity, Vec2::new(0.0, 0.0));
        assert_eq!(world.body(body).unwrap().angular_velocity, Radians::ZERO);
        assert_eq!(world.rested().collect::<Vec<_>>(), vec![body]);
        world.step(STEP);
        assert_eq!(world.rested().count(), 0);

        // a light brush does not wake a settled body
        let brush = world.insert(Body::kinematic(Collider::from(Circle::new(10.0).unwrap()), material(0.0)));
        world.body_mut(brush).unwrap().position = Vec2::new(19.5, 0.0);
        world.body_mut(brush).unwrap().velocity = Vec2::new(1.0, 0.0);
        world.step(STEP);
        assert!(world.body(body).unwrap().resting);
        assert_eq!(world.body(body).unwrap().velocity, Vec2::new(0.0, 0.0));

        // apply_impulse wakes again
        world.apply_impulse(body, Vec2::new(50.0, 0.0), Vec2::new(0.0, 0.0));
        assert!(!world.body(body).unwrap().resting);
    }

    #[test]
    fn rest_requires_still_rotation() {
        let mut world = World::new(config(3));
        let body = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        world.body_mut(body).unwrap().angular_velocity = Radians::new(1.0);
        for _ in 0..6 {
            world.step(STEP);
        }
        assert!(!world.body(body).unwrap().resting);
    }

    #[test]
    fn deterministic_replay() {
        fn scenario() -> World<()> {
            let mut world = World::new(config(3));
            let a = world.insert(dynamic_circle(-5.0, 10.0, 0.5));
            let b = world.insert(dynamic_circle(5.0, 10.0, 0.3));
            world.body_mut(a).unwrap().velocity = Vec2::new(80.0, 10.0);
            world.body_mut(b).unwrap().velocity = Vec2::new(-60.0, -5.0);
            world
        }
        let mut first = scenario();
        let mut second = scenario();
        for _ in 0..10 {
            first.step(STEP);
            second.step(STEP);
        }
        for ((id_a, body_a), (id_b, body_b)) in first.bodies().zip(second.bodies()) {
            assert_eq!(id_a, id_b);
            assert_eq!(body_a.position, body_b.position);
            assert_eq!(body_a.velocity, body_b.velocity);
            assert_eq!(body_a.angle, body_b.angle);
        }
    }

    #[test]
    fn remove_keeps_order() {
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(50.0, 10.0, 0.0));
        let c = world.insert(dynamic_circle(100.0, 10.0, 0.0));
        world.remove(b);
        assert_eq!(world.bodies().map(|(id, _)| id).collect::<Vec<_>>(), vec![a, c]);
        assert!(world.body(b).is_none());
        // the tombstoned slot is reused with a bumped generation
        let d = world.insert(dynamic_circle(200.0, 10.0, 0.0));
        assert_eq!(d.index(), b.index());
        assert_ne!(d, b);
        assert!(world.body(b).is_none());
        assert_eq!(world.bodies().map(|(id, _)| id).collect::<Vec<_>>(), vec![a, d, c]);
    }

    #[test]
    fn set_kinematic_state_drives() {
        let mut world = World::default();
        let finger = world.insert(Body::kinematic(Collider::from(Circle::new(10.0).unwrap()), material(0.0)));
        world.set_kinematic_state(
            finger,
            KinematicState::new(Vec2::new(30.0, 40.0), RotationRad::new(0.5), Vec2::new(100.0, 0.0), Radians::new(0.25)),
        );
        let body = world.body(finger).unwrap();
        assert_eq!(body.position, Vec2::new(30.0, 40.0));
        assert_eq!(body.angle, RotationRad::new(0.5));
        assert_eq!(body.angular_velocity, Radians::new(0.25));

        // the driven body pushes a dynamic card without being moved itself
        world.set_kinematic_state(finger, KinematicState::new(Vec2::new(30.0, 0.0), RotationRad::ZERO, Vec2::new(100.0, 0.0), Radians::ZERO));
        let card = world.insert(dynamic_circle(49.0, 10.0, 0.0));
        world.step(STEP);
        assert!(world.body(card).unwrap().velocity.x > 0.0);
        assert!((world.body(finger).unwrap().velocity.x - 100.0).abs() < EPSILON);

        // non-kinematic ids are a silent no-op
        world.set_kinematic_state(card, KinematicState::new(Vec2::new(0.0, 0.0), RotationRad::ZERO, Vec2::new(0.0, 0.0), Radians::ZERO));
        assert_ne!(world.body(card).unwrap().position, Vec2::new(0.0, 0.0));
    }

    fn dynamic_obb(x: f64, half_extents: Vec2<()>, restitution: f64) -> Body<()> {
        let mut body = Body::dynamic(
            Mass::new(1.0),
            MomentOfInertia::new(1.0),
            Collider::from(Obb::new(half_extents).unwrap()),
            material(restitution),
        )
        .unwrap();
        body.position = Vec2::new(x, 0.0);
        body
    }

    fn hexagon(radius: f64) -> Vec<Vec2<()>> {
        (0..6)
            .map(|index| {
                let angle = std::f64::consts::FRAC_PI_3 * index as f64;
                Vec2::new(radius * angle.cos(), radius * angle.sin())
            })
            .collect()
    }

    #[test]
    fn obb_rotated_head_on() {
        let mut world = World::default();
        let rotated = world.insert(dynamic_obb(-8.0, Vec2::new(10.0, 10.0), 0.5));
        world.body_mut(rotated).unwrap().angle = RotationRad::new(std::f64::consts::FRAC_PI_4);
        world.body_mut(rotated).unwrap().velocity = Vec2::new(100.0, 0.0);
        let wall = world.insert(Body::static_body(Collider::from(Obb::new(Vec2::new(10.0, 10.0)).unwrap()), material(0.5)));
        world.body_mut(wall).unwrap().position = Vec2::new(10.0, 0.0);
        world.step(STEP);
        // the 45°-corner pokes into the wall face — the impulse
        // resolves the approach and the eccentric contact spins the box
        assert!(world.body(rotated).unwrap().velocity.x < 100.0);
        assert_ne!(world.body(rotated).unwrap().angular_velocity, Radians::ZERO);
    }

    #[test]
    fn hexagon_pair() {
        let mut world = World::default();
        let hex_a =
            world.insert(Body::dynamic(Mass::new(1.0), MomentOfInertia::new(1.0), Collider::from(Convex::new(hexagon(10.0)).unwrap()), material(0.0)).unwrap());
        let hex_b =
            world.insert(Body::dynamic(Mass::new(1.0), MomentOfInertia::new(1.0), Collider::from(Convex::new(hexagon(10.0)).unwrap()), material(0.0)).unwrap());
        // flat faces overlap: hex vertex-to-vertex distance is 2R, start at 1.7R
        world.body_mut(hex_b).unwrap().position = Vec2::new(17.0, 0.0);
        world.step(Duration::ZERO);
        assert!(world.contacts().next().is_some());
        let before = world.body(hex_b).unwrap().position.x - world.body(hex_a).unwrap().position.x;
        for _ in 0..10 {
            world.step(STEP);
        }
        // the solver pushes the overlapping pair apart
        assert!(world.body(hex_b).unwrap().position.x - world.body(hex_a).unwrap().position.x > before);
    }

    #[test]
    fn friction_caps_tangent() {
        for friction in [0.0, 1.0] {
            let mut world = World::<()>::default();
            let slider = world.insert(
                Body::dynamic(
                    Mass::new(1.0),
                    MomentOfInertia::new(1.0),
                    Collider::from(Circle::new(10.0).unwrap()),
                    Material::new(Fraction::ZERO, Friction::new(friction), Damping::ZERO),
                )
                .unwrap(),
            );
            world.body_mut(slider).unwrap().position = Vec2::new(0.0, 29.0);
            world.body_mut(slider).unwrap().velocity = Vec2::new(100.0, -10.0);
            world.insert(Body::static_body(
                Collider::from(Obb::new(Vec2::new(100.0, 20.0)).unwrap()),
                Material::new(Fraction::ZERO, Friction::new(1.0), Damping::ZERO),
            ));
            world.step(STEP);
            let tangential = world.body(slider).unwrap().velocity.x;
            if friction == 0.0 {
                // μ = 0 → no tangential braking at all
                assert!((tangential - 100.0).abs() < EPSILON);
            } else {
                // μ > 0 → the Coulomb impulse brakes the slide
                assert!(tangential < 100.0);
                assert!(tangential > 0.0);
            }
        }
    }

    #[test]
    fn circle_vs_obb() {
        let mut world = World::default();
        let puck = world.insert(dynamic_circle(-5.0, 10.0, 0.0));
        let card = world.insert(dynamic_obb(12.0, Vec2::new(10.0, 10.0), 0.0));
        world.body_mut(puck).unwrap().velocity = Vec2::new(100.0, 0.0);
        world.step(Duration::ZERO);
        // the mixed pair resolves like a head-on: the puck transfers
        // momentum into the card
        assert!(world.body(puck).unwrap().velocity.x < 100.0);
        assert!(world.body(card).unwrap().velocity.x > 0.0);
    }

    #[test]
    fn penetration_slop_pushes() {
        let mut world = World::default();
        let a = world.insert(dynamic_obb(0.0, Vec2::new(10.0, 10.0), 0.0));
        let b = world.insert(dynamic_obb(15.0, Vec2::new(10.0, 10.0), 0.0));
        for _ in 0..30 {
            world.step(STEP);
        }
        // the overlapped pair drifted apart past the slop band and
        // settled without jitter — no residual velocity
        assert!(world.body(b).unwrap().position.x - world.body(a).unwrap().position.x > 15.0);
        assert!(world.body(a).unwrap().velocity.magnitude_f64() < 1.0);
        assert!(world.body(b).unwrap().velocity.magnitude_f64() < 1.0);
    }

    #[test]
    fn convex_validation_rejects() {
        // fewer than 3 vertices
        assert_eq!(
            Convex::<()>::new(vec![Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0)]),
            Err(PhysicsError::DegenerateCollider {
                reason: "convex polygon needs at least 3 vertices"
            })
        );
        // a dart — the inner vertex makes it concave
        let dart = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(4.0, 0.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(4.0, 4.0),
            Vec2::new(0.0, 4.0),
        ];
        assert_eq!(Convex::<()>::new(dart), Err(PhysicsError::NonConvexCollider));
        // collinear vertices span no area
        let line = vec![Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(2.0, 0.0)];
        assert_eq!(
            Convex::<()>::new(line),
            Err(PhysicsError::DegenerateCollider {
                reason: "convex polygon vertices are collinear"
            })
        );
        // clockwise input is accepted and normalized to CCW
        let cw = vec![Vec2::new(0.0, 0.0), Vec2::new(0.0, 2.0), Vec2::new(2.0, 2.0), Vec2::new(2.0, 0.0)];
        assert!(Convex::<()>::new(cw).is_ok());
    }

    #[test]
    fn off_center_impulse_spins() {
        let mut world = World::default();
        let card = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let center = world.body(card).unwrap().position;
        let impulse = Vec2::new(0.0, 10.0);
        let point = center + Vec2::new(5.0, 0.0);
        world.apply_impulse(card, impulse, point);
        // Δω = invI·cross(r, J) = 1·(5·10 − 0·0) = 50
        assert!((world.body(card).unwrap().angular_velocity.as_f64() - 50.0).abs() < EPSILON);
        assert!((world.body(card).unwrap().velocity.y - 10.0).abs() < EPSILON);
    }

    #[test]
    fn deterministic_replay_rotated() {
        fn scenario() -> World<()> {
            let mut world = World::default();
            let rotated = world.insert(dynamic_obb(0.0, Vec2::new(10.0, 8.0), 0.4));
            world.body_mut(rotated).unwrap().angle = RotationRad::new(0.7);
            world.body_mut(rotated).unwrap().velocity = Vec2::new(60.0, 30.0);
            world.body_mut(rotated).unwrap().angular_velocity = Radians::new(0.5);
            let hex = world
                .insert(Body::dynamic(Mass::new(1.0), MomentOfInertia::new(1.0), Collider::from(Convex::new(hexagon(12.0)).unwrap()), material(0.3)).unwrap());
            world.body_mut(hex).unwrap().position = Vec2::new(15.0, 5.0);
            world.body_mut(hex).unwrap().velocity = Vec2::new(-40.0, -10.0);
            let puck = world.insert(dynamic_circle(30.0, 8.0, 0.2));
            world.body_mut(puck).unwrap().velocity = Vec2::new(-50.0, 20.0);
            world
        }
        let mut first = scenario();
        let mut second = scenario();
        for _ in 0..10 {
            first.step(STEP);
            second.step(STEP);
        }
        for ((id_a, body_a), (id_b, body_b)) in first.bodies().zip(second.bodies()) {
            assert_eq!(id_a, id_b);
            assert_eq!(body_a.position, body_b.position);
            assert_eq!(body_a.velocity, body_b.velocity);
            assert_eq!(body_a.angle, body_b.angle);
            assert_eq!(body_a.angular_velocity, body_b.angular_velocity);
        }
    }

    #[test]
    fn contact_lifecycle() {
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(15.0, 10.0, 0.0));
        world.step(STEP);
        assert_eq!(
            world.contacts().map(|contact| (contact.pair, contact.kind)).collect::<Vec<_>>(),
            vec![((a, b), ContactKind::Began)]
        );
        // still touching → the kept pair is a Persisted, not a new Began
        world.step(STEP);
        assert_eq!(
            world.contacts().map(|contact| (contact.pair, contact.kind)).collect::<Vec<_>>(),
            vec![((a, b), ContactKind::Persisted)]
        );
        // separated → exactly one Ended carrying the last manifold
        world.body_mut(b).unwrap().position = Vec2::new(100.0, 0.0);
        world.step(STEP);
        let ended = world.contacts().map(|contact| (contact.pair, contact.kind)).collect::<Vec<_>>();
        assert_eq!(ended, vec![((a, b), ContactKind::Ended)]);
        assert!(world.contacts().next().unwrap().count > 0);
        // and then silence — no repeated Ended
        world.step(STEP);
        assert!(world.contacts().next().is_none());
    }

    #[test]
    fn contact_cache_recollides() {
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(15.0, 10.0, 0.0));
        world.step(STEP);
        world.body_mut(b).unwrap().position = Vec2::new(100.0, 0.0);
        world.step(STEP);
        world.step(STEP);
        // recollision after the cached Ended is a fresh Began
        world.body_mut(b).unwrap().position = Vec2::new(15.0, 0.0);
        world.step(STEP);
        assert_eq!(
            world.contacts().map(|contact| (contact.pair, contact.kind)).collect::<Vec<_>>(),
            vec![((a, b), ContactKind::Began)]
        );
    }

    #[test]
    fn remove_emits_ended() {
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(15.0, 10.0, 0.0));
        world.step(STEP);
        world.remove(b);
        // the removed body's live contact emits exactly one Ended
        world.step(STEP);
        assert_eq!(
            world.contacts().map(|contact| (contact.pair, contact.kind)).collect::<Vec<_>>(),
            vec![((a, b), ContactKind::Ended)]
        );
        world.step(STEP);
        assert!(world.contacts().next().is_none());
    }

    #[test]
    fn contact_order_deterministic() {
        fn scenario() -> World<()> {
            let mut world = World::default();
            world.insert(dynamic_circle(0.0, 10.0, 0.0));
            world.insert(dynamic_circle(15.0, 10.0, 0.0));
            let c = world.insert(dynamic_circle(25.0, 10.0, 0.0));
            let d = world.insert(dynamic_circle(500.0, 10.0, 0.0));
            world.body_mut(d).unwrap().velocity = Vec2::new(-200.0, 0.0);
            world.step(STEP);
            world.remove(c);
            world.step(STEP);
            world
        }
        let first = scenario();
        let second = scenario();
        // contacts are sorted by the canonical pair — identical runs
        // produce identical event lists
        let kinds = |world: &World<()>| world.contacts().map(|contact| (contact.pair, contact.kind)).collect::<Vec<_>>();
        assert_eq!(kinds(&first), kinds(&second));
        let pairs = first.contacts().map(|contact| contact.pair).collect::<Vec<_>>();
        let mut sorted = pairs.clone();
        sorted.sort();
        assert_eq!(pairs, sorted);
    }

    #[test]
    fn rested_fires_once() {
        let mut world = World::new(config(2));
        let body = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        world.body_mut(body).unwrap().velocity = Vec2::new(1.0, 0.0);
        world.step(STEP);
        assert!(world.rested().next().is_none());
        // the flank fires exactly once when resting flips
        world.step(STEP);
        assert_eq!(world.rested().collect::<Vec<_>>(), vec![body]);
        // sustained rest reports nothing further
        world.step(STEP);
        assert!(world.rested().next().is_none());
        // wake → settle again → the flank fires again
        world.apply_impulse(body, Vec2::new(1.0, 0.0), world.body(body).unwrap().position);
        world.step(STEP);
        world.step(STEP);
        assert_eq!(world.rested().collect::<Vec<_>>(), vec![body]);
    }

    #[cfg(feature = "timing")]
    #[test]
    fn step_with_runs_fixed_ticks() {
        use smearor_commons_timing::FixedTimestep;
        let mut world = World::default();
        let body = world.insert(dynamic_circle(0.0, 1.0, 0.0));
        world.body_mut(body).unwrap().velocity = Vec2::new(100.0, 0.0);
        let mut timestep = FixedTimestep::new(STEP);
        // 40 ms at 16 ms ticks → two steps plus leftover
        assert_eq!(world.step_with(&mut timestep, Duration::from_millis(40)), 2);
        assert!((world.body(body).unwrap().position.x - 3.2).abs() < EPSILON);
        // a stalled frame caps at MAX_TICKS instead of spiraling
        assert_eq!(world.step_with(&mut timestep, Duration::from_secs(1)), FixedTimestep::MAX_TICKS);
    }

    #[cfg(feature = "timing")]
    #[test]
    fn frame_partition_invariant() {
        use smearor_commons_timing::FixedTimestep;
        fn run(frames: &[u64]) -> World<()> {
            let mut world = World::default();
            let body = world.insert(dynamic_circle(0.0, 1.0, 0.0));
            world.body_mut(body).unwrap().velocity = Vec2::new(100.0, 20.0);
            let mut timestep = FixedTimestep::new(STEP);
            for millis in frames {
                world.step_with(&mut timestep, Duration::from_millis(*millis));
            }
            world
        }
        // the same sim time in different frame splits runs the same
        // ticks → bit-identical poses
        let split = run(&[16, 16, 16]);
        let whole = run(&[48]);
        for ((_, body_a), (_, body_b)) in split.bodies().zip(whole.bodies()) {
            assert_eq!(body_a.position, body_b.position);
            assert_eq!(body_a.velocity, body_b.velocity);
        }
    }

    #[test]
    fn serde_world_roundtrip() {
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.5));
        let b = world.insert(dynamic_obb(15.0, Vec2::new(8.0, 6.0), 0.3));
        world.body_mut(a).unwrap().velocity = Vec2::new(50.0, 10.0);
        world.body_mut(a).unwrap().angular_velocity = Radians::new(0.5);
        world.body_mut(b).unwrap().angle = RotationRad::new(0.3);
        world.step(STEP);
        let json = serde_json::to_string(&world).unwrap();
        let mut restored: World<()> = serde_json::from_str(&json).unwrap();
        // ids, poses and velocities survive the roundtrip untouched
        for ((id_a, body_a), (id_b, body_b)) in world.bodies().zip(restored.bodies()) {
            assert_eq!(id_a, id_b);
            assert_eq!(body_a.position, body_b.position);
            assert_eq!(body_a.velocity, body_b.velocity);
            assert_eq!(body_a.angle, body_b.angle);
            assert_eq!(body_a.angular_velocity, body_b.angular_velocity);
        }
        assert!(restored.body(a).is_some());
        // and the simulation continues bit-identically
        world.step(STEP);
        restored.step(STEP);
        for ((_, body_a), (_, body_b)) in world.bodies().zip(restored.bodies()) {
            assert_eq!(body_a.position, body_b.position);
            assert_eq!(body_a.velocity, body_b.velocity);
        }
    }

    #[test]
    fn serde_restores_tombstones() {
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(50.0, 10.0, 0.0));
        let c = world.insert(dynamic_circle(100.0, 10.0, 0.0));
        world.remove(b);
        let json = serde_json::to_string(&world).unwrap();
        let mut restored: World<()> = serde_json::from_str(&json).unwrap();
        // the stale id stays dead and the tombstoned slot is reused
        // with the same bumped generation
        assert!(restored.body(b).is_none());
        assert_eq!(restored.bodies().map(|(id, _)| id).collect::<Vec<_>>(), vec![a, c]);
        let fresh = restored.insert(dynamic_circle(200.0, 10.0, 0.0));
        assert_eq!(fresh.index(), b.index());
        assert_ne!(fresh, b);
        let expected = world.insert(dynamic_circle(200.0, 10.0, 0.0));
        assert_eq!(fresh, expected);
    }

    #[test]
    fn resting_pair_stays_persisted() {
        // overlap 0.3 ≤ slop — no Baumgarte push, the pair freezes in
        // contact: the broadphase skips the sleeping pair and the
        // cache must keep it Persisted, not flap it to Ended
        let mut world = World::new(config(2));
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(19.7, 10.0, 0.0));
        for _ in 0..4 {
            world.step(STEP);
        }
        assert!(world.body(a).unwrap().resting && world.body(b).unwrap().resting);
        for _ in 0..4 {
            world.step(STEP);
            assert_eq!(
                world.contacts().map(|contact| (contact.pair, contact.kind)).collect::<Vec<_>>(),
                vec![((a, b), ContactKind::Persisted)]
            );
        }
    }

    #[test]
    fn woken_resting_pair_resolves() {
        // a waking body is not sleepable — the pair re-enters the
        // narrowphase and resolves like any live contact
        let mut world = World::new(config(2));
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(19.7, 10.0, 0.0));
        for _ in 0..4 {
            world.step(STEP);
        }
        world.apply_impulse(a, Vec2::new(5.0, 0.0), world.body(a).unwrap().position);
        world.step(STEP);
        // the impulse pushed a toward b — a live Persisted contact
        assert!(!world.body(a).unwrap().resting);
        assert_eq!(
            world.contacts().map(|contact| (contact.pair, contact.kind)).collect::<Vec<_>>(),
            vec![((a, b), ContactKind::Persisted)]
        );
        // and it decelerates against b, so the solver actually ran
        assert!(world.body(a).unwrap().velocity.x < 5.0);
    }

    #[test]
    fn warm_seed_tracks_persistent_pairs() {
        // an approaching pair collides → the accumulated impulse is
        // stored as the next step's warm seed; once the pair ends,
        // its seed drops
        let mut world = World::new(config(2));
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(19.0, 10.0, 0.0));
        world.body_mut(b).unwrap().velocity = Vec2::new(-20.0, 0.0);
        world.step(STEP);
        assert_eq!(world.warm.len(), 1);
        assert_eq!(world.warm[0].pair, (a, b));
        assert!(world.warm[0].impulses[..world.warm[0].count].iter().all(|(_, j)| *j >= 0.0));
        assert!(world.warm[0].impulses[..world.warm[0].count].iter().any(|(_, j)| *j > 0.0));
        world.body_mut(b).unwrap().position = Vec2::new(500.0, 0.0);
        world.step(STEP);
        assert!(world.warm.is_empty());
    }

    #[test]
    fn sleeping_pair_keeps_warm_seed() {
        // a frozen pair keeps its stored impulse — when it wakes, the
        // warm start resumes from where the contact settled
        let mut world = World::new(config(2));
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(19.7, 10.0, 0.0));
        world.body_mut(b).unwrap().velocity = Vec2::new(-20.0, 0.0);
        world.step(STEP);
        assert_eq!(world.warm.len(), 1);
        // freeze the pair in contact — the broadphase skips it next
        // step and the seed must carry over untouched
        world.body_mut(a).unwrap().resting = true;
        world.body_mut(b).unwrap().resting = true;
        world.step(STEP);
        assert_eq!(world.warm.len(), 1);
        assert_eq!(world.warm[0].pair, (a, b));
    }

    #[test]
    fn warm_seed_survives_serde() {
        // the warm store is solver state — a snapshot mid-contact
        // must carry it or the reloaded world replays differently
        let mut world = World::new(config(2));
        world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(19.0, 10.0, 0.0));
        world.body_mut(b).unwrap().velocity = Vec2::new(-20.0, 0.0);
        world.step(STEP);
        let json = serde_json::to_string(&world).unwrap();
        let mut restored: World<()> = serde_json::from_str(&json).unwrap();
        assert_eq!(world.warm, restored.warm);
        for _ in 0..10 {
            world.step(STEP);
            restored.step(STEP);
        }
        for ((id_a, body_a), (id_b, body_b)) in world.bodies().zip(restored.bodies()) {
            assert_eq!(id_a, id_b);
            assert_eq!(body_a, body_b);
        }
    }

    #[test]
    fn teleported_resting_body_ends_contact() {
        // an external pose change marks the sleeping pair dirty — the
        // pair re-enters the broadphase and the separation emits one
        // Ended instead of a stale Persisted
        let mut world = World::new(config(2));
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(19.7, 10.0, 0.0));
        for _ in 0..4 {
            world.step(STEP);
        }
        assert!(world.body(a).unwrap().resting && world.body(b).unwrap().resting);
        world.body_mut(b).unwrap().position = Vec2::new(500.0, 0.0);
        world.step(STEP);
        assert_eq!(
            world.contacts().map(|contact| (contact.pair, contact.kind)).collect::<Vec<_>>(),
            vec![((a, b), ContactKind::Ended)]
        );
        world.step(STEP);
        assert!(world.contacts().next().is_none());
    }

    #[test]
    fn spring_pulls_to_rest_length() {
        // critically damped, stable (k·dt/m_eff = 0.32 < 2) — the
        // pair settles at rest_length without oscillation
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(100.0, 10.0, 0.0));
        let joint = world.insert_joint(Joint::new(
            a,
            Vec2::new(0.0, 0.0),
            b,
            Vec2::new(0.0, 0.0),
            JointKind::Spring(SpringConfig::critically_damped(Stiffness::new(10.0), Mass::new(0.5), Distance::new(30.0))),
        ));
        for _ in 0..400 {
            world.step(STEP);
        }
        let distance = world.joint(joint).unwrap().world_distance(&world).unwrap().as_f64();
        assert!((distance - 30.0).abs() < 1.0, "distance {distance}");
        assert!(world.body(a).unwrap().velocity.magnitude_f64() < 1.0);
    }

    #[test]
    fn spring_leashes_dynamic_to_kinematic() {
        // a spring on a kinematic driver is a leash — the dynamic side
        // follows, the driver is unimpressed (InverseMass::ZERO)
        let mut world = World::default();
        let finger = world.insert(Body::kinematic(Collider::from(Circle::new(5.0).unwrap()), material(0.0)));
        let card = world.insert(dynamic_circle(50.0, 10.0, 0.0));
        world.body_mut(finger).unwrap().velocity = Vec2::new(100.0, 0.0);
        world.insert_joint(Joint::new(
            finger,
            Vec2::new(0.0, 0.0),
            card,
            Vec2::new(0.0, 0.0),
            JointKind::Spring(SpringConfig::critically_damped(Stiffness::new(20.0), Mass::new(0.5), Distance::new(10.0))),
        ));
        let joint = world.joints().map(|(id, _)| id).next().unwrap();
        for _ in 0..200 {
            world.step(STEP);
        }
        let finger_x = world.body(finger).unwrap().position.x;
        // the finger advanced unhindered, the card followed at
        // ~rest_length — ahead or behind, both are valid equilibria
        assert!(finger_x > 300.0, "finger_x {finger_x}");
        assert!(world.body(card).unwrap().position.x > 100.0, "card followed");
        let distance = world.joint(joint).unwrap().world_distance(&world).unwrap().as_f64();
        assert!((distance - 10.0).abs() < 2.0, "leash {distance}");
    }

    #[test]
    fn spring_wakes_resting_body() {
        // a displaced stiff spring lifts a resting body over the
        // threshold — settle_or_wake unfreezes it
        let mut world = World::default();
        let a = world.insert(Body::static_body(Collider::from(Circle::new(5.0).unwrap()), material(0.0)));
        let b = world.insert(dynamic_circle(10.0, 5.0, 0.0));
        world.body_mut(b).unwrap().resting = true;
        world.insert_joint(Joint::new(
            a,
            Vec2::new(0.0, 0.0),
            b,
            Vec2::new(0.0, 0.0),
            JointKind::Spring(SpringConfig::critically_damped(Stiffness::new(50.0), Mass::new(0.5), Distance::new(30.0))),
        ));
        world.step(STEP);
        assert!(!world.body(b).unwrap().resting);
    }

    #[test]
    fn remove_body_removes_touching_joints() {
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(50.0, 10.0, 0.0));
        let c = world.insert(dynamic_circle(100.0, 10.0, 0.0));
        let ab = world.insert_joint(Joint::new(
            a,
            Vec2::new(0.0, 0.0),
            b,
            Vec2::new(0.0, 0.0),
            JointKind::Spring(SpringConfig::new(Stiffness::new(1.0), SpringDamping::ZERO, Distance::ZERO)),
        ));
        let bc = world.insert_joint(Joint::new(
            b,
            Vec2::new(0.0, 0.0),
            c,
            Vec2::new(0.0, 0.0),
            JointKind::Spring(SpringConfig::new(Stiffness::new(1.0), SpringDamping::ZERO, Distance::ZERO)),
        ));
        world.remove(b);
        // only joints touching b are collected — and the ids are stale
        assert_eq!(world.joints().count(), 0);
        assert!(world.joint(ab).is_none() && world.joint(bc).is_none());
    }

    #[test]
    fn collide_connected_filters_the_narrowphase() {
        // default: an overlapping joined pair reports no contact —
        // otherwise the contact solver fights the constraint
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(15.0, 10.0, 0.0));
        world.insert_joint(Joint::new(
            a,
            Vec2::new(0.0, 0.0),
            b,
            Vec2::new(0.0, 0.0),
            JointKind::Spring(SpringConfig::new(Stiffness::new(1.0), SpringDamping::ZERO, Distance::new(5.0))),
        ));
        world.step(Duration::ZERO);
        assert!(world.contacts().next().is_none());

        // opted in: the same pair collides normally
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(15.0, 10.0, 0.0));
        let mut joint = Joint::new(
            a,
            Vec2::new(0.0, 0.0),
            b,
            Vec2::new(0.0, 0.0),
            JointKind::Spring(SpringConfig::new(Stiffness::new(1.0), SpringDamping::ZERO, Distance::new(5.0))),
        );
        joint.collide_connected = true;
        world.insert_joint(joint);
        world.step(Duration::ZERO);
        assert_eq!(world.contacts().count(), 1);
    }

    #[test]
    fn joint_slots_recycle_with_generation() {
        // tombstoned slots are reused with a bumped generation — a
        // stale JointId keeps failing instead of aliasing
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(50.0, 10.0, 0.0));
        let stale = world.insert_joint(Joint::new(a, Vec2::new(0.0, 0.0), b, Vec2::new(0.0, 0.0), JointKind::Rigid));
        world.remove_joint(stale);
        let fresh = world.insert_joint(Joint::new(a, Vec2::new(0.0, 0.0), b, Vec2::new(0.0, 0.0), JointKind::Hinge));
        assert_eq!(fresh.index(), stale.index());
        assert!(world.joint(stale).is_none());
        assert_eq!(world.joint(fresh).unwrap().kind, JointKind::Hinge);
        // joints iterate in JointId order, deterministically
        let ids: Vec<_> = world.joints().map(|(id, _)| id).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted);
    }

    #[test]
    fn insert_joint_captures_lock_targets() {
        // Rigid/Slide sample their lock offsets from the pose at
        // insert — serde-stable solver state before MS2 uses it
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        world.body_mut(b).unwrap().position = Vec2::new(10.0, 5.0);
        world.body_mut(b).unwrap().angle = RotationRad::new(0.25);
        let rigid = world.insert_joint(Joint::new(a, Vec2::new(0.0, 0.0), b, Vec2::new(0.0, 0.0), JointKind::Rigid));
        assert!((world.joint(rigid).unwrap().captured.angle.as_f64() - 0.25).abs() < EPSILON);
        let slide = world.insert_joint(Joint::new(a, Vec2::new(0.0, 0.0), b, Vec2::new(0.0, 0.0), JointKind::Slide { axis: RotationRad::ZERO }));
        // x-axis slide: the y-separation (5.0) is the rail offset
        assert!((world.joint(slide).unwrap().captured.offset.as_f64() - 5.0).abs() < 1e-6);
    }

    #[test]
    fn joints_survive_serde_roundtrip() {
        // the joint arena is snapshot state — a replayed world steps
        // bit-identically
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(100.0, 10.0, 0.0));
        world.insert_joint(Joint::new(
            a,
            Vec2::new(0.0, 0.0),
            b,
            Vec2::new(0.0, 0.0),
            JointKind::Spring(SpringConfig::critically_damped(Stiffness::new(10.0), Mass::new(0.5), Distance::new(30.0))),
        ));
        world.step(STEP);
        let json = serde_json::to_string(&world).unwrap();
        let mut restored: World<()> = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.joints().count(), 1);
        for _ in 0..10 {
            world.step(STEP);
            restored.step(STEP);
        }
        for ((id_a, body_a), (id_b, body_b)) in world.bodies().zip(restored.bodies()) {
            assert_eq!(id_a, id_b);
            assert_eq!(body_a, body_b);
        }
    }

    #[test]
    fn rigid_joint_moves_pair_as_one() {
        // the weld pulls the anchors coincident, holds the captured
        // angle and carries external impulses as one body
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(30.0, 10.0, 0.0));
        let joint = world.insert_joint(Joint::new(a, Vec2::new(0.0, 0.0), b, Vec2::new(0.0, 0.0), JointKind::Rigid));
        for _ in 0..60 {
            world.step(STEP);
        }
        let distance = world.joint(joint).unwrap().world_distance(&world).unwrap().as_f64();
        // converges to the slop boundary — correction stops under
        // `SolverConfig::slop` so the weld does not micro-jitter
        assert!(distance < 0.6, "anchor gap {distance}");
        let center_a = world.body(a).unwrap().position;
        world.apply_impulse(a, Impulse::new(50.0, 0.0), center_a);
        for _ in 0..60 {
            world.step(STEP);
        }
        let va = world.body(a).unwrap().velocity.x;
        let vb = world.body(b).unwrap().velocity.x;
        assert!((va - vb).abs() < 1.0, "va {va} vb {vb}");
        let distance = world.joint(joint).unwrap().world_distance(&world).unwrap().as_f64();
        assert!(distance < 0.6, "anchor gap after impulse {distance}");
    }

    #[test]
    fn hinge_locks_anchor_frees_rotation() {
        // off-center anchors coincident at insert — the dynamic side
        // swings around the hinge point, its angle free to grow
        let mut world = World::default();
        let pivot = world.insert(Body::static_body(Collider::from(Circle::new(5.0).unwrap()), material(0.0)));
        let arm = world.insert(dynamic_circle(20.0, 10.0, 0.0));
        let joint = world.insert_joint(Joint::new(pivot, Vec2::new(10.0, 0.0), arm, Vec2::new(-10.0, 0.0), JointKind::Hinge));
        world.body_mut(arm).unwrap().velocity = Vec2::new(0.0, 60.0);
        for _ in 0..40 {
            world.step(STEP);
        }
        let distance = world.joint(joint).unwrap().world_distance(&world).unwrap().as_f64();
        assert!(distance < 1.0, "hinge anchor gap {distance}");
        assert!(world.body(arm).unwrap().angle.as_f64().abs() > 0.3, "rotation stays free");
    }

    #[test]
    fn slide_rail_locks_normal_and_rotation() {
        // a rail along world-x: along-axis motion is free, the
        // perpendicular separation holds the captured offset and the
        // relative angle stays locked
        let mut world = World::default();
        let rail = world.insert(Body::static_body(Collider::from(Circle::new(5.0).unwrap()), material(0.0)));
        let rider = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        world.body_mut(rider).unwrap().position = Vec2::new(0.0, 15.0);
        world.insert_joint(Joint::new(
            rail,
            Vec2::new(0.0, 0.0),
            rider,
            Vec2::new(0.0, 0.0),
            JointKind::Slide { axis: RotationRad::ZERO },
        ));
        let rider_body = world.body_mut(rider).unwrap();
        rider_body.velocity = Vec2::new(50.0, -30.0);
        rider_body.angular_velocity = Radians::new(1.0);
        for _ in 0..80 {
            world.step(STEP);
        }
        let body = world.body(rider).unwrap();
        assert!(body.position.x > 40.0, "along-axis is free, x {}", body.position.x);
        assert!((body.position.y - 15.0).abs() < 1.5, "rail offset holds, y {}", body.position.y);
        assert!(body.angular_velocity.as_f64().abs() < 0.1, "rotation locked, ω {}", body.angular_velocity.as_f64());
        assert!(body.angle.as_f64().abs() < 0.2, "angle returns to captured, {}", body.angle.as_f64());
    }

    #[test]
    fn distance_joint_only_bites_outside_band() {
        // slack inside the band — no force, bodies stay put
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 5.0, 0.0));
        let b = world.insert(dynamic_circle(10.0, 5.0, 0.0));
        world.insert_joint(Joint::new(
            a,
            Vec2::new(0.0, 0.0),
            b,
            Vec2::new(0.0, 0.0),
            JointKind::Distance {
                min: Distance::new(5.0),
                max: Distance::new(15.0),
            },
        ));
        for _ in 0..30 {
            world.step(STEP);
        }
        assert_eq!(world.body(a).unwrap().position.x, 0.0);
        assert_eq!(world.body(b).unwrap().position.x, 10.0);

        // beyond max — pulled back toward the band edge
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 5.0, 0.0));
        let b = world.insert(dynamic_circle(25.0, 5.0, 0.0));
        let joint = world.insert_joint(Joint::new(
            a,
            Vec2::new(0.0, 0.0),
            b,
            Vec2::new(0.0, 0.0),
            JointKind::Distance {
                min: Distance::new(5.0),
                max: Distance::new(15.0),
            },
        ));
        for _ in 0..120 {
            world.step(STEP);
        }
        let distance = world.joint(joint).unwrap().world_distance(&world).unwrap().as_f64();
        assert!((distance - 15.0).abs() < 1.5, "leash dist {distance}");

        // below min — pushed apart to the band edge
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 5.0, 0.0));
        let b = world.insert(dynamic_circle(2.0, 5.0, 0.0));
        let joint = world.insert_joint(Joint::new(
            a,
            Vec2::new(0.0, 0.0),
            b,
            Vec2::new(0.0, 0.0),
            JointKind::Distance {
                min: Distance::new(5.0),
                max: Distance::new(15.0),
            },
        ));
        for _ in 0..120 {
            world.step(STEP);
        }
        let distance = world.joint(joint).unwrap().world_distance(&world).unwrap().as_f64();
        assert!((distance - 5.0).abs() < 1.5, "push dist {distance}");
    }

    #[test]
    fn satisfied_rigid_pair_sleeps() {
        // error ≈ 0 and both resting — the joint skips building and
        // the pair keeps sleeping (the rest rule)
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        world.body_mut(a).unwrap().resting = true;
        world.body_mut(b).unwrap().resting = true;
        world.insert_joint(Joint::new(a, Vec2::new(0.0, 0.0), b, Vec2::new(0.0, 0.0), JointKind::Rigid));
        world.step(STEP);
        assert!(world.body(a).unwrap().resting);
        assert!(world.body(b).unwrap().resting);
    }

    #[test]
    fn kinematic_driver_wakes_joint_partner() {
        // a moving kinematic endpoint always rebuilds the constraint —
        // the dynamic side wakes and follows
        let mut world = World::default();
        let driver = world.insert(Body::kinematic(Collider::from(Circle::new(5.0).unwrap()), material(0.0)));
        let follower = world.insert(dynamic_circle(20.0, 10.0, 0.0));
        world.body_mut(driver).unwrap().velocity = Vec2::new(100.0, 0.0);
        world.body_mut(follower).unwrap().resting = true;
        world.insert_joint(Joint::new(
            driver,
            Vec2::new(0.0, 0.0),
            follower,
            Vec2::new(0.0, 0.0),
            JointKind::Distance {
                min: Distance::ZERO,
                max: Distance::new(10.0),
            },
        ));
        for _ in 0..30 {
            world.step(STEP);
        }
        assert!(!world.body(follower).unwrap().resting);
        assert!(world.body(follower).unwrap().position.x > 20.0);
    }

    #[test]
    fn joint_seeds_survive_serde() {
        // tensioned joint → serialize → the accumulated row impulses
        // ride along — the replayed world steps bit-identically
        let mut world = World::default();
        let a = world.insert(dynamic_circle(0.0, 10.0, 0.0));
        let b = world.insert(dynamic_circle(30.0, 10.0, 0.0));
        world.insert_joint(Joint::new(a, Vec2::new(0.0, 0.0), b, Vec2::new(0.0, 0.0), JointKind::Rigid));
        for _ in 0..5 {
            world.step(STEP);
        }
        let json = serde_json::to_string(&world).unwrap();
        let mut restored: World<()> = serde_json::from_str(&json).unwrap();
        for _ in 0..10 {
            world.step(STEP);
            restored.step(STEP);
        }
        for ((id_a, body_a), (id_b, body_b)) in world.bodies().zip(restored.bodies()) {
            assert_eq!(id_a, id_b);
            assert_eq!(body_a, body_b);
        }
    }
}
