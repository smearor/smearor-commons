//! The shipped GL effects: `water`, `blobs`, `matrix`, `space`.
//!
//! Each directory is self-contained - effect struct, params
//! struct and `include_str!`d fragment shaders.

mod blobs;
mod matrix;
mod space;
mod water;

pub use blobs::Blobs;
pub use blobs::BlobsParams;
pub use matrix::GlyphSet;
pub use matrix::Matrix;
pub use matrix::MatrixParams;
pub use space::Space;
pub use space::SpaceParams;
pub use water::Water;
pub use water::WaterParams;

#[cfg(test)]
mod tests {
    use crate::ParamKind;
    use crate::ParamValue;
    use crate::gl::EffectRegistry;
    use crate::gl::params::default_values;
    use serde_json::json;

    /// Every stock effect, by registered name.
    fn stock_effects() -> Vec<(&'static str, Box<dyn crate::gl::Effect>)> {
        let registry = EffectRegistry::stock();
        ["water", "blobs", "matrix", "space"]
            .iter()
            .map(|name| (*name, registry.create(name).expect("registered")))
            .collect()
    }

    #[test]
    fn stock_defaults_match_spec_defaults() {
        for (name, effect) in stock_effects() {
            assert_eq!(effect.values(), default_values(effect.params()), "{name}: `Default` impl drifted from the PARAMS defaults");
        }
    }

    #[test]
    fn every_spec_key_accepts_its_default_via_json() {
        for (name, mut effect) in stock_effects() {
            for spec in effect.params() {
                let json = match &spec.kind {
                    ParamKind::Float { default, .. } => json!({ spec.key: default }),
                    ParamKind::Int { default, .. } => json!({ spec.key: default }),
                    ParamKind::Toggle { default } => json!({ spec.key: default }),
                    ParamKind::Color { default } => {
                        json!({ spec.key: serde_json::to_value(default).expect("color serializes") })
                    }
                    ParamKind::Choice { options, default } => json!({ spec.key: options[*default] }),
                    ParamKind::Text { default } => json!({ spec.key: default }),
                };
                if let Err(error) = effect.set_params(&json) {
                    panic!("{name}.{} rejected its own default: {error}", spec.key);
                }
            }
        }
    }

    #[test]
    fn set_values_round_trips_live_state() {
        for (name, mut effect) in stock_effects() {
            let values = effect.values();
            effect.set_values(&values).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(effect.values(), values, "{name}: values() not stable under set_values");
        }
    }

    #[test]
    fn palette_choices_parse_from_names() {
        let mut effect = stock_effects().remove(0).1;
        effect.set_params(&json!({ "palette": "inferno" })).expect("valid");
        assert_eq!(effect.values()[4], ParamValue::Choice(2), "water.palette should be inferno");
    }
}
