use std::collections::HashSet;

use serde::Deserialize;
use serde_json::{json, Value};

use crate::http::{self, url_encode};

#[derive(Debug, Clone)]
pub struct LyricLine {
    pub time_ms: i64,
    pub end_ms: Option<i64>,
    pub text: String,
}

#[derive(Debug, Clone, Default)]
pub struct LyricsTrack {
    pub track_key: String,
    pub synced: Vec<LyricLine>,
    pub plain: Vec<String>,
    pub status: String,
    /// Studio audio track duration (ms) from YouTube Music or LRCLIB, used to detect MV intro/outro differences.
    pub song_duration_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy)]
pub struct LyricWindow<'a> {
    pub active_idx: usize,
    pub prev: &'a str,
    pub cur: &'a str,
    pub next: &'a str,
    pub next2: &'a str,
    /// Smooth 0.0..=1.0 karaoke sweep progress across `cur`.
    pub line_progress: f32,
    pub in_intro: bool,
}

impl LyricsTrack {
    /// Returns a 4-line sing-along window plus live 0.0..=1.0 progress across the active line.
    pub fn window_karaoke(&self, pos_ms: i64, duration_ms: i64) -> LyricWindow<'_> {
        if !self.synced.is_empty() {
            // Before first lyric timestamp (song intro): show subtle intro state & preview first lines
            if pos_ms < self.synced[0].time_ms {
                let first = self.synced[0].text.as_str();
                let second = self.synced.get(1).map(|l| l.text.as_str()).unwrap_or("");
                let intro_prog = if self.synced[0].time_ms > 0 {
                    (pos_ms.max(0) as f32 / self.synced[0].time_ms as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                return LyricWindow {
                    active_idx: 0,
                    prev: "",
                    cur: "",
                    next: first,
                    next2: second,
                    line_progress: intro_prog,
                    in_intro: true,
                };
            }

            let idx = match self.synced.binary_search_by_key(&pos_ms, |l| l.time_ms) {
                Ok(i) => i,
                Err(0) => 0,
                Err(i) => i - 1,
            };
            let start_ms = self.synced[idx].time_ms;
            let prog = if let Some(exact_end) = self.synced[idx].end_ms {
                // YouTube Music provides exact vocal endTimeMilliseconds for Spotify-accurate sweeps!
                let span = (exact_end - start_ms).max(400);
                ((pos_ms - start_ms) as f32 / span as f32).clamp(0.0, 1.0)
            } else {
                let raw_end = self
                    .synced
                    .get(idx + 1)
                    .map(|l| l.time_ms)
                    .unwrap_or_else(|| duration_ms.max(start_ms + 3200));
                let span = (raw_end - start_ms).max(800);
                let sing_ms = ((span as f32 * 0.96) as i64).clamp(800, 9500);
                ((pos_ms - start_ms) as f32 / sing_ms as f32).clamp(0.0, 1.0)
            };

            let prev = if idx > 0 { self.synced[idx - 1].text.as_str() } else { "" };
            let cur = self.synced[idx].text.as_str();
            let next = self.synced.get(idx + 1).map(|l| l.text.as_str()).unwrap_or("");
            let next2 = self.synced.get(idx + 2).map(|l| l.text.as_str()).unwrap_or("");
            LyricWindow {
                active_idx: idx + 1,
                prev,
                cur,
                next,
                next2,
                line_progress: prog,
                in_intro: false,
            }
        } else if !self.plain.is_empty() {
            let n = self.plain.len();
            let (idx, prog) = if duration_ms > 0 && n > 1 {
                let exact = ((pos_ms.max(0) as f64 / duration_ms as f64).clamp(0.0, 0.9999)) * n as f64;
                let i = (exact.floor() as usize).min(n - 1);
                (i, exact.fract() as f32)
            } else {
                (0, 1.0)
            };
            let prev = if idx > 0 { self.plain[idx - 1].as_str() } else { "" };
            let cur = self.plain[idx].as_str();
            let next = self.plain.get(idx + 1).map(|s| s.as_str()).unwrap_or("");
            let next2 = self.plain.get(idx + 2).map(|s| s.as_str()).unwrap_or("");
            LyricWindow {
                active_idx: idx + 1,
                prev,
                cur,
                next,
                next2,
                line_progress: prog,
                in_intro: false,
            }
        } else {
            LyricWindow {
                active_idx: 0,
                prev: "",
                cur: self.status.as_str(),
                next: "",
                next2: "",
                line_progress: 1.0,
                in_intro: false,
            }
        }
    }

    pub fn is_synced(&self) -> bool {
        !self.synced.is_empty()
    }

    /// Returns `(prev_ms, next_ms, next2_ms)` timestamps for Click-to-Seek on visible synced lyric lines!
    pub fn window_seek_targets(&self, pos_ms: i64) -> (Option<i64>, Option<i64>, Option<i64>) {
        if self.synced.is_empty() {
            return (None, None, None);
        }
        if pos_ms < self.synced[0].time_ms {
            let n1 = Some(self.synced[0].time_ms);
            let n2 = self.synced.get(1).map(|l| l.time_ms);
            return (None, n1, n2);
        }
        let idx = match self.synced.binary_search_by_key(&pos_ms, |l| l.time_ms) {
            Ok(i) => i,
            Err(0) => 0,
            Err(i) => i - 1,
        };
        let prev = if idx > 0 { Some(self.synced[idx - 1].time_ms) } else { None };
        let next = self.synced.get(idx + 1).map(|l| l.time_ms);
        let next2 = self.synced.get(idx + 2).map(|l| l.time_ms);
        (prev, next, next2)
    }
}

#[derive(Deserialize)]
struct LrcLibRecord {
    #[serde(rename = "trackName", default)]
    track_name: String,
    #[serde(rename = "artistName", default)]
    artist_name: String,
    #[serde(default)]
    duration: f64,
    #[serde(default)]
    instrumental: bool,
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
    #[serde(rename = "plainLyrics")]
    plain_lyrics: Option<String>,
}

/// Flexible query candidate sent to YouTube Music & LRCLIB in priority order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchQuery {
    TrackArtist(String, String),
    FreeText(String),
}

