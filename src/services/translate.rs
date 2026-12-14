use serde_json::Value;

use crate::http::{self, url_encode};

fn lang_iso_code(target_lang: &str) -> &'static str {
    match target_lang.to_ascii_lowercase().as_str() {
        "indonesian" | "indonesia" | "id" => "id",
        "japanese" | "jepang" | "ja" => "ja",
        "korean" | "korea" | "ko" => "ko",
        "arabic" | "arab" | "ar" => "ar",
        "spanish" | "spanyol" | "es" => "es",
        _ => "en",
    }
}

const MAX_TRANSLATE_CHARS: usize = 1500;

/// 100% free instant translation (auto-detects source language, zero API key required).
pub fn translate_free(target_lang: &str, source_text: &str, is_id: bool) -> Result<String, String> {
    let clipped: String = source_text.trim().chars().take(MAX_TRANSLATE_CHARS).collect();
    if clipped.is_empty() {
        return Err(if is_id { "Teks kosong" } else { "Empty input" }.into());
    }
    let tl = lang_iso_code(target_lang);
    let url = format!(
        "https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl={tl}&dt=t&q={}",
        url_encode(&clipped)
    );
    let resp = http::get(&url, &[("Accept", "application/json")], 10_000)?;
    if resp.status != 200 {
        return Err(format!("Translate HTTP {}", resp.status));
    }
    let root: Value = serde_json::from_slice(&resp.body).map_err(|e| format!("JSON err: {e}"))?;
    let segs = root
        .get(0)
        .and_then(|v| v.as_array())
        .ok_or_else(|| {
            if is_id {
                "Format terjemahan tidak dikenali"
            } else {
                "Unrecognized translation response"
            }
        })?;
    let mut out = String::new();
    for seg in segs {
        if let Some(part) = seg.get(0).and_then(|v| v.as_str()) {
            out.push_str(part);
        }
    }
    let clean = out.trim().to_string();
    if clean.is_empty() {
        return Err(if is_id {
            "Hasil terjemahan kosong"
        } else {
            "Empty translation result"
        }
        .into());
    }
    Ok(clean)
}
