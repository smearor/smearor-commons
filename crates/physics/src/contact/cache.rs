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

    /// Classifies this step's contacts and fills `events` (capacity
    /// reused across steps) with the full, pair-sorted event list:
    /// `Began` for new pairs, `Persisted` for kept ones (fresh
    /// manifold) and for `sleeping` pairs the broadphase skipped
    /// while frozen (last manifold carried over — identical poses
    /// would reproduce an identical manifold anyway), plus one
    /// `Ended` per known pair that neither hit nor slept. The cache
    /// keeps only the live set: a pair colliding again after `Ended`
    /// is a fresh `Began`.
    pub(crate) fn update(&mut self, fresh: &mut Vec<Contact<U>>, sleeping: &[(BodyId, BodyId)], events: &mut Vec<Contact<U>>)
    where
        U: Copy,
    {
        debug_assert!(fresh.iter().is_sorted_by_key(|contact| contact.pair), "fresh contacts arrive pair-sorted");
        debug_assert!(sleeping.is_sorted(), "sleeping pairs arrive pair-sorted");
        events.clear();
        // `Ended` candidates first — the check only needs the inputs:
        // `fresh` and `sleeping` are pair-sorted, so membership is a
        // binary search, no extra tree structure per step.
        let ended: Vec<(BodyId, BodyId)> = self
            .known
            .keys()
            .filter(|pair| fresh.binary_search_by(|contact| contact.pair.cmp(pair)).is_err() && sleeping.binary_search(pair).is_err())
            .copied()
            .collect();
        for contact in fresh.drain(..) {
            let kind = if self.known.contains_key(&contact.pair) {
                ContactKind::Persisted
            } else {
                ContactKind::Began
            };
            let contact = Contact { kind, ..contact };
            self.known.insert(contact.pair, contact.clone());
            events.push(contact);
        }
        for pair in sleeping {
            if let Some(last) = self.known.get(pair) {
                events.push(Contact {
                    pair: *pair,
                    kind: ContactKind::Persisted,
                    ..last.clone()
                });
            }
        }
        for pair in ended {
            if let Some(last) = self.known.remove(&pair) {
                events.push(Contact {
                    pair,
                    kind: ContactKind::Ended,
                    ..last
                });
            }
        }
        events.sort_by_key(|contact| contact.pair);
    }
}

impl<U> Default for ContactCache<U> {
    fn default() -> Self {
        Self::new()
    }
}