/// Generates a prioritized, deduplicated list of search queries that handles ANY title convention
/// (`Artist - Song`, `Song - Artist`, `Song by Artist`, `【MV】Artist「Song」`, `@handles`, `ft.`, `Ibra - Topik`, etc.).
pub fn build_search_queries(raw_title: &str, raw_artist: &str) -> Vec<SearchQuery> {
    let channel_artist = clean_artist_token(raw_artist);
    let cleaned = strip_noise_segments(raw_title);
    let mut out: Vec<SearchQuery> = Vec::with_capacity(6);
    let mut seen: HashSet<String> = HashSet::new();

    let mut push = |q: SearchQuery| {
        let key = match &q {
            SearchQuery::TrackArtist(t, a) => format!("ta:{}||{}", t.to_ascii_lowercase(), a.to_ascii_lowercase()),
            SearchQuery::FreeText(s) => format!("q:{}", s.to_ascii_lowercase()),
        };
        let valid = match &q {
            SearchQuery::TrackArtist(t, _) => !t.trim().is_empty(),
            SearchQuery::FreeText(s) => !s.trim().is_empty(),
        };
        if valid && seen.insert(key) {
            out.push(q);
        }
    };

    // 1. Check Japanese/Chinese quoted title pattern: `Artist 「Song」` or `Artist 『Song』`
    if let Some((before, inside)) = extract_cjk_quoted(&cleaned) {
        let song = strip_trailing_noise(&inside);
        let art = if !before.is_empty() { clean_artist_token(&before) } else { channel_artist.clone() };
        if !song.is_empty() {
            if !art.is_empty() {
                push(SearchQuery::TrackArtist(song.clone(), art.clone()));
            }
            push(SearchQuery::FreeText(dedup_words(&format!("{art} {song}"))));
        }
    }

    // 2. Split on ANY common separator (` - `, ` – `, ` — `, ` : `, ` ~ `, ` • `, ` · `, ` by `)
    if let Some((lhs_raw, rhs_raw, is_by)) = split_two_parts(&cleaned) {
        let lhs_song = strip_trailing_noise(lhs_raw);
        let rhs_song = strip_trailing_noise(rhs_raw);
        let lhs_art = clean_artist_token(lhs_raw);
        let rhs_art = clean_artist_token(rhs_raw);

        if !lhs_song.is_empty() && !rhs_song.is_empty() {
            let ch_low = channel_artist.to_ascii_lowercase();
            let lhs_matches_ch = !ch_low.is_empty()
                && (lhs_raw.to_ascii_lowercase().contains(&ch_low)
                    || (!lhs_art.is_empty() && ch_low.contains(&lhs_art.to_ascii_lowercase())));
            let rhs_matches_ch = !ch_low.is_empty()
                && (rhs_raw.to_ascii_lowercase().contains(&ch_low)
                    || (!rhs_art.is_empty() && ch_low.contains(&rhs_art.to_ascii_lowercase())));
            let reversed = is_by
                || (rhs_matches_ch && !lhs_matches_ch)
                || (rhs_raw.contains('@') && !lhs_raw.contains('@'));

            if reversed {
                let best_art = if !channel_artist.is_empty() && !is_generic_channel(&channel_artist) {
                    channel_artist.clone()
                } else {
                    rhs_art.clone()
                };
                if !best_art.is_empty() {
                    push(SearchQuery::TrackArtist(lhs_song.clone(), best_art.clone()));
                }
                push(SearchQuery::FreeText(dedup_words(&format!("{best_art} {lhs_song}"))));
                if !lhs_art.is_empty() {
                    push(SearchQuery::TrackArtist(rhs_song.clone(), lhs_art));
                }
            } else {
                let best_art = if lhs_matches_ch || is_generic_channel(&channel_artist) || channel_artist.is_empty() {
                    lhs_art.clone()
                } else {
                    channel_artist.clone()
                };
                if !best_art.is_empty() {
                    push(SearchQuery::TrackArtist(rhs_song.clone(), best_art.clone()));
                }
                push(SearchQuery::FreeText(dedup_words(&format!("{best_art} {rhs_song}"))));
                if !rhs_art.is_empty() {
                    push(SearchQuery::TrackArtist(lhs_song.clone(), rhs_art));
                }
                if !channel_artist.is_empty() && !is_generic_channel(&channel_artist) {
                    push(SearchQuery::TrackArtist(lhs_song.clone(), channel_artist.clone()));
                }
            }
        }
    }

    // 3. Direct cleaned full title + channel artist
    let full_song = strip_trailing_noise(&cleaned);
    if !full_song.is_empty() {
        if !channel_artist.is_empty() && !is_generic_channel(&channel_artist) {
            push(SearchQuery::TrackArtist(full_song.clone(), channel_artist.clone()));
        }
        let kw = dedup_words(&format!("{channel_artist} {full_song}"));
        push(SearchQuery::FreeText(kw));
        push(SearchQuery::FreeText(dedup_words(&full_song)));
    }

    out.truncate(5);
    out
}

