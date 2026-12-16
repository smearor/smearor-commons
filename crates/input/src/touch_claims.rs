//! `TouchClaims` - which live contact holds which claim.

use crate::contact::Contact;
use std::collections::HashMap;
use std::collections::hash_map::Iter;

/// Tracks the claims live input contacts hold.
///
/// Contacts claim on [`TouchPhase::Begin`](crate::TouchPhase),
/// keep the claim through `Update` and release it on `End` - what
/// a claim *is* (a grabbed piece, a mallet slot, a drawn route)
/// and who may take it stays the consumer's policy. The mouse is
/// just another [`Contact`], so pointer input keeps working on a
/// desktop without a touchscreen.
#[derive(Debug)]
pub struct TouchClaims<T> {
    /// Live claims by contact.
    claims: HashMap<Contact, T>,
}

impl<T> Default for TouchClaims<T> {
    fn default() -> Self {
        Self { claims: HashMap::new() }
    }
}

impl<T> TouchClaims<T> {
    /// An empty claim set - every contact starts free.
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores `claim` for `contact`, returning a displaced
    /// previous claim if the contact was already holding one.
    pub fn claim(&mut self, contact: Contact, claim: T) -> Option<T> {
        self.claims.insert(contact, claim)
    }

    /// The claim `contact` currently holds, if any.
    pub fn get(&self, contact: &Contact) -> Option<&T> {
        self.claims.get(contact)
    }

    /// The claim `contact` currently holds, mutably, if any.
    pub fn get_mut(&mut self, contact: &Contact) -> Option<&mut T> {
        self.claims.get_mut(contact)
    }

    /// Drops `contact`'s claim, returning what it held.
    pub fn release(&mut self, contact: &Contact) -> Option<T> {
        self.claims.remove(contact)
    }

    /// Whether `contact` currently holds a claim.
    pub fn contains(&self, contact: &Contact) -> bool {
        self.claims.contains_key(contact)
    }

    /// How many claims are live.
    pub fn len(&self) -> usize {
        self.claims.len()
    }

    /// Whether no contact holds a claim.
    pub fn is_empty(&self) -> bool {
        self.claims.is_empty()
    }

    /// Drops every claim.
    pub fn clear(&mut self) {
        self.claims.clear();
    }

    /// Iterates the live `(contact, claim)` pairs.
    pub fn iter(&self) -> Iter<'_, Contact, T> {
        self.claims.iter()
    }

    /// Iterates the contacts currently holding a claim.
    pub fn contacts(&self) -> impl Iterator<Item = &Contact> {
        self.claims.keys()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claim_then_get_then_release_round_trips() {
        let mut claims = TouchClaims::new();
        assert!(claims.claim(Contact::Mouse, 7).is_none());
        assert_eq!(claims.get(&Contact::Mouse), Some(&7));
        assert_eq!(claims.release(&Contact::Mouse), Some(7));
        assert_eq!(claims.release(&Contact::Mouse), None);
    }

    #[test]
    fn reclaiming_displaces_the_previous_claim() {
        let mut claims = TouchClaims::new();
        claims.claim(Contact::Mouse, 1);
        assert_eq!(claims.claim(Contact::Mouse, 2), Some(1));
        assert_eq!(claims.get(&Contact::Mouse), Some(&2));
    }

    #[test]
    fn len_and_clear_track_live_claims() {
        let mut claims = TouchClaims::new();
        assert!(claims.is_empty());
        claims.claim(Contact::Mouse, 1);
        assert_eq!(claims.len(), 1);
        claims.clear();
        assert!(claims.is_empty());
    }
}
