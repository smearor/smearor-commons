//! Headless performance scenarios for `World::step` — the Perf-0
//! measurement baseline of `concepts/planned/PHYSICS_PERFORMANCE_OPTIMIZATIONS.md`.
//!
//! Run: `cargo run --release -p smearor-commons-physics --example bench_world`
//!
//! Every scenario is deterministic (fixed seeds, fixed velocities)
//! so runs compare across changes. Numbers: `Duration/step` over the
//! best of `RUNS` timed runs after `WARMUP` steps.

use smearor_commons_geometry::Radians;
use smearor_commons_geometry::Vec2;
use smearor_commons_physics::*;
use std::hint::black_box;
use std::time::Duration;
use std::time::Instant;

/// Fixed simulation tick — the consumer cadence.
const STEP: Duration = Duration::from_millis(16);
/// Steps discarded before timing.
const WARMUP: usize = 20;
/// Timed repetitions; the minimum is reported (noise floor).
const RUNS: usize = 3;

/// Deterministic PRNG for scenario layouts — xorshift32, no `rand` dep.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// Uniform value in `[-range, range)`.
    fn spread(&mut self, range: f64) -> f64 {
        (self.next() as f64 / u32::MAX as f64) * 2.0 * range - range
    }
}

/// `n` circles spread far apart — no AABB overlaps; measures the
/// broadphase sweep, integrate and damping costs.
fn scattered(n: usize) -> World<()> {
    let mut world = World::default();
    let cols = (n as f64).sqrt().ceil() as usize;
    for i in 0..n {
        let x = (i % cols) as f64 * 50.0;
        let y = (i / cols) as f64 * 50.0;
        let mut body = dynamic_circle(x, y, 8.0, 1.0);
        body.velocity = Vec2::new(5.0, 3.0);
        world.insert(body);
    }
    world
}

/// `n` circles packed in a touching grid — ~4n overlapping AABBs and
/// contact pairs; narrowphase and the solver iterations dominate.
fn cluster(n: usize) -> World<()> {
    let mut world = World::default();
    let cols = (n as f64).sqrt().ceil() as usize;
    for i in 0..n {
        let x = (i % cols) as f64 * 17.5;
        let y = (i / cols) as f64 * 17.5;
        world.insert(dynamic_circle(x, y, 9.0, 1.0));
    }
    world
}

/// `n` resting circles — everything sleeps after a few steps;
/// measures the steady-state cost of a settled scene.
fn resting(n: usize) -> World<()> {
    let mut world = World::new(SolverConfig {
        rest_steps: RestSteps::new(2),
        rest_threshold: Speed::new(10.0),
        rest_angular_threshold: AngularVelocity::new(1.0),
        ..Default::default()
    });
    let cols = (n as f64).sqrt().ceil() as usize;
    for i in 0..n {
        let x = (i % cols) as f64 * 17.5;
        let y = (i / cols) as f64 * 17.5;
        world.insert(dynamic_circle(x, y, 9.0, 1.0));
    }
    world
}

/// The realistic table workload: 4 static walls, 30 card-sized OBBs
/// with seeded velocities, 2 kinematic "fingers" circling through.
fn mixed_table() -> (World<()>, [BodyId; 2]) {
    let mut rng = Rng(0x9e3779b9);
    let mut world = World::default();
    // table bounds 1600 x 1000 — static wall OBBs
    for (x, y, w, h) in [
        (800.0, -10.0, 800.0, 10.0),
        (800.0, 1010.0, 800.0, 10.0),
        (-10.0, 500.0, 10.0, 500.0),
        (1610.0, 500.0, 10.0, 500.0),
    ] {
        let mut wall = Body::static_body(Collider::Obb(Obb::new(Vec2::new(w, h)).unwrap()), Material::default());
        wall.position = Vec2::new(x, y);
        world.insert(wall);
    }
    // 30 cards
    for i in 0..30 {
        let x = 100.0 + (i % 6) as f64 * 250.0 + rng.spread(20.0);
        let y = 100.0 + (i / 6) as f64 * 170.0 + rng.spread(20.0);
        let mut card = dynamic_obb(x, y, Vec2::new(50.0, 70.0), 1.0);
        card.velocity = Vec2::new(rng.spread(60.0), rng.spread(60.0));
        card.angular_velocity = AngularVelocity::new(rng.spread(1.0));
        world.insert(card);
    }
    // 2 kinematic fingers
    let fingers = [0, 1].map(|i| {
        let mut finger = Body::kinematic(Collider::Circle(Circle::new(20.0).unwrap()), Material::default());
        finger.position = Vec2::new(400.0 + i as f64 * 800.0, 500.0);
        world.insert(finger)
    });
    (world, fingers)
}

