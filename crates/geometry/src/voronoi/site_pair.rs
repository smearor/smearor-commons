//! `SitePair` - an unordered pair of site indices, normalized.

use crate::voronoi::Site;
use serde::Deserialize;
use serde::Serialize;

/// Two distinct sites seen as an unordered edge endpoint pair -
/// the key [`VoronoiRidge`]s and [`DelaunayEdge`]s share. `new`
/// normalizes the order (`lower` before `higher`), so equal pairs
/// compare, sort and dedupe identically no matter which cell
/// surfaced the boundary first.
///
/// [`VoronoiRidge`]: crate::VoronoiRidge
/// [`DelaunayEdge`]: crate::DelaunayEdge
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SitePair {
    /// The smaller site index.
    pub lower: Site,
    /// The larger site index.
    pub higher: Site,
}

impl SitePair {
    /// The pair of `a` and `b` in normalized order; `a == b`
    /// yields a self-pair (callers never build one - coincident
    /// sites share a cell without a ridge).
    pub const fn new(a: Site, b: Site) -> Self {
        if a.0 <= b.0 {
            Self { lower: a, higher: b }
        } else {
            Self { lower: b, higher: a }
        }
    }

    /// Whether `site` is one of the two endpoints.
    pub fn contains(&self, site: Site) -> bool {
        self.lower == site || self.higher == site
    }

    /// The endpoint opposite `site`, or `None` when `site` is not
    /// part of this pair - the shape `neighbors` lookups share.
    pub fn other(&self, site: Site) -> Option<Site> {
        if self.lower == site {
            Some(self.higher)
        } else if self.higher == site {
            Some(self.lower)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_normalizes_the_order() {
        assert_eq!(SitePair::new(Site(3), Site(1)), SitePair::new(Site(1), Site(3)));
        assert_eq!(SitePair::new(Site(3), Site(1)).lower, Site(1));
    }

    #[test]
    fn other_picks_the_opposite_endpoint() {
        let pair = SitePair::new(Site(1), Site(3));
        assert_eq!(pair.other(Site(1)), Some(Site(3)));
        assert_eq!(pair.other(Site(3)), Some(Site(1)));
        assert_eq!(pair.other(Site(2)), None);
        assert!(pair.contains(Site(1)) && !pair.contains(Site(2)));
    }

    #[test]
    fn serde_roundtrip_keeps_the_shape() {
        let pair = SitePair::new(Site(1), Site(3));
        let json = serde_json::to_string(&pair).unwrap_or_else(|_| panic!("serializes"));
        assert_eq!(json, r#"{"lower":1,"higher":3}"#);
        let parsed: SitePair = serde_json::from_str(&json).unwrap_or_else(|_| panic!("deserializes"));
        assert_eq!(parsed, pair);
    }
}