/// Dual-Engine Synced Lyrics Fetcher (100% Free, Zero API Keys):
/// 1. Primary: YouTube Music InnerTube (`WEB_REMIX` Song Search -> `MPLYt_` -> `ANDROID_MUSIC` `timedLyricsData`)
///    Gives official millisecond-accurate LyricFind / Musixmatch synced lyrics with exact `end_ms` — even for
///    Indonesian & indie YouTube songs missing from LRCLIB!
/// 2. Fallback: LRCLIB with strict artist + duration validation so wrong songs are NEVER displayed!
pub fn fetch_lyrics(track_key: String, title: &str, artist: &str, duration_ms: i64, is_id: bool) -> LyricsTrack {
    let gl = if is_id { "ID" } else { "US" };
    let queries = build_search_queries(title, artist);
    if queries.is_empty() {
        return LyricsTrack {
            track_key,
            status: "No track playing".into(),
            ..Default::default()
        };
    }

    let channel_artist = clean_artist_token(artist);
    let known_artist_tokens = build_expected_artist_tokens(&queries, &channel_artist);
    let ref_title_tokens = normalized_word_set(&strip_noise_segments(title));
    let ref_all_tokens = normalized_word_set(&format!("{title} {channel_artist}"));
    let dur_secs = if duration_ms > 5000 { Some(duration_ms as f64 / 1000.0) } else { None };

    let mut any_network_ok = false;

    // ── Engine 1: YouTube Music Official Timed Lyrics ──
    let mut ytm_plain_fallback: Option<LyricsTrack> = None;
    let ytm_queries = build_ytm_search_strings(&queries);
    for yq in ytm_queries.iter().take(2) {
        match fetch_ytm_lyrics(
            &track_key,
            yq,
            gl,
            &ref_title_tokens,
            &ref_all_tokens,
            &known_artist_tokens,
            dur_secs,
        ) {
            YtmOutcome::Synced(track) => return track,
            YtmOutcome::Plain(track) => {
                any_network_ok = true;
                if ytm_plain_fallback.is_none() {
                    ytm_plain_fallback = Some(track);
                }
            }
            YtmOutcome::NotFound => {
                any_network_ok = true;
            }
            YtmOutcome::NetworkError => {}
        }
    }

    // ── Engine 2: LRCLIB Fallback with Strict Anti-False-Positive Scoring ──
    let mut best_score = i32::MIN;
    let mut best_track: Option<LyricsTrack> = None;

    for q in queries {
        let url = match q {
            SearchQuery::TrackArtist(t, a) => format!(
                "https://lrclib.net/api/search?track_name={}&artist_name={}",
                url_encode(&t),
                url_encode(&a)
            ),
            SearchQuery::FreeText(s) => format!("https://lrclib.net/api/search?q={}", url_encode(&s)),
        };

        let Ok(resp) = http::get(&url, &[("Accept", "application/json")], 6500) else {
            continue;
        };
        any_network_ok = true;
        if resp.status != 200 {
            continue;
        }
        let Ok(records) = serde_json::from_slice::<Vec<LrcLibRecord>>(&resp.body) else {
            continue;
        };

        for rec in records {
            if rec.instrumental {
                continue;
            }
            let synced_lines = rec
                .synced_lyrics
                .as_deref()
                .map(parse_lrc)
                .filter(|v| !v.is_empty());
            let plain_lines = if synced_lines.is_none() {
                rec.plain_lyrics.as_deref().and_then(|p| {
                    let v: Vec<String> = p
                        .lines()
                        .map(|l| normalize_lyric_text(l))
                        .filter(|l| !l.is_empty())
                        .collect();
                    if v.is_empty() { None } else { Some(v) }
                })
            } else {
                None
            };
            if synced_lines.is_none() && plain_lines.is_none() {
                continue;
            }

            let score = score_candidate(
                &rec.track_name,
                &rec.artist_name,
                if rec.duration > 10.0 { Some(rec.duration) } else { None },
                synced_lines.is_some(),
                &ref_title_tokens,
                &ref_all_tokens,
                &known_artist_tokens,
                dur_secs,
            );
            if score > best_score {
                best_score = score;
                let song_dur_ms = if rec.duration > 10.0 {
                    Some((rec.duration * 1000.0).round() as i64)
                } else {
                    None
                };
                best_track = Some(if let Some(synced) = synced_lines {
                    LyricsTrack {
                        track_key: track_key.clone(),
                        synced,
                        plain: Vec::new(),
                        status: "LRCLIB Synced".into(),
                        song_duration_ms: song_dur_ms,
                    }
                } else {
                    LyricsTrack {
                        track_key: track_key.clone(),
                        synced: Vec::new(),
                        plain: plain_lines.unwrap_or_default(),
                        status: "Plain lyrics".into(),
                        song_duration_ms: song_dur_ms,
                    }
                });
            }
        }

        if best_score >= 95 {
            break;
        }
    }

    if let Some(track) = best_track {
        if best_score >= 30 {
            return track;
        }
    }

    // ── Engine 3: YouTube Music Plain Lyrics Fallback ──
    if let Some(plain) = ytm_plain_fallback {
        return plain;
    }

    LyricsTrack {
        track_key,
        status: if any_network_ok {
            "No lyrics for this track".into()
        } else {
            "Lyrics offline".into()
        },
        ..Default::default()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// YouTube Music InnerTube Official Timed Lyrics Engine (Zero API Key)
// ─────────────────────────────────────────────────────────────────────────────

enum YtmOutcome {
    Synced(LyricsTrack),
    Plain(LyricsTrack),
    NotFound,
    NetworkError,
}

#[derive(Debug, Clone)]
struct YtmSongCandidate {
    video_id: String,
    title: String,
    artist: String,
    duration_secs: Option<f64>,
}

const YTM_SONGS_FILTER_PARAMS: &str = "EgWKAQIIAWoMEAMQBBAJEAoQBRAV";

fn build_ytm_search_strings(queries: &[SearchQuery]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for q in queries {
        let s = match q {
            SearchQuery::TrackArtist(t, a) => {
                if a.is_empty() { t.clone() } else { format!("{a} {t}") }
            }
            SearchQuery::FreeText(f) => f.clone(),
        };
        let key = s.to_ascii_lowercase();
        if !key.trim().is_empty() && seen.insert(key) {
            out.push(s);
        }
    }
    out
}

fn fetch_ytm_lyrics(
    track_key: &str,
    query: &str,
    gl: &str,
    ref_title_tokens: &HashSet<String>,
    ref_all_tokens: &HashSet<String>,
    known_artist_tokens: &HashSet<String>,
    dur_secs: Option<f64>,
) -> YtmOutcome {
    let search_body = json!({
        "query": query,
        "params": YTM_SONGS_FILTER_PARAMS,
        "context": {
            "client": {
                "clientName": "WEB_REMIX",
                "clientVersion": "1.20241106.01.00",
                "hl": "en",
                "gl": gl
            }
        }
    })
    .to_string();

    let Ok(resp) = http::post_json(
        "https://music.youtube.com/youtubei/v1/search?prettyPrint=false",
        &[("Origin", "https://music.youtube.com")],
        &search_body,
        6500,
    ) else {
        return YtmOutcome::NetworkError;
    };
    if resp.status != 200 {
        return YtmOutcome::NotFound;
    }
    let Ok(root) = serde_json::from_slice::<Value>(&resp.body) else {
        return YtmOutcome::NotFound;
    };

    let mut candidates = Vec::new();
    collect_ytm_song_candidates(&root, &mut candidates);
    if candidates.is_empty() {
        return YtmOutcome::NotFound;
    }

    // Rank candidates strictly by title + artist + duration match (never pick wrong songs!)
    let mut scored: Vec<(i32, YtmSongCandidate)> = candidates
        .into_iter()
        .map(|c| {
            let sc = score_candidate(
                &c.title,
                &c.artist,
                c.duration_secs,
                true,
                ref_title_tokens,
                ref_all_tokens,
                known_artist_tokens,
                dur_secs,
            );
            (sc, c)
        })
        .filter(|(sc, _)| *sc >= 40)
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));

    let mut plain_fallback: Option<LyricsTrack> = None;

    for (_, cand) in scored.into_iter().take(2) {
        let Some(browse_id) = fetch_ytm_lyrics_browse_id(&cand.video_id, gl) else {
            continue;
        };
        let Some((synced, plain)) = fetch_ytm_timed_lyrics_by_browse_id(&browse_id, gl) else {
            continue;
        };
        let song_dur_ms = cand.duration_secs.map(|s| (s * 1000.0).round() as i64);
        if synced.len() >= 3 {
            return YtmOutcome::Synced(LyricsTrack {
                track_key: track_key.to_string(),
                synced,
                plain: Vec::new(),
                status: "YouTube Music Synced".into(),
                song_duration_ms: song_dur_ms,
            });
        }
        if plain_fallback.is_none() && plain.len() >= 3 {
            plain_fallback = Some(LyricsTrack {
                track_key: track_key.to_string(),
                synced: Vec::new(),
                plain,
                status: "YouTube Music Lyrics".into(),
                song_duration_ms: song_dur_ms,
            });
        }
    }

    match plain_fallback {
        Some(t) => YtmOutcome::Plain(t),
        None => YtmOutcome::NotFound,
    }
}

