//! [`JointArena`] — the generational slot storage of a `World`'s
//! joints.

use crate::ArenaIndex;
use crate::BodyId;
use crate::GenerationCounter;
use crate::Joint;
use crate::JointId;
use serde::Deserialize;
use serde::Serialize;

/// The generational slot arena of a [`crate::World`]'s joints —
/// mirrors [`crate::BodyArena`]: [`JointId`] = [`ArenaIndex`] +
/// [`GenerationCounter`], `remove` tombstones instead of reordering,
/// and `insert` reuses freed slots with a bumped generation so stale
/// ids keep failing lookups.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub(crate) struct JointArena<U = ()> {
    /// Joint slots — `None` entries are tombstones left by
    /// [`JointArena::remove`], keeping the `JointId` iteration order
    /// stable.
    slots: Vec<Option<Joint<U>>>,
    /// Per-slot generations, distinguishing stale ids from reused
    /// slots.
    generations: Vec<GenerationCounter>,
    /// Free slots for [`JointArena::insert`] reuse.
    free: Vec<ArenaIndex>,
}

impl<U> JointArena<U> {
    /// An empty arena.
    pub(crate) fn new() -> Self {
        Self {
            slots: Vec::new(),
            generations: Vec::new(),
            free: Vec::new(),
        }
    }

    /// Adds a joint; the returned [`JointId`] stays valid for the
    /// joint's whole lifetime and orders iteration deterministically.
    pub(crate) fn insert(&mut self, joint: Joint<U>) -> JointId {
        if let Some(index) = self.free.pop() {
            self.slots[index.as_usize()] = Some(joint);
            self.id_at(index)
        } else {
            self.generations.push(GenerationCounter::ZERO);
            self.slots.push(Some(joint));
            self.id_at(ArenaIndex::new(self.slots.len() - 1))
        }
    }

    /// Removes a joint, tombstoning its slot — the `JointId` order of
    /// the survivors does not move.
    pub(crate) fn remove(&mut self, id: JointId) -> Option<Joint<U>> {
        if !self.valid(id) {
            return None;
        }
        let joint = self.slots[id.index().as_usize()].take();
        self.generations[id.index().as_usize()] = self.generations[id.index().as_usize()].next();
        self.free.push(id.index());
        joint
    }

    /// Removes every joint touching `body` — the
    /// [`crate::World::remove`] cleanup: a joint never dangles on a
    /// tombstoned body slot.
    pub(crate) fn remove_touching(&mut self, body: BodyId) {
        let touching: Vec<JointId> = self
            .iter()
            .filter(|(_, joint)| joint.body_a == body || joint.body_b == body)
            .map(|(id, _)| id)
            .collect();
        for id in touching {
            self.remove(id);
        }
    }

    /// The joint behind `id` — `None` for stale or removed ids.
    pub(crate) fn get(&self, id: JointId) -> Option<&Joint<U>> {
        if !self.valid(id) {
            return None;
        }
        self.slots[id.index().as_usize()].as_ref()
    }

    /// All live joints in fixed `JointId` order — the solver's joint
    /// iteration and the consumer's mapping.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (JointId, &Joint<U>)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(move |(index, slot)| slot.as_ref().map(|joint| (self.id_at(ArenaIndex::new(index)), joint)))
    }

    /// All live joints mutably, in `JointId` order.
    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = (JointId, &mut Joint<U>)> {
        let generations = &self.generations;
        self.slots
            .iter_mut()
            .enumerate()
            .filter_map(move |(index, slot)| slot.as_mut().map(|joint| (JointId::new(ArenaIndex::new(index), generations[index]), joint)))
    }

    /// The [`JointId`] of the slot at `index`.
    fn id_at(&self, index: ArenaIndex) -> JointId {
        JointId::new(index, self.generations[index.as_usize()])
    }

    /// Whether `id` names a live slot at its generation.
    fn valid(&self, id: JointId) -> bool {
        self.generations.get(id.index().as_usize()) == Some(&id.generation())
    }
}

impl<U> Default for JointArena<U> {
    fn default() -> Self {
        Self::new()
    }
}
