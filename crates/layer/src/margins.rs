use crate::AnchorEdge;
use crate::ParseMarginsError;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Pixels;
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// Per-edge pixel margins of a layer-shell surface - the map
/// counterpart of [`Anchors`].
///
/// Keys are the [`AnchorEdge`]s, values the pixel offset from that
/// edge; edges absent from the map keep a `0` margin. The wire form
/// is `top=12;left=0` ([`Display`]/[`FromStr`]); the D-Bus `a{si}`
/// form decodes through the `zbus`-gated [`TryFrom`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Margins(BTreeMap<AnchorEdge, Pixels<i32>>);

impl Margins {
    /// The edge → pixels map in [`AnchorEdge`] order.
    pub fn as_map(&self) -> &BTreeMap<AnchorEdge, Pixels<i32>> {
        &self.0
    }

    /// Consumes the newtype and returns the map.
    pub fn into_map(self) -> BTreeMap<AnchorEdge, Pixels<i32>> {
        self.0
    }

    /// The margin on `edge` - `0` for edges absent from the map.
    pub fn margin(&self, edge: AnchorEdge) -> Pixels<i32> {
        self.0.get(&edge).copied().unwrap_or_else(|| Pixels::new(0))
    }

    /// Whether the map holds no margins.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<BTreeMap<AnchorEdge, Pixels<i32>>> for Margins {
    /// Wraps a map as margins - the typed accessor.
    fn from(map: BTreeMap<AnchorEdge, Pixels<i32>>) -> Self {
        Self(map)
    }
}

impl From<Margins> for BTreeMap<AnchorEdge, Pixels<i32>> {
    fn from(margins: Margins) -> Self {
        margins.0
    }
}

impl fmt::Display for Margins {
    /// `top=12;left=0` - no trailing `;`; the empty map formats to
    /// the empty string.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let joined = self.0.iter().map(|(edge, pixels)| format!("{edge}={}", pixels.0)).collect::<Vec<_>>().join(";");
        formatter.write_str(&joined)
    }
}

impl FromStr for Margins {
    type Err = ParseMarginsError;

    /// Parses the `Display` form; each pair needs a `=` separator,
    /// the name a valid edge, the value a base-10 integer. Empty
    /// pairs are skipped, an empty string parses to the empty map;
    /// the first malformed pair fails the whole parse.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let mut map = BTreeMap::new();
        for pair in raw.split(';') {
            if pair.is_empty() {
                continue;
            }
            let (edge, pixels) = pair.split_once('=').ok_or_else(|| ParseMarginsError::new(pair))?;
            let edge: AnchorEdge = edge.parse().map_err(|_| ParseMarginsError::new(pair))?;
            let pixels: i32 = pixels.parse().map_err(|_| ParseMarginsError::new(pair))?;
            map.insert(edge, Pixels::new(pixels));
        }
        Ok(Self(map))
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::Variant<'_>> for Margins {
    type Error = zbus::Error;

    /// An `a{si}` variant - edge wire name to pixel margin; the
    /// first unde decodable key or value fails the whole decode.
    fn try_from(value: &zbus::Variant<'_>) -> Result<Self, Self::Error> {
        let dict = value.downcast_ref::<&zbus::Dict>()?;
        let mut map = BTreeMap::new();
        for (key, value) in dict.iter() {
            let key: &str = key.try_into()?;
            let edge: AnchorEdge = key.parse().map_err(|_: crate::ParseAnchorEdgeError| zbus::Error::IncorrectType)?;
            let pixels: i32 = value.try_into()?;
            map.insert(edge, Pixels::new(pixels));
        }
        Ok(Self(map))
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for Margins {
    type Error = zbus::Error;

    /// The `OwnedVariant` counterpart - delegates to the
    /// [`zbus::Variant`]-level decode.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        Self::try_from(&**value)
    }
}

#[cfg(test)]
mod tests {
    use super::AnchorEdge;
    use super::Margins;
    use smearor_commons_geometry::Pixels;
    use std::collections::BTreeMap;
    use std::str::FromStr;

    /// `Display` and `FromStr` round-trip in edge order.
    #[test]
    fn display_and_from_str_round_trip() {
        let margins = Margins::from(BTreeMap::from([(AnchorEdge::Top, Pixels::new(12)), (AnchorEdge::Left, Pixels::new(0))]));
        assert_eq!(margins.to_string(), "top=12;left=0");
        assert_eq!(Margins::from_str(&margins.to_string()), Ok(margins));
    }

    /// Missing `=`, unknown edges and non-numeric values reject.
    #[test]
    fn malformed_pairs_reject() {
        assert!(Margins::from_str("top").is_err());
        assert!(Margins::from_str("corner=12").is_err());
        assert!(Margins::from_str("top=far").is_err());
    }

    /// `margin` returns `0` for edges absent from the map.
    #[test]
    fn margin_defaults_to_zero() {
        let margins = Margins::from(BTreeMap::from([(AnchorEdge::Top, Pixels::new(12))]));
        assert_eq!(margins.margin(AnchorEdge::Top), Pixels::new(12));
        assert_eq!(margins.margin(AnchorEdge::Bottom), Pixels::new(0));
    }
}
