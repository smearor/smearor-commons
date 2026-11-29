//! [`World`] — the unit-generic simulation arena and its `step`
//! pipeline.

use crate::ArenaIndex;
use crate::Body;
use crate::BodyId;
use crate::Contact;
use crate::ContactKind;
use crate::GenerationCounter;
use crate::Impulse;
use crate::KinematicState;
use crate::Mobility;
use crate::SolverConfig;
use crate::Speed;
use crate::solver;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Radians;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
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
    /// Body arena — `None` slots are tombstones left by
    /// [`World::remove`], keeping the `BodyId` iteration order stable.
    bodies: Vec<Option<Body<U>>>,
    /// Per-slot generations, distinguishing stale ids from reused
    /// slots.
    generations: Vec<GenerationCounter>,
    /// Free arena slots for [`World::insert`] reuse.
    free: Vec<ArenaIndex>,
    /// Contacts of the last [`World::step`].
    contacts: Vec<Contact<U>>,
    /// Bodies that settled during the last [`World::step`].
    rested: Vec<BodyId>,
    /// Solver tuning constants.
    config: SolverConfig,
}

impl<U> World<U> {
    /// An empty world tuned by `config` — [`SolverConfig::default`]
    /// via [`World::default`].
    pub fn new(config: SolverConfig) -> Self {
        Self {
            bodies: Vec::new(),
            generations: Vec::new(),
            free: Vec::new(),
            contacts: Vec::new(),
            rested: Vec::new(),
            config,
        }
    }

    /// Adds a body; the returned [`BodyId`] stays valid for the
    /// body's whole lifetime and orders iteration deterministically.
    /// Tombstoned slots are reused with a bumped generation, so stale
    /// ids keep failing lookups instead of aliasing.
    pub fn insert(&mut self, body: Body<U>) -> BodyId {
        if let Some(index) = self.free.pop() {
            self.bodies[index.as_usize()] = Some(body);
            BodyId::new(index, self.generations[index.as_usize()])
        } else {
            self.generations.push(GenerationCounter::ZERO);
            self.bodies.push(Some(body));
            BodyId::new(ArenaIndex::new(self.bodies.len() - 1), GenerationCounter::ZERO)
        }
    }

    /// Removes a body, tombstoning its slot — the `BodyId` order of
    /// the survivors does not move. (Once the contact cache lands in
    /// P3, live contacts of the removed body emit `Ended` here.)
    pub fn remove(&mut self, id: BodyId) -> Option<Body<U>> {
        if !self.valid(id) {
            return None;
        }
        let body = self.bodies[id.index().as_usize()].take();
        self.generations[id.index().as_usize()] = self.generations[id.index().as_usize()].next();
        self.free.push(id.index());
        body
    }

    /// The body behind `id` — `None` for stale or removed ids.
    pub fn body(&self, id: BodyId) -> Option<&Body<U>> {
        self.slot(id)?.as_ref()
    }

    /// Mutable access to the body behind `id` — `None` for stale or
    /// removed ids.
    pub fn body_mut(&mut self, id: BodyId) -> Option<&mut Body<U>> {
        if !self.valid(id) {
            return None;
        }
        self.bodies[id.index().as_usize()].as_mut()
    }

    /// All bodies in fixed `BodyId` order — the mapping/render
    /// iteration of the consumer.
    pub fn bodies(&self) -> impl Iterator<Item = (BodyId, &Body<U>)> {
        self.bodies
            .iter()
            .enumerate()
            .filter_map(move |(index, slot)| slot.as_ref().map(|body| (BodyId::new(ArenaIndex::new(index), self.generations[index]), body)))
    }

    /// One discrete time step — the consumer decides the tick and
    /// fixed-timestep policy (the `timing` feature glues
    /// `FixedTimestep` on in P3). Pipeline per step, in order:
    ///
    /// 1. `Kinematic` bodies integrate the velocity their driver set.
    /// 2. `Dynamic` bodies get damped (`1/(1+dt·d)`) and integrate.
    /// 3. Broadphase: naive O(n²) pair list, non-`Dynamic` pairs
    ///    skipped.
    /// 4. Narrowphase: circle×circle contacts at the current poses.
    /// 5. Sequential normal impulses, `config.iterations` times.
    /// 6. Baumgarte positional correction over the contacts.
    /// 7. Rest update — settle counters, `resting` freeze and the
    ///    `rested()` report of this step.
    pub fn step(&mut self, dt: Duration) {
        let dt = dt.as_secs_f64();
        self.contacts.clear();
        self.rested.clear();

        for body in self.bodies.iter_mut().flatten() {
            match body.mobility {
                Mobility::Kinematic => {
                    body.position += body.velocity * dt;
                    body.angle = RotationRad::new(body.angle.as_f64() + body.angular_velocity.as_f64() * dt);
                }
                Mobility::Dynamic { .. } if !body.resting => {
                    let decay = body.material.damping.decay_factor(dt);
                    body.velocity = body.velocity * decay;
                    body.angular_velocity = body.angular_velocity * decay;
                    body.position += body.velocity * dt;
                    body.angle = RotationRad::new(body.angle.as_f64() + body.angular_velocity.as_f64() * dt).normalized();
                }
                _ => {}
            }
        }

        let mut collisions = Vec::new();
        for (a, b) in solver::pairs(&self.bodies) {
            let (Some(a_body), Some(b_body)) = (self.bodies[a.as_usize()].as_ref(), self.bodies[b.as_usize()].as_ref()) else {
                continue;
            };
            if let Some(collision) = solver::collide(a, a_body, b, b_body) {
                self.contacts.push(Contact {
                    pair: (BodyId::new(a, self.generations[a.as_usize()]), BodyId::new(b, self.generations[b.as_usize()])),
                    kind: ContactKind::Began,
                    normal: collision.normal,
                    points: vec![collision.point],
                    depth: collision.depth,
                });
                collisions.push(collision);
            }
        }

        for _ in 0..self.config.iterations.as_u32() {
            solver::resolve_velocities(&mut self.bodies, &collisions, &self.config);
        }
        solver::correct_positions(&mut self.bodies, &collisions, &self.config);

        for (index, slot) in self.bodies.iter_mut().enumerate() {
            let Some(body) = slot else { continue };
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
                    self.rested.push(BodyId::new(ArenaIndex::new(index), self.generations[index]));
                }
            } else {
                body.rest_counter.reset();
            }
        }
    }

    /// Contacts of the last [`World::step`] — consumer events for
    /// sounds, bump animations and clamp policies. Every hit is
    /// reported as [`ContactKind::Began`] until the contact cache
    /// lands in P3.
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
        let inverse_mass = body.mobility.inverse_mass();
        if inverse_mass == 0.0 {
            return;
        }
        body.velocity += impulse * inverse_mass;
        let lever = point - body.position;
        body.angular_velocity = body.angular_velocity + Radians::new(body.mobility.inverse_inertia() * lever.cross::<f64>(&impulse));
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

    /// Whether `id` names a live slot at its generation.
    fn valid(&self, id: BodyId) -> bool {
        self.generations.get(id.index().as_usize()) == Some(&id.generation())
    }

    /// The arena slot behind `id` — `None` for stale or removed ids.
    fn slot(&self, id: BodyId) -> Option<&Option<Body<U>>> {
        self.valid(id).then(|| &self.bodies[id.index().as_usize()])
    }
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
    use crate::Damping;
    use crate::Friction;
    use crate::Mass;
    use crate::Material;
    use crate::MomentOfInertia;
    use crate::RestSteps;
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
}
