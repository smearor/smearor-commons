//! [`ContactCache`] — the previous step's contact pairs, used to
//! classify each narrowphase hit and emit one `Ended` per lost pair.

use crate::BodyId;
use crate::Contact;
use crate::ContactKind;
use std::collections::BTreeMap;

/// The previous step's contact set keyed by the canonical
/// `(BodyId, BodyId)` pair.
///
/// `BTreeMap`, deliberately not `HashMap`: iteration must follow the
/// `BodyId` order — hash order would leak into [`World::contacts`]
/// and break replay determinism.
///
/// The cache is transient event state: a freshly loaded world reports
/// existing pairs as [`ContactKind::Began`] again.
///
/// [`World::contacts`]: crate::World::contacts
#[derive(Debug)]
pub(crate) struct ContactCache<U> {
    /// Last step's live pairs with their latest manifold — used to
    /// stamp `Ended` events with the separation pose.
    known: BTreeMap<(BodyId, BodyId), Contact<U>>,
}

impl<U> ContactCache<U> {
    /// An empty cache — every first contact is a `Began`.
    pub(crate) fn new() -> Self {
        Self { known: BTreeMap::new() }
    }

    /// Classifies this step's `fresh` contacts and returns the full
    /// event list, sorted by pair: `Began` for new pairs, `Persisted`
    /// for kept ones (fresh manifold), plus one `Ended` per cached
    /// pair that did not hit — carrying its last manifold so the
    /// consumer can draw the separation. The cache keeps only the
    /// live set: a pair colliding again after `Ended` is a fresh
    /// `Began`.
    pub(crate) fn update(&mut self, fresh: Vec<Contact<U>>) -> Vec<Contact<U>>
    where
        U: Copy,
    {
        let mut events = Vec::with_capacity(fresh.len() + self.known.len());
        let mut next = BTreeMap::new();
        for mut contact in fresh {
            contact.kind = if self.known.contains_key(&contact.pair) {
                ContactKind::Persisted
            } else {
                ContactKind::Began
            };
            next.insert(contact.pair, contact.clone());
            events.push(contact);
        }
        for (pair, last) in &self.known {
            if !next.contains_key(pair) {
                events.push(Contact {
                    pair: *pair,
                    kind: ContactKind::Ended,
                    ..last.clone()
                });
            }
        }
        self.known = next;
        events.sort_by_key(|contact| contact.pair);
        events
    }
}

impl<U> Default for ContactCache<U> {
    fn default() -> Self {
        Self::new()
    }
}
