use crate::ParseDisplayModeError;
use serde::Deserialize;
use serde::Serialize;
#[cfg(feature = "i18n")]
use smearor_commons_i18n::HasL10nKey;
use std::str::FromStr;

/// The surface kind a Smearor application presents on.
///
/// The vocabulary shared by consumers' display settings: CLI
/// arguments parse it via [`FromStr`], configuration files
/// deserialize it via `serde` and [`From<&str>`] provides the
/// lenient config-bridge conversion that falls back to
/// [`Windowed`](Self::Windowed) on unknown values.
///
/// The surface kind is fixed at startup: a live switch is only
/// offered where the surface allows it (toplevels toggle fullscreen,
/// layer surfaces toggle level and exclusive zone), and a persisted
/// pick decides the next launch.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum), graphql(rename_items = "lowercase"))]
#[serde(rename_all = "lowercase")]
pub enum DisplayMode {
    /// A regular toplevel window.
    #[serde(alias = "Windowed", alias = "WINDOWED")]
    #[default]
    Windowed,
    /// A fullscreened toplevel.
    #[serde(alias = "Fullscreen", alias = "FULLSCREEN")]
    Fullscreen,
    /// A full-surface layer-shell surface.
    #[serde(alias = "Layer", alias = "LAYER")]
    Layer,
}

impl DisplayMode {
    /// The lowercase wire spelling the contract (`io.smearor.Presentation1`),
    /// configuration files and CLI arguments share.
    pub fn wire_name(&self) -> &'static str {
        match self {
            Self::Windowed => "windowed",
            Self::Fullscreen => "fullscreen",
            Self::Layer => "layer",
        }
    }
}

impl std::fmt::Display for DisplayMode {
    /// The lowercase wire spelling - [`Self::wire_name`].
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.wire_name())
    }
}

impl FromStr for DisplayMode {
    type Err = ParseDisplayModeError;

    /// Parses a display mode name case-insensitively; unknown values are
    /// rejected - use [`From<&str>`] for the lenient fallback.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "windowed" => Ok(Self::Windowed),
            "fullscreen" => Ok(Self::Fullscreen),
            "layer" => Ok(Self::Layer),
            _ => Err(ParseDisplayModeError::new(s)),
        }
    }
}

impl From<&str> for DisplayMode {
    /// The lenient counterpart of [`FromStr`]: unknown values fall
    /// back to [`Windowed`](Self::Windowed). Used where a
    /// configuration value feeds a CLI argument and must not fail.
    fn from(s: &str) -> Self {
        s.parse().unwrap_or_default()
    }
}

#[cfg(feature = "i18n")]
impl HasL10nKey for DisplayMode {
    fn l10n_key(&self) -> &str {
        match self {
            Self::Windowed => "display-mode-windowed",
            Self::Fullscreen => "display-mode-fullscreen",
            Self::Layer => "display-mode-layer",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DisplayMode;

    /// Display mode names parse case-insensitively in all variants.
    #[test]
    fn parses_all_display_modes() {
        assert_eq!("windowed".parse(), Ok(DisplayMode::Windowed));
        assert_eq!("Fullscreen".parse(), Ok(DisplayMode::Fullscreen));
        assert_eq!("LAYER".parse(), Ok(DisplayMode::Layer));
        assert_eq!("lAyEr".parse(), Ok(DisplayMode::Layer));
    }

    /// `FromStr` rejects unknown values while `From<&str>` falls
    /// back to `Windowed`.
    #[test]
    fn unknown_values_error_or_fall_back() {
        assert!("tiled".parse::<DisplayMode>().is_err());
        assert_eq!(DisplayMode::from("tiled"), DisplayMode::Windowed);
    }

    /// Serde aliases accept the same case variants `FromStr` does.
    #[test]
    fn serde_aliases_deserialize() {
        assert_eq!(serde_json::from_str::<DisplayMode>("\"Fullscreen\"").ok(), Some(DisplayMode::Fullscreen));
        assert_eq!(serde_json::to_string(&DisplayMode::Layer).ok().as_deref(), Some("\"layer\""));
    }

    /// The wire spelling is the lowercase serde form.
    #[test]
    fn wire_names_are_lowercase() {
        assert_eq!(DisplayMode::Windowed.to_string(), "windowed");
        assert_eq!(DisplayMode::Fullscreen.wire_name(), "fullscreen");
        assert_eq!(DisplayMode::Layer.to_string(), "layer");
    }
}
