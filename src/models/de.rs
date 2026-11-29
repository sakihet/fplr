use std::fmt;

use serde::Deserializer;
use serde::de::{self, Visitor};

/// Deserialize a number that the FPL API sends as a string (e.g. `"5.0"`).
///
/// Lenient on purpose: numbers, numeric strings, empty strings and `null` are all
/// accepted, and strings that do not parse to a finite number (including "NaN" and
/// "inf") become `0.0`. A single odd value must not fail the whole response
/// (e.g. `bootstrap-static`). Booleans, arrays and objects are still rejected.
///
/// Pair with `#[serde(default)]` so a missing key also falls back to `0.0`.
pub fn lenient_f64<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
    deserializer.deserialize_any(LenientF64Visitor)
}

struct LenientF64Visitor;

impl<'de> Visitor<'de> for LenientF64Visitor {
    type Value = f64;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a number, a numeric string or null")
    }

    fn visit_f64<E: de::Error>(self, v: f64) -> Result<f64, E> {
        Ok(v)
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<f64, E> {
        Ok(v as f64)
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<f64, E> {
        Ok(v as f64)
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<f64, E> {
        Ok(v.trim()
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .unwrap_or(0.0))
    }

    fn visit_unit<E: de::Error>(self) -> Result<f64, E> {
        Ok(0.0)
    }

    fn visit_none<E: de::Error>(self) -> Result<f64, E> {
        Ok(0.0)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<f64, D::Error> {
        deserializer.deserialize_any(self)
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Wrapper {
        #[serde(deserialize_with = "super::lenient_f64")]
        value: f64,
    }

    fn parse(json: &str) -> f64 {
        serde_json::from_str::<Wrapper>(json).unwrap().value
    }

    #[test]
    fn test_lenient_f64_numeric_string() {
        assert_eq!(parse(r#"{"value": "5.0"}"#), 5.0);
        assert_eq!(parse(r#"{"value": "0.35"}"#), 0.35);
    }

    #[test]
    fn test_lenient_f64_number() {
        assert_eq!(parse(r#"{"value": 1.5}"#), 1.5);
        assert_eq!(parse(r#"{"value": 3}"#), 3.0);
        assert_eq!(parse(r#"{"value": -2}"#), -2.0);
    }

    #[test]
    fn test_lenient_f64_invalid_falls_back_to_zero() {
        assert_eq!(parse(r#"{"value": ""}"#), 0.0);
        assert_eq!(parse(r#"{"value": "n/a"}"#), 0.0);
        assert_eq!(parse(r#"{"value": null}"#), 0.0);
    }

    #[test]
    fn test_lenient_f64_non_finite_falls_back_to_zero() {
        assert_eq!(parse(r#"{"value": "NaN"}"#), 0.0);
        assert_eq!(parse(r#"{"value": "inf"}"#), 0.0);
        assert_eq!(parse(r#"{"value": "-infinity"}"#), 0.0);
    }

    #[test]
    fn test_lenient_f64_missing_key_with_default() {
        #[derive(Deserialize)]
        struct WithDefault {
            #[serde(default, deserialize_with = "super::lenient_f64")]
            value: f64,
        }
        let parsed: WithDefault = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed.value, 0.0);
    }
}