fn fetch_ytm_lyrics_browse_id(video_id: &str, gl: &str) -> Option<String> {
    let body = json!({
        "videoId": video_id,
        "context": {
            "client": {
                "clientName": "WEB_REMIX",
                "clientVersion": "1.20241106.01.00",
                "hl": "en",
                "gl": gl
            }
        }
    })
    .to_string();

    let resp = http::post_json(
        "https://music.youtube.com/youtubei/v1/next?prettyPrint=false",
        &[("Origin", "https://music.youtube.com")],
        &body,
        6500,
    )
    .ok()?;
    if resp.status != 200 {
        return None;
    }
    let root: Value = serde_json::from_slice(&resp.body).ok()?;
    find_mplyt_browse_id(&root)
}

fn fetch_ytm_timed_lyrics_by_browse_id(browse_id: &str, gl: &str) -> Option<(Vec<LyricLine>, Vec<String>)> {
    let body = json!({
        "browseId": browse_id,
        "context": {
            "client": {
                "clientName": "ANDROID_MUSIC",
                "clientVersion": "7.21.50",
                "hl": "en",
                "gl": gl
            }
        }
    })
    .to_string();

    let resp = http::post_json(
        "https://music.youtube.com/youtubei/v1/browse?prettyPrint=false",
        &[],
        &body,
        6500,
    )
    .ok()?;
    if resp.status != 200 {
        return None;
    }
    let root: Value = serde_json::from_slice(&resp.body).ok()?;
    Some(parse_ytm_browse_lyrics(&root))
}

fn collect_ytm_song_candidates(v: &Value, out: &mut Vec<YtmSongCandidate>) {
    if out.len() >= 6 {
        return;
    }
    match v {
        Value::Object(map) => {
            if let Some(item) = map.get("musicResponsiveListItemRenderer") {
                if let Some(cand) = parse_ytm_list_item(item) {
                    if !out.iter().any(|e| e.video_id == cand.video_id) {
                        out.push(cand);
                    }
                }
                return;
            }
            for val in map.values() {
                collect_ytm_song_candidates(val, out);
                if out.len() >= 6 {
                    return;
                }
            }
        }
        Value::Array(arr) => {
            for val in arr {
                collect_ytm_song_candidates(val, out);
                if out.len() >= 6 {
                    return;
                }
            }
        }
        _ => {}
    }
}

fn parse_ytm_list_item(item: &Value) -> Option<YtmSongCandidate> {
    let video_id = find_first_string_key(item, "videoId")?;
    if video_id.len() != 11 {
        return None;
    }
    let flex = item.get("flexColumns")?.as_array()?;
    let col0_runs = flex
        .first()?
        .get("musicResponsiveListItemFlexColumnRenderer")?
        .get("text")?
        .get("runs")?
        .as_array()?;
    let title = col0_runs
        .iter()
        .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
        .collect::<Vec<_>>()
        .join("")
        .trim()
        .to_string();
    if title.is_empty() {
        return None;
    }

    let mut artist = String::new();
    let mut duration_secs: Option<f64> = None;
    if let Some(col1_runs) = flex
        .get(1)
        .and_then(|c| c.get("musicResponsiveListItemFlexColumnRenderer"))
        .and_then(|r| r.get("text"))
        .and_then(|t| t.get("runs"))
        .and_then(|a| a.as_array())
    {
        for r in col1_runs {
            let Some(txt) = r.get("text").and_then(|t| t.as_str()) else {
                continue;
            };
            let t = txt.trim();
            if t.is_empty() || t == "•" || t == "&" || t == "," || t.eq_ignore_ascii_case("song") {
                continue;
            }
            if let Some(secs) = parse_mm_ss(t) {
                duration_secs = Some(secs);
                continue;
            }
            // Prefer runs with MUSIC_PAGE_TYPE_ARTIST, or take first non-separator run as artist
            let is_artist_link = r
                .pointer("/navigationEndpoint/browseEndpoint/browseEndpointContextSupportedConfigs/browseEndpointContextMusicConfig/pageType")
                .and_then(|p| p.as_str())
                == Some("MUSIC_PAGE_TYPE_ARTIST");
            if is_artist_link {
                if !artist.is_empty() {
                    artist.push(' ');
                }
                artist.push_str(t);
            } else if artist.is_empty() {
                artist = t.to_string();
            }
        }
    }

    Some(YtmSongCandidate {
        video_id,
        title,
        artist,
        duration_secs,
    })
}

