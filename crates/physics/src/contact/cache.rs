//! [`ContactCache`] — the previous step's contact pairs, used to
//! classify each narrowphase hit, carry `Persisted` manifolds for
//! sleeping pairs, and emit one `Ended` per lost pair.

use crate::BodyId;
use crate::Contact;
use crate::ContactKind;

/// A canonical body pair.
type Pair = (BodyId, BodyId);

/// The previous step's contact set as a **pair-sorted vec** — fresh
/// pairs, sleeping pairs and the cache all arrive in `BodyId` order,
/// so `update` is a linear merge: no per-pair hashing, no tree nodes,
/// and iteration order can never leak nondeterminism.
///
/// The cache is transient event state: a freshly loaded world reports
/// existing pairs as [`ContactKind::Began`] again.
#[derive(Debug)]
pub(crate) struct ContactCache<U> {
    /// Last step's live pairs with their latest manifold, sorted —
    /// used to stamp `Persisted` carry-overs and `Ended` events.
    known: Vec<(Pair, Contact<U>)>,
    /// Merge output buffer — swapped with `known` per step so the
    /// capacity is reused instead of reallocated.
    next: Vec<(Pair, Contact<U>)>,
}

impl<U> ContactCache<U> {
    /// An empty cache — every first contact is a `Began`.
    pub(crate) fn new() -> Self {
        Self {
            known: Vec::new(),
            next: Vec::new(),
        }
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
    ///
    /// `known`, `fresh` and `sleeping` are all pair-sorted, so the
    /// update is a linear merge and `events` comes out sorted without
    /// a sort pass.
    pub(crate) fn update(&mut self, fresh: &mut [Contact<U>], sleeping: &[Pair], events: &mut Vec<Contact<U>>)
    where
        U: Copy,
    {
        debug_assert!(fresh.iter().is_sorted_by_key(|contact| contact.pair), "fresh contacts arrive pair-sorted");
        debug_assert!(sleeping.is_sorted(), "sleeping pairs arrive pair-sorted");
        events.clear();
        self.next.clear();
        let known = std::mem::take(&mut self.known);
        let mut known_index = 0;
        let mut fresh_index = 0;
        let mut sleeping_index = 0;
        loop {
            let known_pair = known.get(known_index).map(|(pair, _)| *pair);
            let fresh_pair = fresh.get(fresh_index).map(|contact| contact.pair);
            // a known pair before the next fresh pair (or past the
            // fresh tail) did not hit the narrowphase this step —
            // a frozen carry-over or a lost contact
            let lost = match (known_pair, fresh_pair) {
                (None, None) => break,
                (Some(known_pair), Some(fresh_pair)) => known_pair < fresh_pair,
                (Some(_), None) => true,
                (None, Some(_)) => false,
            };
            if lost {
                let Some((pair, last)) = known.get(known_index) else {
                    break;
                };
                // lost pairs are processed in pair order — sleeping
                // membership is a monotonic walk, not a search
                while sleeping_index < sleeping.len() && sleeping[sleeping_index] < *pair {
                    sleeping_index += 1;
                }
                let (kind, keep) = if sleeping.get(sleeping_index) == Some(pair) {
                    (ContactKind::Persisted, true)
                } else {
                    (ContactKind::Ended, false)
                };
                events.push(Contact {
                    pair: *pair,
                    kind,
                    ..last.clone()
                });
                if keep {
                    self.next.push((*pair, last.clone()));
                }
                known_index += 1;
                continue;
            }
            let Some(fresh) = fresh.get(fresh_index) else {
                break;
            };
            let kind = if fresh_pair == known_pair {
                ContactKind::Persisted
            } else {
                ContactKind::Began
            };
            let contact = Contact { kind, ..fresh.clone() };
            self.next.push((contact.pair, contact.clone()));
            events.push(contact);
            if fresh_pair == known_pair {
                known_index += 1;
            }
            fresh_index += 1;
        }
        std::mem::swap(&mut self.known, &mut self.next);
        debug_assert!(events.iter().is_sorted_by_key(|contact| contact.pair), "merge emits events in pair order");
    }
}

impl<U> Default for ContactCache<U> {
    fn default() -> Self {
        Self::new()
    }
}
