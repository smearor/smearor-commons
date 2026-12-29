//! Impulse-based 2D rigid-body simulation for the Smearor ecosystem.
//!
//! [`World`] is a unit-generic (`Vec2<U>`) arena of [`Body`]
//! instances. [`Mobility`] distinguishes freely simulated `Dynamic`
//! bodies (finite [`Mass`] and [`MomentOfInertia`]) from
//! consumer-driven `Kinematic` ones — dragged cards, fingers on a
//! touch surface, pushed via [`World::set_kinematic_state`] — and
//! immovable `Static` walls. [`World::step`] integrates semi-implicit
//! Euler, resolves collisions with sequential impulses
//! ([`Material::combined_restitution`], Box2D-form [`Damping`]) and
//! applies Baumgarte positional correction; [`SolverConfig`] carries
//! the tuning constants.
//!
//! The simulation is *advisory*: the world proposes poses and reports
//! [`World::contacts`] and [`World::rested`] events, while the
//! consumer decides clamps, layout persistence and rendering.
//!
//! Pure `std` on top of `smearor-commons-geometry` — `serde` is
//! unconditional; `schemars`, `async-graphql` and `zbus` shape gates
//! plus the `smearor-commons-timing` `FixedTimestep` glue live behind
//! optional features. See `concepts/planned/PHYSICS.md` for the phase
//! plan this crate grows along.

#![allow(clippy::module_inception)]

mod body;
mod collider;
mod contact;
mod error;
mod joint;
mod solver;
mod types;
mod world;

pub use body::ArenaIndex;
pub use body::Body;
pub(crate) use body::BodyArena;
pub use body::BodyId;
pub use body::Curl;
pub use body::Damping;
pub use body::Friction;
pub use body::GenerationCounter;
pub use body::InverseInertia;
pub use body::InverseMass;
pub use body::KinematicState;
pub use body::Mass;
pub use body::Material;
pub use body::Mobility;
pub use body::MomentOfInertia;
pub use body::RestCounter;
pub use body::Speed;
pub use collider::Circle;
pub use collider::Collider;
pub use collider::Convex;
pub use collider::Obb;
pub use contact::Contact;
pub(crate) use contact::ContactCache;
pub use contact::ContactKind;
pub use contact::PenetrationDepth;
pub use error::PhysicsError;
pub use joint::Joint;
pub(crate) use joint::JointArena;
pub(crate) use joint::JointCapture;
pub use joint::JointId;
pub use joint::JointKind;
pub use joint::SpringConfig;
pub use joint::SpringDamping;
pub use joint::Stiffness;
pub use solver::BaumgarteFactor;
pub use solver::Iterations;
pub use solver::RestSteps;
pub use solver::Slop;
pub use solver::SolverConfig;
pub use types::AngularVelocity;
pub use types::Impulse;
pub use types::Velocity;
pub use world::World;
