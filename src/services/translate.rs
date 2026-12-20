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

/// `#16` Batch-translates synced lyric lines once per track with an LRU JSON cache (max 50 tracks).
pub fn translate_lyrics_cached(
    track_key: &str,
    target_lang: &str,
    lines: &[String],
    is_id: bool,
) -> Result<Vec<String>, String> {
    if track_key.is_empty() || lines.is_empty() {
        return Ok(Vec::new());
    }
    let tl = lang_iso_code(target_lang);
    let cache_key = format!("{tl}|{track_key}");
    let cache_path = crate::config::data_dir().join("cache_lyrics_tr.json");
    let mut entries: Vec<(String, Vec<String>)> = std::fs::read_to_string(&cache_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    if let Some(pos) = entries.iter().position(|(k, _)| k == &cache_key) {
        let hit = entries.remove(pos);
        let out = hit.1.clone();
        entries.push(hit);
        if let Ok(json) = serde_json::to_string(&entries) {
            let _ = std::fs::write(&cache_path, json);
        }
        return Ok(out);
    }

    // Cap batch size so one single HTTP request translates the whole song cleanly.
    let take_n = lines.len().min(60);
    let joined: String = lines[..take_n].join("\n");
    let translated = translate_free(target_lang, &joined, is_id)?;
    let out: Vec<String> = translated.lines().map(|l| l.trim().to_string()).collect();

    entries.push((cache_key, out.clone()));
    if entries.len() > 50 {
        let drop_n = entries.len() - 50;
        entries.drain(0..drop_n);
    }
    if let Ok(json) = serde_json::to_string(&entries) {
        let _ = std::fs::write(&cache_path, json);
    }
    Ok(out)
}
