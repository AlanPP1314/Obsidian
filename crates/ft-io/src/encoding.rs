//! Encoding fallback compatible with the Python parser.
//!
//! The original reads most files as UTF-8 with `errors="ignore"`, and probes
//! `utf-8 -> gbk -> latin-1 -> cp936 -> utf-16` when detecting a format.
//! `encoding_rs` does not expose an "ignore invalid bytes" mode directly, so
//! strict decoding is attempted first and a lossy decode with replacement
//! characters removed is used as the fallback.

use encoding_rs::{Encoding, GBK, UTF_16BE, UTF_16LE, UTF_8, WINDOWS_1252};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedText {
    pub text: String,
    pub encoding: &'static str,
    pub had_invalid_bytes: bool,
}

const CANDIDATES: [(&str, &Encoding); 5] = [
    ("utf-8", UTF_8),
    ("gbk", GBK),
    ("latin-1", WINDOWS_1252),
    ("cp936", GBK),
    ("utf-16", UTF_16LE),
];

fn strict_decode(bytes: &[u8], encoding: &'static Encoding) -> Option<String> {
    encoding
        .decode_without_bom_handling_and_without_replacement(bytes)
        .map(|cow| cow.into_owned())
}

fn lossy_without_replacements(bytes: &[u8], encoding: &'static Encoding) -> String {
    let (cow, _) = encoding.decode_without_bom_handling(bytes);
    cow.chars().filter(|c| *c != '\u{FFFD}').collect()
}

/// Strict probe used for format detection. Returns `None` when the candidate
/// cannot decode the sample cleanly.
pub fn decode_strict(bytes: &[u8], label: &str) -> Option<String> {
    let enc = Encoding::for_label(label.as_bytes())?;
    strict_decode(bytes, enc)
}

/// Decode with `errors="ignore"` semantics.
pub fn decode_ignore(bytes: &[u8], label: &str) -> DecodedText {
    let enc = Encoding::for_label(label.as_bytes()).unwrap_or(UTF_8);
    match strict_decode(bytes, enc) {
        Some(text) => DecodedText {
            text,
            encoding: enc.name(),
            had_invalid_bytes: false,
        },
        None => DecodedText {
            text: lossy_without_replacements(bytes, enc),
            encoding: enc.name(),
            had_invalid_bytes: true,
        },
    }
}

/// Try the same candidate order as the original format detector.
pub fn decode_auto(bytes: &[u8]) -> DecodedText {
    for (label, enc) in CANDIDATES {
        if let Some(text) = strict_decode(bytes, enc) {
            return DecodedText {
                text,
                encoding: label,
                had_invalid_bytes: false,
            };
        }
    }
    decode_ignore(bytes, "utf-8")
}

/// Detect UTF-16 BOM explicitly; the generic candidate list otherwise treats
/// UTF-16 as little-endian only.
pub fn decode_with_bom(bytes: &[u8]) -> Option<DecodedText> {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        return Some(decode_ignore(&bytes[2..], "utf-16le"));
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        return Some(DecodedText {
            text: lossy_without_replacements(&bytes[2..], UTF_16BE),
            encoding: "utf-16be",
            had_invalid_bytes: false,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_utf8_and_gbk() {
        assert_eq!(decode_auto("Result,值".as_bytes()).text, "Result,值");
        let (gbk_bytes, _, _) = GBK.encode("测试");
        assert_eq!(decode_auto(&gbk_bytes).text, "测试");
    }

    #[test]
    fn ignores_invalid_utf8_bytes() {
        let bytes = b"abc\xFFdef";
        let out = decode_ignore(bytes, "utf-8");
        assert_eq!(out.text, "abcdef");
        assert!(out.had_invalid_bytes);
    }
}
