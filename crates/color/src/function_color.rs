//! CSS functional color notation: `rgb()`/`rgba()` and
//! `hsl()`/`hsla()`.
//!
//! Both syntax generations are accepted: the comma-separated legacy
//! form (`rgba(40, 60, 255, 0.35)`) and the space-separated CSS Color
//! Module Level 4 form with `/` alpha separator (`rgb(40 60 255 /
//! 0.35)`). `rgb()` channels take `0`-`255` integers or percentages,
//! `hsl()` takes a degree hue and percent saturation/lightness; alpha
//! is a `0.0`-`1.0` float or a percentage.

use crate::Color;
use crate::Hsl;
use crate::ParseColorError;

/// Whether `input` opens a CSS functional color notation
/// (`rgb(`, `rgba(`, `hsl(` or `hsla(`, case-insensitive).
pub(crate) fn is_function_notation(input: &str) -> bool {
    let Some(open) = input.find('(') else {
        return false;
    };
    matches!(input[..open].trim().to_ascii_lowercase().as_str(), "rgb" | "rgba" | "hsl" | "hsla")
}

/// Parses a functional color notation into a normalized
/// [`Color<f64>`].
pub(crate) fn parse_function(input: &str) -> Result<Color<f64>, ParseColorError> {
    let invalid = || ParseColorError::InvalidFunctionNotation { input: input.into() };
    let open = input.find('(').ok_or_else(invalid)?;
    let name = input[..open].trim().to_ascii_lowercase();
    let body = input[open + 1..].strip_suffix(')').ok_or_else(invalid)?;

    let (channels, slash_alpha) = match body.split_once('/') {
        Some((channels, alpha)) => (channels, Some(alpha.trim())),
        None => (body, None),
    };
    let separator = if channels.contains(',') { ',' } else { ' ' };
    let mut tokens: Vec<&str> = channels.split(separator).map(str::trim).filter(|token| !token.is_empty()).collect();
    if let Some(alpha) = slash_alpha {
        tokens.push(alpha);
    }

    match name.as_str() {
        "rgb" | "rgba" => {
            let [r, g, b, a] = take_channels(&tokens).ok_or_else(invalid)?;
            Ok(Color::<f64>::new_rgba(
                rgb_channel(r).ok_or_else(invalid)?,
                rgb_channel(g).ok_or_else(invalid)?,
                rgb_channel(b).ok_or_else(invalid)?,
                alpha(a).ok_or_else(invalid)?,
            ))
        }
        "hsl" | "hsla" => {
            let [h, s, l, a] = take_channels(&tokens).ok_or_else(invalid)?;
            let mut color = Color::<f64>::from(Hsl::new(hue(h).ok_or_else(invalid)?, percent(s).ok_or_else(invalid)?, percent(l).ok_or_else(invalid)?));
            color.a = alpha(a).ok_or_else(invalid)?;
            Ok(color)
        }
        _ => Err(invalid()),
    }
}

/// Splits the token list into three channels plus alpha (`1.0` when
/// absent) - the fourth token doubles as alpha for the legacy comma
/// form and the pushed `/` part for the Level 4 form.
fn take_channels<'a>(tokens: &[&'a str]) -> Option<[&'a str; 4]> {
    match *tokens {
        [r, g, b] => Some([r, g, b, "1"]),
        [r, g, b, a] => Some([r, g, b, a]),
        _ => None,
    }
}

/// An `rgb()` channel: `0`-`255` or a percentage, clamped into
/// `0.0`-`1.0`.
fn rgb_channel(token: &str) -> Option<f64> {
    Some(percent_or(token, 255.0).map(|value| value / 255.0)?.clamp(0.0, 1.0))
}

/// A hue angle: plain degrees, optionally `deg`-suffixed.
fn hue(token: &str) -> Option<f64> {
    token.strip_suffix("deg").unwrap_or(token).parse::<f64>().ok()
}

/// A saturation/lightness channel: percentage only (CSS requires `%`).
fn percent(token: &str) -> Option<f64> {
    token.strip_suffix('%')?.parse::<f64>().ok().map(|value| (value / 100.0).clamp(0.0, 1.0))
}

/// An alpha channel: `0.0`-`1.0` float or percentage, clamped.
fn alpha(token: &str) -> Option<f64> {
    Some(percent_or(token, 1.0)?.clamp(0.0, 1.0))
}

/// `token` as a plain number or a `full_scale`-reaching percentage.
fn percent_or(token: &str, full_scale: f64) -> Option<f64> {
    match token.strip_suffix('%') {
        Some(percent) => percent.parse::<f64>().ok().map(|value| value / 100.0 * full_scale),
        None => token.parse::<f64>().ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::is_function_notation;
    use super::parse_function;
    use crate::Color;

    #[test]
    fn detects_function_notations() {
        for input in ["rgb(255,0,0)", "rgba(1,2,3,0.5)", "hsl(120 50% 50%)", "HSLA(0,0%,0%,1)", "RGB( 1 2 3 )"] {
            assert!(is_function_notation(input), "{input}");
        }
        for input in ["#FF0000", "red", "rgbx(1,2,3)", "(rgb)", ""] {
            assert!(!is_function_notation(input), "{input}");
        }
    }

    #[test]
    fn parses_rgb_forms() {
        let expected = Color::<f64>::new(1.0, 0.0, 0.0);
        for input in ["rgb(255,0,0)", "rgb(255, 0, 0)", "rgb(255 0 0)", "rgb(100% 0% 0%)", "rgb(255 0 0 / 100%)"] {
            assert_eq!(parse_function(input).unwrap(), expected, "{input}");
        }
    }

    #[test]
    fn parses_rgba_alpha_forms() {
        for input in ["rgba(40,60,255,0.35)", "rgb(40 60 255 / 0.35)", "rgba(40 60 255 / 35%)"] {
            let color = parse_function(input).unwrap();
            assert!((color.b - 1.0).abs() < 1e-9, "{input}");
            assert!((color.a - 0.35).abs() < 1e-9, "{input}");
        }
    }

    #[test]
    fn parses_hsl_forms() {
        for input in [
            "hsl(120, 100%, 50%)",
            "hsl(120 100% 50%)",
            "hsla(120, 100%, 50%, 0.5)",
            "hsl(120deg 100% 50% / 0.5)",
        ] {
            let color = parse_function(input).unwrap();
            assert!((color.g - 1.0).abs() < 1e-9, "{input}: {color:?}");
            assert!((color.b).abs() < 1e-9, "{input}: {color:?}");
        }
        let transparent = parse_function("hsla(120, 100%, 50%, 0.5)").unwrap();
        assert!((transparent.a - 0.5).abs() < 1e-9);
    }

    #[test]
    fn rejects_malformed_functions() {
        for input in [
            "rgb(1,2)",
            "rgb(1 2 3 4 5)",
            "rgb(a,b,c)",
            "hsl(1, 2, 3)",
            "rgb(1,2,3",
            "rgba(1 2 3 / 0.5 / 0.6)",
            "hsl(abc, 50%, 50%)",
        ] {
            assert!(parse_function(input).is_err(), "{input}");
        }
    }

    #[test]
    fn out_of_range_channels_clamp() {
        let color = parse_function("rgb(300, -5, 0)").unwrap();
        assert_eq!(color, Color::<f64>::new(1.0, 0.0, 0.0));
    }
}