fn dynamic_circle(x: f64, y: f64, radius: f64, mass: f64) -> Body<()> {
    let mut body = Body::dynamic(
        Mass::new(mass),
        MomentOfInertia::new(mass * radius * radius / 2.0),
        Collider::Circle(Circle::new(radius).unwrap()),
        Material::default(),
    )
    .unwrap();
    body.position = Vec2::new(x, y);
    body
}

fn dynamic_obb(x: f64, y: f64, half_extents: Vec2<()>, mass: f64) -> Body<()> {
    let mut body = Body::dynamic(
        Mass::new(mass),
        MomentOfInertia::new(mass * (half_extents.x * half_extents.x + half_extents.y * half_extents.y) / 3.0),
        Collider::Obb(Obb::new(half_extents).unwrap()),
        Material::default(),
    )
    .unwrap();
    body.position = Vec2::new(x, y);
    body
}

/// Times `steps` of `world.step(STEP)` — plus the finger drive for
/// `mixed_table`. Returns the best single run in ns/step.
fn bench<F: FnMut(&mut World<()>, usize)>(mut world: World<()>, steps: usize, mut drive: F) -> f64 {
    for i in 0..WARMUP {
        drive(&mut world, i);
        world.step(STEP);
    }
    let mut best = Duration::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for i in 0..steps {
            drive(&mut world, i);
            world.step(STEP);
        }
        black_box(&world);
        best = best.min(start.elapsed());
    }
    best.as_nanos() as f64 / steps as f64
}

fn main() {
    println!("smearor-commons-physics — step cost per scenario (release build)");
    println!("{:<12} {:>6} {:>12} {:>14}", "scenario", "n", "ns/step", "µs/step");
    println!("{}", "-".repeat(46));

    for n in [10, 50, 100, 250, 500] {
        let ns = bench(scattered(n), 1000, |_, _| {});
        println!("{:<12} {:>6} {:>12.0} {:>14.2}", "scattered", n, ns, ns / 1000.0);
    }
    for n in [10, 50, 100, 250] {
        let ns = bench(cluster(n), 200, |_, _| {});
        println!("{:<12} {:>6} {:>12.0} {:>14.2}", "cluster", n, ns, ns / 1000.0);
    }
    for n in [50, 250, 500] {
        let ns = bench(resting(n), 200, |_, _| {});
        println!("{:<12} {:>6} {:>12.0} {:>14.2}", "resting", n, ns, ns / 1000.0);
    }

    let (world, fingers) = mixed_table();
    let ns = bench(world, 1000, |world, i| {
        let t = i as f64 * 0.05;
        for (k, finger) in fingers.iter().enumerate() {
            let center = Vec2::new(400.0 + k as f64 * 800.0, 500.0);
            let position = center + Vec2::new(t.cos(), t.sin()) * 150.0;
            world.set_kinematic_state(
                *finger,
                KinematicState {
                    position,
                    angle: smearor_commons_geometry::RotationRad::ZERO,
                    velocity: Vec2::new(-t.sin(), t.cos()) * (150.0 * 0.05 / STEP.as_secs_f64()),
                    angular_velocity: Radians::ZERO,
                },
            );
        }
    });
    println!("{:<12} {:>6} {:>12.0} {:>14.2}", "mixed_table", 34, ns, ns / 1000.0);
}
