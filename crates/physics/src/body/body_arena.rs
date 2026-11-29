//! [`BodyArena`] — the generational slot storage of a `World`.

use crate::ArenaIndex;
use crate::Body;
use crate::BodyId;
use crate::GenerationCounter;
use serde::Deserialize;
use serde::Serialize;

/// The generational slot arena of a [`crate::World`] — bodies,
/// per-slot generations and the free list belong to one invariant:
/// [`BodyId`] = [`ArenaIndex`] + [`GenerationCounter`], `remove`
/// tombstones instead of reordering, and `insert` reuses freed slots
/// with a bumped generation so stale ids keep failing lookups.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub(crate) struct BodyArena<U = ()> {
    /// Body slots — `None` entries are tombstones left by
    /// [`BodyArena::remove`], keeping the `BodyId` iteration order
    /// stable.
    slots: Vec<Option<Body<U>>>,
    /// Per-slot generations, distinguishing stale ids from reused
    /// slots.
    generations: Vec<GenerationCounter>,
    /// Free slots for [`BodyArena::insert`] reuse.
    free: Vec<ArenaIndex>,
}

impl<U> BodyArena<U> {
    /// An empty arena.
    pub(crate) fn new() -> Self {
        Self {
            slots: Vec::new(),
            generations: Vec::new(),
            free: Vec::new(),
        }
    }

    /// Adds a body; the returned [`BodyId`] stays valid for the
    /// body's whole lifetime and orders iteration deterministically.
    pub(crate) fn insert(&mut self, body: Body<U>) -> BodyId {
        if let Some(index) = self.free.pop() {
            self.slots[index.as_usize()] = Some(body);
            self.id_at(index)
        } else {
            self.generations.push(GenerationCounter::ZERO);
            self.slots.push(Some(body));
            self.id_at(ArenaIndex::new(self.slots.len() - 1))
        }
    }

    /// Removes a body, tombstoning its slot — the `BodyId` order of
    /// the survivors does not move.
    pub(crate) fn remove(&mut self, id: BodyId) -> Option<Body<U>> {
        if !self.valid(id) {
            return None;
        }
        let body = self.slots[id.index().as_usize()].take();
        self.generations[id.index().as_usize()] = self.generations[id.index().as_usize()].next();
        self.free.push(id.index());
        body
    }

    /// The body behind `id` — `None` for stale or removed ids.
    pub(crate) fn get(&self, id: BodyId) -> Option<&Body<U>> {
        if !self.valid(id) {
            return None;
        }
        self.slots[id.index().as_usize()].as_ref()
    }

    /// Mutable access to the body behind `id` — `None` for stale or
    /// removed ids.
    pub(crate) fn get_mut(&mut self, id: BodyId) -> Option<&mut Body<U>> {
        if !self.valid(id) {
            return None;
        }
        self.slots[id.index().as_usize()].as_mut()
    }

    /// All live bodies in fixed `BodyId` order — the mapping/render
    /// iteration of the consumer.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (BodyId, &Body<U>)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(move |(index, slot)| slot.as_ref().map(|body| (self.id_at(ArenaIndex::new(index)), body)))
    }

    /// All live bodies mutably, in `BodyId` order — the integrate and
    /// rest passes of the solver.
    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = (BodyId, &mut Body<U>)> {
        let generations = &self.generations;
        self.slots
            .iter_mut()
            .enumerate()
            .filter_map(move |(index, slot)| slot.as_mut().map(|body| (BodyId::new(ArenaIndex::new(index), generations[index]), body)))
    }

    /// The raw slot slice — the broadphase pair enumeration.
    pub(crate) fn slots(&self) -> &[Option<Body<U>>] {
        &self.slots
    }

    /// The body at `index` — the narrowphase pair lookup.
    pub(crate) fn at(&self, index: ArenaIndex) -> Option<&Body<U>> {
        self.slots[index.as_usize()].as_ref()
    }

    /// The [`BodyId`] of the slot at `index` — minted for pair
    /// reporting; the caller only asks for live slots.
    pub(crate) fn id_at(&self, index: ArenaIndex) -> BodyId {
        BodyId::new(index, self.generations[index.as_usize()])
    }

    /// Two disjoint `&mut` handles into the arena — `Some` only when
    /// both slots are live; the `a < b` order holds by broadphase
    /// construction.
    pub(crate) fn two_mut(&mut self, a: ArenaIndex, b: ArenaIndex) -> Option<(&mut Body<U>, &mut Body<U>)> {
        debug_assert!(a < b);
        let (head, tail) = self.slots.split_at_mut(b.as_usize());
        match (head[a.as_usize()].as_mut(), tail[0].as_mut()) {
            (Some(a_body), Some(b_body)) => Some((a_body, b_body)),
            _ => None,
        }
    }

    /// Two disjoint `&mut` handles by [`BodyId`] — the joint solver's
    /// lookup: generation-checked (a tombstoned or reused slot fails
    /// instead of aliasing) and order-normalized, `None` when either id
    /// is stale or both name the same slot.
    pub(crate) fn two_mut_by_id(&mut self, a: BodyId, b: BodyId) -> Option<(&mut Body<U>, &mut Body<U>)> {
        if !self.valid(a) || !self.valid(b) || a.index() == b.index() {
            return None;
        }
        if a.index() < b.index() {
            self.two_mut(a.index(), b.index())
        } else {
            self.two_mut(b.index(), a.index()).map(|(b_body, a_body)| (a_body, b_body))
        }
    }

    /// Whether `id` names a live slot at its generation.
    fn valid(&self, id: BodyId) -> bool {
        self.generations.get(id.index().as_usize()) == Some(&id.generation())
    }
}