fn find_first_string_key(v: &Value, key: &str) -> Option<String> {
    match v {
        Value::Object(map) => {
            if let Some(Value::String(s)) = map.get(key) {
                return Some(s.clone());
            }
            for val in map.values() {
                if let Some(found) = find_first_string_key(val, key) {
                    return Some(found);
                }
            }
            None
        }
        Value::Array(arr) => {
            for val in arr {
                if let Some(found) = find_first_string_key(val, key) {
                    return Some(found);
                }
            }
            None
        }
        _ => None,
    }
}

fn find_mplyt_browse_id(v: &Value) -> Option<String> {
    match v {
        Value::Object(map) => {
            if let Some(Value::String(s)) = map.get("browseId") {
                if s.starts_with("MPLYt_") {
                    return Some(s.clone());
                }
            }
            for val in map.values() {
                if let Some(found) = find_mplyt_browse_id(val) {
                    return Some(found);
                }
            }
            None
        }
        Value::Array(arr) => {
            for val in arr {
                if let Some(found) = find_mplyt_browse_id(val) {
                    return Some(found);
                }
            }
            None
        }
        _ => None,
    }
}

pub fn parse_ytm_browse_lyrics(root: &Value) -> (Vec<LyricLine>, Vec<String>) {
    let mut synced = Vec::new();
    let mut plain = Vec::new();
    if let Some(arr) = find_array_key(root, "timedLyricsData") {
        for entry in arr {
            let raw_text = entry
                .get("lyricLine")
                .and_then(|t| t.as_str())
                .unwrap_or("");
            let cleaned = normalize_lyric_text(raw_text);
            if cleaned.is_empty() {
                continue;
            }
            let is_note_marker = cleaned == "♪" || cleaned == "♫" || cleaned == "♪ ♪";
            if let Some(cue) = entry.get("cueRange") {
                let start_ms = parse_json_i64(cue.get("startTimeMilliseconds"));
                let end_ms = parse_json_i64(cue.get("endTimeMilliseconds"));
                if let Some(st) = start_ms.filter(|&v| (0..86_400_000).contains(&v)) {
                    // Drop leading instrumental marker at t=0 so Xure shows the sleek animated `•••` intro preview!
                    if is_note_marker && synced.is_empty() {
                        continue;
                    }
                    let display = if is_note_marker { "♪  • • •".to_string() } else { cleaned };
                    synced.push(LyricLine {
                        time_ms: st,
                        end_ms: end_ms.filter(|&e| e > st && e <= 86_400_000),
                        text: display,
                    });
                    continue;
                }
            }
            if !is_note_marker {
                plain.push(cleaned);
            }
        }
    }
    synced.sort_by_key(|l| l.time_ms);
    (synced, plain)
}

fn find_array_key<'a>(v: &'a Value, key: &str) -> Option<&'a Vec<Value>> {
    match v {
        Value::Object(map) => {
            if let Some(Value::Array(arr)) = map.get(key) {
                return Some(arr);
            }
            for val in map.values() {
                if let Some(found) = find_array_key(val, key) {
                    return Some(found);
                }
            }
            None
        }
        Value::Array(arr) => {
            for val in arr {
                if let Some(found) = find_array_key(val, key) {
                    return Some(found);
                }
            }
            None
        }
        _ => None,
    }
}

