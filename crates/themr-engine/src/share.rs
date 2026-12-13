//! Palette in a URL fragment.
//!
//! The payload is the native schema, base64url-encoded, so a shared link and a
//! saved file carry exactly the same information and round-trip through the
//! same parser. Hand-written base64: a dependency would be larger than this.

use std::fmt;

use crate::model::Palette;
use crate::native::{from_native_json, to_native_json};

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

#[derive(Debug, Clone, PartialEq)]
pub struct ShareError(pub String);

impl fmt::Display for ShareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ShareError {}

fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(ALPHABET[(n >> 18) as usize & 63] as char);
        out.push(ALPHABET[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[n as usize & 63] as char);
        }
    }
    out
}

fn decode(text: &str) -> Result<Vec<u8>, ShareError> {
    if text.len() > 64 * 1024 {
        return Err(ShareError("payload is too large for a link".into()));
    }
    let mut bits: u32 = 0;
    let mut count = 0;
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for ch in text.chars() {
        // Tolerate padding from a pasted standard-base64 variant.
        if ch == '=' {
            continue;
        }
        let value = match ch {
            'A'..='Z' => ch as u32 - 'A' as u32,
            'a'..='z' => ch as u32 - 'a' as u32 + 26,
            '0'..='9' => ch as u32 - '0' as u32 + 52,
            '-' | '+' => 62,
            '_' | '/' => 63,
            _ => return Err(ShareError(format!("unexpected character {ch:?}"))),
        };
        bits = (bits << 6) | value;
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    Ok(out)
}

/// The fragment payload for a palette, without the leading `#`.
pub fn encode_palette(p: &Palette) -> String {
    encode(to_native_json(p).as_bytes())
}

/// Read a fragment payload back. Unknown top-level keys survive, because the
/// native parser keeps them.
pub fn decode_palette(text: &str) -> Result<Palette, ShareError> {
    let bytes = decode(text)?;
    let json = String::from_utf8(bytes).map_err(|_| ShareError("payload is not UTF-8".into()))?;
    from_native_json(&json).map_err(|e| ShareError(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oversized_payload_is_refused_before_decoding() {
        let huge = "A".repeat(70 * 1024);
        let err = decode_palette(&huge).expect_err("refused");
        assert!(err.to_string().contains("too large"), "{err}");
    }
    use crate::presets::{preset, preset_names};

    #[test]
    fn every_preset_survives_the_fragment() {
        for name in preset_names() {
            let p = preset(name).expect("preset ships");
            let encoded = encode_palette(&p);
            let back = decode_palette(&encoded).expect("decodes");
            assert_eq!(back, p, "{name}");
            assert_eq!(to_native_json(&back), to_native_json(&p), "{name} bytes");
        }
    }

    #[test]
    fn the_alphabet_is_url_safe() {
        let encoded = encode_palette(&preset("Wana Dark").expect("preset"));
        assert!(!encoded.contains(['+', '/', '=']), "not URL-safe");
        assert!(
            encoded
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        );
    }

    #[test]
    fn unknown_keys_survive_the_fragment() {
        let mut p = preset("Wana Dark").expect("preset");
        p.slot_map.insert("custom_slot".into(), "base0E".into());
        let back = decode_palette(&encode_palette(&p)).expect("decodes");
        assert_eq!(
            back.slot_map.get("custom_slot"),
            Some(&"base0E".to_string())
        );
    }

    #[test]
    fn damaged_payloads_are_rejected() {
        assert!(decode_palette("not valid base64!").is_err());
        assert!(decode_palette("").is_err());
        // Valid base64, but not a palette document.
        assert!(decode_palette("aGVsbG8").is_err());
    }

    #[test]
    fn padding_from_standard_base64_is_tolerated() {
        let p = preset("Wana Dark").expect("preset");
        let encoded = encode_palette(&p);
        let padded = match encoded.len() % 4 {
            0 => encoded.clone(),
            2 => format!("{encoded}=="),
            _ => format!("{encoded}="),
        };
        assert_eq!(decode_palette(&padded).expect("decodes"), p);
    }
}
