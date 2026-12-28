use crate::ParseKeyboardInteractivityError;
use serde::Deserialize;
use serde::Serialize;
use std::str::FromStr;

/// The layer-shell keyboard-interactivity modes - whether and how a
/// layer surface takes keyboard focus.
///
/// The vocabulary shared by `io.smearor.Presentation1`'s
/// `KeyboardInteractivity` property and by [`crate::LayerConfig`]:
/// the wire names are the layer-shell protocol spellings
/// (`"none"`/`"exclusive"`/`"on-demand"`), parsed via [`FromStr`]
/// and rendered via [`Display`](std::fmt::Display). With the
/// `gtk4-layer-shell` feature the value converts into
/// [`gtk4_layer_shell::KeyboardMode`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum), graphql(rename_items = "lowercase"))]
pub enum KeyboardInteractivity {
    /// The surface never receives keyboard focus - clicks pass
    /// through to the windows below (the protocol default).
    #[default]
    #[serde(rename = "none", alias = "None", alias = "NONE")]
    None,
    /// The surface grabs all keyboard input while visible - panels
    /// and launchers that must not lose focus.
    #[serde(rename = "exclusive", alias = "Exclusive", alias = "EXCLUSIVE")]
    Exclusive,
    /// The surface receives keyboard focus only when the user
    /// interacts with it - overlay apps that are occasionally typed
    /// into (memo, ideas-board).
    #[serde(rename = "on-demand", alias = "on_demand", alias = "OnDemand", alias = "ON_DEMAND")]
    OnDemand,
}

impl KeyboardInteractivity {
    /// The lowercase wire spelling the contract
    /// (`io.smearor.Presentation1`), configuration files and CLI
    /// arguments share.
    pub fn wire_name(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Exclusive => "exclusive",
            Self::OnDemand => "on-demand",
        }
    }
}

impl std::fmt::Display for KeyboardInteractivity {
    /// The lowercase wire spelling - [`Self::wire_name`].
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.wire_name())
    }
}

impl FromStr for KeyboardInteractivity {
    type Err = ParseKeyboardInteractivityError;

    /// Parses a keyboard interactivity mode case-insensitively;
    /// `on_demand`/`ondemand` spellings are accepted alongside the
    /// canonical `on-demand`. Unknown values are rejected.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "none" => Ok(Self::None),
            "exclusive" => Ok(Self::Exclusive),
            "on-demand" | "on_demand" | "ondemand" => Ok(Self::OnDemand),
            _ => Err(ParseKeyboardInteractivityError::new(s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::KeyboardInteractivity;

    /// Mode names parse case-insensitively, `on-demand` in all its
    /// spellings.
    #[test]
    fn parses_all_modes_case_insensitively() {
        assert_eq!("none".parse(), Ok(KeyboardInteractivity::None));
        assert_eq!("Exclusive".parse(), Ok(KeyboardInteractivity::Exclusive));
        assert_eq!("on-demand".parse(), Ok(KeyboardInteractivity::OnDemand));
        assert_eq!("on_demand".parse(), Ok(KeyboardInteractivity::OnDemand));
        assert_eq!("ONDEMAND".parse(), Ok(KeyboardInteractivity::OnDemand));
    }

    /// `FromStr` rejects unknown values.
    #[test]
    fn unknown_values_error() {
        assert!("grab".parse::<KeyboardInteractivity>().is_err());
    }

    /// The default is the protocol default: no keyboard focus.
    #[test]
    fn default_is_none() {
        assert_eq!(KeyboardInteractivity::default(), KeyboardInteractivity::None);
    }
}