fn parse_json_i64(v: Option<&Value>) -> Option<i64> {
    match v? {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

fn parse_mm_ss(s: &str) -> Option<f64> {
    let parts: Vec<&str> = s.trim().split(':').collect();
    match parts.as_slice() {
        [m, sec] => {
            let mins: u64 = m.parse().ok()?;
            let secs: u64 = sec.parse().ok()?;
            if mins < 10_000 && secs < 60 {
                let total = mins.checked_mul(60)?.checked_add(secs)?;
                Some(total as f64)
            } else {
                None
            }
        }
        [h, m, sec] => {
            let hrs: u64 = h.parse().ok()?;
            let mins: u64 = m.parse().ok()?;
            let secs: u64 = sec.parse().ok()?;
            if hrs < 1_000 && mins < 60 && secs < 60 {
                let total = hrs.checked_mul(3600)?.checked_add(mins * 60)?.checked_add(secs)?;
                Some(total as f64)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn normalize_lyric_text(raw: &str) -> String {
    // Normalize LyricFind thin/en/em/non-breaking spaces into crisp ASCII spaces
    let replaced: String = raw
        .chars()
        .map(|c| match c {
            '\u{00A0}' | '\u{2000}'..='\u{200A}' | '\u{202F}' | '\u{205F}' => ' ',
            _ => c,
        })
        .collect();
    replaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ─────────────────────────────────────────────────────────────────────────────
// Strict Candidate Scoring & Anti-False-Positive Guard
// ─────────────────────────────────────────────────────────────────────────────

fn build_expected_artist_tokens(queries: &[SearchQuery], channel_artist: &str) -> HashSet<String> {
    let mut set = HashSet::new();
    if !channel_artist.is_empty() && !is_generic_channel(channel_artist) {
        set.extend(normalized_word_set(channel_artist));
    }
    if let Some(SearchQuery::TrackArtist(_, a)) = queries.first() {
        if !a.is_empty() && !is_generic_channel(a) {
            set.extend(normalized_word_set(a));
        }
    }
    set
}

#[allow(clippy::too_many_arguments)]
fn score_candidate(
    cand_title: &str,
    cand_artist: &str,
    cand_dur_secs: Option<f64>,
    has_synced: bool,
    ref_title_tokens: &HashSet<String>,
    ref_all_tokens: &HashSet<String>,
    known_artist_tokens: &HashSet<String>,
    want_dur_secs: Option<f64>,
) -> i32 {
    let cand_title_tokens = normalized_word_set(cand_title);
    let cand_artist_tokens = normalized_word_set(cand_artist);
    let cand_all_tokens = normalized_word_set(&format!("{cand_title} {cand_artist}"));

    if cand_title_tokens.is_empty() {
        return -1000;
    }

    // 1. Title overlap is MANDATORY
    let title_overlap_strict = cand_title_tokens
        .iter()
        .filter(|w| ref_title_tokens.contains(*w) || ref_all_tokens.contains(*w))
        .count();
    if title_overlap_strict == 0 {
        return -1000;
    }
    let title_cov = title_overlap_strict as f32 / cand_title_tokens.len() as f32;

    // 2. Duration sanity gate: reject wrong covers / unrelated tracks differing by > 45s
    let mut dur_bonus = 0i32;
    let mut dur_tight = false;
    if let (Some(want), Some(got)) = (want_dur_secs, cand_dur_secs) {
        if got > 10.0 {
            let diff = (want - got).abs();
            if diff > 45.0 {
                return -1000;
            }
            if diff <= 5.0 {
                dur_bonus = 35;
                dur_tight = true;
            } else if diff <= 15.0 {
                dur_bonus = 24;
            } else if diff <= 30.0 {
                dur_bonus = 10;
            } else {
                dur_bonus = -5;
            }
        }
    }

    // 3. Artist validation gate: if real artist is known, NEVER accept an unrelated artist!
    let mut artist_bonus = 0i32;
    if !known_artist_tokens.is_empty() && !cand_artist_tokens.is_empty() {
        let art_overlap = cand_artist_tokens
            .iter()
            .filter(|w| known_artist_tokens.contains(*w) || ref_all_tokens.contains(*w))
            .count();
        if art_overlap > 0 {
            artist_bonus = 35;
        } else if title_cov >= 0.99 && dur_tight {
            // Exact title + exact duration within 5s (e.g., alias / producer channel)
            artist_bonus = 0;
        } else {
            // Blocks false positives like `Ibra - putih susu` matching `Risma Aw Aw - Susu Putih`!
            return -1000;
        }
    }

    let mut score = if has_synced { 45 } else { 20 };
    if !cand_all_tokens.is_empty() && !ref_all_tokens.is_empty() {
        let overlap = cand_all_tokens.iter().filter(|w| ref_all_tokens.contains(*w)).count();
        let coverage = overlap as f32 / cand_all_tokens.len() as f32;
        score += (coverage * 40.0).round() as i32;
    }
    score += (title_cov * 25.0).round() as i32;
    score += artist_bonus + dur_bonus;
    score
}

fn is_generic_channel(artist: &str) -> bool {
    let low = artist.to_ascii_lowercase();
    low.is_empty()
        || low.contains("lyrics")
        || low.contains("lirik")
        || low.contains("music")
        || low.contains("youtube")
        || low.contains("vevo")
        || low.contains("official")
        || low.contains("records")
        || low.contains("channel")
        || low.contains("tv")
}

fn clean_artist_token(raw: &str) -> String {
    let first = raw
        .split([',', '&', ';'])
        .next()
        .unwrap_or(raw)
        .split(" x ")
        .next()
        .unwrap_or(raw)
        .split(" X ")
        .next()
        .unwrap_or(raw);
    let mut s = first
        .split_whitespace()
        .filter(|w| !w.starts_with('@') && !w.starts_with('#'))
        .collect::<Vec<_>>()
        .join(" ");
    // Strip YouTube localized Topic channels (" - Topik", " - Topic", " - Tema", etc.) & labels
    for suffix in [
        " - topic",
        " - topik",
        " - tema",
        " - テーマ",
        " - 주제",
        " vevo",
        "vevo",
        " official",
        " music",
        " channel",
        " records",
    ] {
        if s.to_ascii_lowercase().ends_with(suffix) && s.len() > suffix.len() {
            let cut = s.len() - suffix.len();
            s = s[..cut].trim().to_string();
        }
    }
    s.trim_matches(|c| matches!(c, '"' | '\'' | '“' | '”' | ' ' | '-')).to_string()
}

fn split_two_parts(s: &str) -> Option<(&str, &str, bool)> {
    for sep in [" - ", " – ", " — ", " : ", " ~ ", " • ", " · "] {
        if let Some((a, b)) = s.split_once(sep) {
            return Some((a.trim(), b.trim(), false));
        }
    }
    let low = s.to_ascii_lowercase();
    if let Some(pos) = low.find(" by ") {
        let a = s[..pos].trim();
        let b = s[pos + 4..].trim();
        if !a.is_empty() && !b.is_empty() {
            return Some((a, b, true));
        }
    }
    None
}

fn extract_cjk_quoted(s: &str) -> Option<(String, String)> {
    for (open, close) in [('「', '」'), ('『', '』')] {
        if let Some(i) = s.find(open) {
            let rest = &s[i + open.len_utf8()..];
            if let Some(j) = rest.find(close) {
                let before = s[..i].trim().to_string();
                let inside = rest[..j].trim().to_string();
                return Some((before, inside));
            }
        }
    }
    None
}

fn strip_noise_segments(s: &str) -> String {
    let primary = s.split('|').next().unwrap_or(s);
    let primary = primary.split("//").next().unwrap_or(primary);

    let mut out = String::with_capacity(primary.len());
    let mut depth = 0i32;
    for c in primary.chars() {
        match c {
            '(' | '[' | '{' | '【' | '《' => depth += 1,
            ')' | ']' | '}' | '】' | '》' => {
                if depth > 0 {
                    depth -= 1;
                }
            }
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }

    let lower = out.to_ascii_lowercase();
    for feat in [" feat.", " feat ", " ft.", " ft ", " prod.", " prod "] {
        if let Some(pos) = lower.find(feat) {
            out.truncate(pos);
            break;
        }
    }

    out.split_whitespace()
        .filter(|w| !w.starts_with('@') && !w.starts_with('#'))
        .collect::<Vec<_>>()
        .join(" ")
}

fn strip_trailing_noise(s: &str) -> String {
    let mut cur = s
        .trim_matches(|c| matches!(c, '"' | '\'' | '“' | '”' | ' ' | '-' | ','))
        .to_string();
    let tails = [
        "official music video",
        "official lyric video",
        "official lyrics video",
        "official visualizer",
        "official video",
        "official audio",
        "official mv",
        "lyric video",
        "lyrics video",
        "music video",
        "visualizer",
        "lirik lagu",
        "lirik",
        "lyrics",
        "audio",
        "m/v",
        "mv",
        "hd",
        "4k",
        "hq",
    ];
    loop {
        let low = cur.to_ascii_lowercase();
        let mut trimmed = false;
        for t in tails {
            if low.ends_with(t) && cur.len() > t.len() {
                let cut = cur.len() - t.len();
                let boundary_ok = cur.is_char_boundary(cut)
                    && cur[..cut]
                        .chars()
                        .next_back()
                        .map(|c| c.is_whitespace() || matches!(c, '-' | '·' | ',' | '_' | '(' | '[' | '|'))
                        .unwrap_or(false);
                if !boundary_ok {
                    continue;
                }
                let before = cur[..cut].trim_end_matches(|c: char| c.is_whitespace() || c == '-' || c == '·' || c == ',');
                if !before.is_empty() {
                    cur = before.to_string();
                    trimmed = true;
                    break;
                }
            }
        }
        if !trimmed {
            break;
        }
    }
    cur
}

fn dedup_words(s: &str) -> String {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for w in s.split_whitespace() {
        let clean = w.trim_matches(|c: char| !c.is_alphanumeric());
        if clean.is_empty() {
            continue;
        }
        let low = clean.to_ascii_lowercase();
        if matches!(
            low.as_str(),
            "official" | "lyric" | "lyrics" | "video" | "music" | "audio" | "mv" | "lirik" | "hd" | "4k"
        ) {
            continue;
        }
        if seen.insert(low) {
            out.push(clean);
        }
    }
    out.join(" ")
}

fn normalized_word_set(s: &str) -> HashSet<String> {
    let mut set = HashSet::new();
    for raw in s.split(|c: char| !c.is_alphanumeric()) {
        let low = raw.to_ascii_lowercase();
        if low.len() >= 2
            && !matches!(
                low.as_str(),
                "official"
                    | "lyric"
                    | "lyrics"
                    | "video"
                    | "music"
                    | "audio"
                    | "mv"
                    | "lirik"
                    | "topic"
                    | "topik"
                    | "tema"
                    | "vevo"
                    | "prod"
                    | "feat"
                    | "ft"
                    | "hd"
                    | "4k"
            )
        {
            set.insert(low);
        }
    }
    set
}

pub fn parse_lrc(raw: &str) -> Vec<LyricLine> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let mut rest = line.trim();
        let mut times = Vec::new();
        while rest.starts_with('[') {
            if let Some(end) = rest.find(']') {
                let tag = &rest[1..end];
                if let Some(ms) = parse_lrc_timestamp(tag) {
                    times.push(ms);
                    rest = rest[end + 1..].trim_start();
                } else if !times.is_empty() {
                    // Preserve bracketed lyric text like `[Chorus]` or `[Hey!]` after valid timestamps
                    break;
                } else {
                    rest = rest[end + 1..].trim_start();
                }
            } else {
                break;
            }
        }
        let text = normalize_lyric_text(rest);
        if !text.is_empty() && !times.is_empty() {
            for t in times {
                out.push(LyricLine {
                    time_ms: t,
                    end_ms: None,
                    text: text.clone(),
                });
            }
        }
    }
    out.sort_by_key(|l| l.time_ms);
    out
}

fn parse_lrc_timestamp(tag: &str) -> Option<i64> {
    let (mm_s, sec_s) = tag.split_once(':')?;
    let mins: i64 = mm_s.trim().parse().ok()?;
    let (ss_s, frac_s) = match sec_s.split_once('.') {
        Some((s, f)) => (s, f),
        None => (sec_s, "0"),
    };
    let secs: i64 = ss_s.trim().parse().ok()?;
    if !(0..10_000).contains(&mins) || !(0..60).contains(&secs) {
        return None;
    }
    let frac_digits: String = frac_s.chars().take_while(|c| c.is_ascii_digit()).take(3).collect();
    let frac: i64 = match frac_digits.len() {
        0 => 0,
        1 => frac_digits.parse::<i64>().ok()? * 100,
        2 => frac_digits.parse::<i64>().ok()? * 10,
        _ => frac_digits.parse::<i64>().ok()?,
    };
    mins.checked_mul(60_000)?
        .checked_add(secs.checked_mul(1000)?)?
        .checked_add(frac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_synced_lrc_lines() {
        let sample = "[00:12.34] We fold the summer light\n[00:16.50] Into paper birds tonight\n";
        let lines = parse_lrc(sample);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].time_ms, 12_340);
        assert_eq!(lines[1].time_ms, 16_500);
        let track = LyricsTrack {
            track_key: "k".into(),
            synced: lines,
            plain: vec![],
            status: "ok".into(),
            song_duration_ms: Some(180_000),
        };
        let w = track.window_karaoke(14_000, 180_000);
        assert_eq!(w.prev, "");
        assert_eq!(w.cur, "We fold the summer light");
        assert_eq!(w.next, "Into paper birds tonight");
        assert_eq!(w.next2, "");
        assert!(w.line_progress > 0.3 && w.line_progress < 0.7);
        assert!(!w.in_intro);

        let intro = track.window_karaoke(2_000, 180_000);
        assert!(intro.in_intro);
        assert_eq!(intro.next, "We fold the summer light");
    }

    #[test]
    fn parses_youtube_music_timed_lyrics_with_exact_end_ms() {
        let sample: Value = serde_json::json!({
            "contents": {
                "timedLyricsRenderer": {
                    "timedLyricsData": [
                        { "lyricLine": "♪", "cueRange": { "startTimeMilliseconds": "0", "endTimeMilliseconds": "8380" } },
                        { "lyricLine": "Kapan kita\u{2005}ketemu lagi", "cueRange": { "startTimeMilliseconds": "8380", "endTimeMilliseconds": "13070" } },
                        { "lyricLine": "Kapan kamu ada waktu lagi", "cueRange": { "startTimeMilliseconds": "13070", "endTimeMilliseconds": "18050" } }
                    ]
                }
            }
        });
        let (synced, plain) = parse_ytm_browse_lyrics(&sample);
        assert!(plain.is_empty());
        assert_eq!(synced.len(), 2);
        assert_eq!(synced[0].time_ms, 8_380);
        assert_eq!(synced[0].end_ms, Some(13_070));
        assert_eq!(synced[0].text, "Kapan kita ketemu lagi");

        let track = LyricsTrack {
            track_key: "ibra".into(),
            synced,
            plain: vec![],
            status: "YouTube Music Synced".into(),
            song_duration_ms: Some(209_000),
        };
        // Leading ♪ stripped -> smooth intro preview during 0..8.38s
        assert!(track.window_karaoke(4_000, 209_000).in_intro);
        // Halfway through 8380..13070ms
        let mid = track.window_karaoke(10_725, 209_000);
        assert_eq!(mid.cur, "Kapan kita ketemu lagi");
        assert!((mid.line_progress - 0.5).abs() < 0.05);
    }

    #[test]
    fn strips_indonesian_topik_and_rejects_wrong_artist_or_duration() {
        let q = build_search_queries("putih susu", "Ibra - Topik");
        assert_eq!(q[0], SearchQuery::TrackArtist("putih susu".into(), "Ibra".into()));

        let ref_title = normalized_word_set("putih susu");
        let ref_all = normalized_word_set("putih susu Ibra");
        let known_artist = build_expected_artist_tokens(&q, &clean_artist_token("Ibra - Topik"));

        // Must REJECT wrong dangdut track ("Risma Aw Aw - Susu Putih", 351s vs 209s)
        let wrong_score = score_candidate(
            "Susu Putih",
            "Risma Aw Aw",
            Some(351.0),
            true,
            &ref_title,
            &ref_all,
            &known_artist,
            Some(209.0),
        );
        assert!(wrong_score < 0, "wrong song must be rejected, got {wrong_score}");

        // Must ACCEPT real song ("Ibra - putih susu", 209s)
        let right_score = score_candidate(
            "putih susu",
            "Ibra",
            Some(209.0),
            true,
            &ref_title,
            &ref_all,
            &known_artist,
            Some(209.0),
        );
        assert!(right_score >= 100, "real song must score high, got {right_score}");
    }

    #[test]
    fn builds_flexible_queries_for_any_title_format() {
        let q1 = build_search_queries("dia - ga peka (official photoshop lyric video)", "dia");
        assert_eq!(q1[0], SearchQuery::TrackArtist("ga peka".into(), "dia".into()));

        let q2 = build_search_queries("Last Call (Ewh) - INDAHKUS, @kenz.profile (Official Lyric Video)", "INDAHKUS");
        assert_eq!(q2[0], SearchQuery::TrackArtist("Last Call".into(), "INDAHKUS".into()));

        let q3 = build_search_queries("Hindia - Evaluasi | Official Music Video", "Lirik Lagu ID");
        assert_eq!(q3[0], SearchQuery::TrackArtist("Evaluasi".into(), "Hindia".into()));

        let q4 = build_search_queries("Midnight City (Official Video)", "M83 - Topic");
        assert_eq!(q4[0], SearchQuery::TrackArtist("Midnight City".into(), "M83".into()));

        let q5 = build_search_queries("Multo by Cup of Joe (Official Lyric Video)", "Cup of Joe");
        assert_eq!(q5[0], SearchQuery::TrackArtist("Multo".into(), "Cup of Joe".into()));

        let q6 = build_search_queries("【MV】YOASOBI「アイドル」Official Music Video", "Ayase / YOASOBI");
        assert_eq!(q6[0], SearchQuery::TrackArtist("アイドル".into(), "YOASOBI".into()));

        let q7 = build_search_queries("Bentar Lagi Sayang - INDAHKUS", "Indie Indo");
        assert!(q7.contains(&SearchQuery::TrackArtist("Bentar Lagi Sayang".into(), "INDAHKUS".into())));
    }

    #[test]
    fn malformed_utf8_lrc_timestamps_never_panic() {
        let evil = "[00:12.ééé] Unicode frac\n[00:14.5] Normal line\n[99:xx] Bad\n";
        let lines = parse_lrc(evil);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].time_ms, 12_000);
        assert_eq!(lines[1].time_ms, 14_500);
    }

    #[test]
    #[ignore]
    fn live_youtube_music_lyrics_fetch_smoke() {
        let cases = [
            ("putih susu", "Ibra - Topik", 209_000, "Kapan kita ketemu lagi"),
            ("INDAHKUS - bentar lagi sayang [prod. dia] (Official Music Video)", "INDAHKUS", 206_000, "Bilang cuma temen"),
            ("dia - ga peka (official photoshop lyric video)", "dia", 228_000, "Satu tahun begini aja"),
            ("Last Call (Ewh) - INDAHKUS, @kenz.profile (Official Lyric Video)", "INDAHKUS", 190_000, "Ya-ya-ya"),
        ];
        for (title, artist, dur, expected_substr) in cases {
            let track = fetch_lyrics(format!("{artist}||{title}"), title, artist, dur, true);
            println!(
                "LIVE [{} | {}] => status={} synced={} song_dur={:?} first={:?}",
                title,
                artist,
                track.status,
                track.synced.len(),
                track.song_duration_ms,
                track.synced.first().map(|l| (l.time_ms, l.end_ms, l.text.as_str()))
            );
            assert!(track.is_synced(), "expected synced lyrics for {title}, got {}", track.status);
            let joined: String = track.synced.iter().take(5).map(|l| l.text.as_str()).collect::<Vec<_>>().join(" | ");
            assert!(
                joined.to_ascii_lowercase().contains(&expected_substr.to_ascii_lowercase()),
                "expected '{expected_substr}' in '{joined}'"
            );
        }
    }
}
