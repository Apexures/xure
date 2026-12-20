use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct DownloadItem {
    pub name: String,
    pub path: String,
    pub bytes: u64,
    pub rate_bps: u64,
}

/// `#26` Lightweight Downloads folder watcher for active `.crdownload` / `.part` / `.tmp` files.
pub struct DownloadWatcher {
    sizes: HashMap<String, (u64, Instant)>,
}

impl DownloadWatcher {
    pub fn new() -> Self {
        Self {
            sizes: HashMap::new(),
        }
    }

    pub fn downloads_dir() -> Option<PathBuf> {
        std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("Downloads"))
    }

    pub fn poll(&mut self, enabled: bool, min_kb: u64) -> Option<DownloadItem> {
        if !enabled {
            self.sizes.clear();
            return None;
        }
        let dir = Self::downloads_dir()?;
        let rd = std::fs::read_dir(&dir).ok()?;
        let min_bytes = min_kb.max(64) * 1024;
        let now = Instant::now();
        let mut best: Option<DownloadItem> = None;
        let mut seen = Vec::new();

        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
            if !matches!(ext.as_str(), "crdownload" | "part" | "tmp" | "opdownload") {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            let len = meta.len();
            if len < min_bytes {
                continue;
            }
            let key = path.to_string_lossy().into_owned();
            let rate = if let Some((prev_len, prev_t)) = self.sizes.get(&key) {
                let dt = now.duration_since(*prev_t).as_secs_f32().max(0.2);
                ((len.saturating_sub(*prev_len)) as f32 / dt) as u64
            } else {
                0
            };
            self.sizes.insert(key.clone(), (len, now));
            seen.push(key.clone());

            let clean_name = clean_temp_name(&path);
            let cand = DownloadItem {
                name: clean_name,
                path: key,
                bytes: len,
                rate_bps: rate,
            };
            if best.as_ref().map(|b| cand.bytes > b.bytes).unwrap_or(true) {
                best = Some(cand);
            }
        }
        self.sizes.retain(|k, _| seen.contains(k));
        best
    }
}

fn clean_temp_name(path: &Path) -> String {
    let raw = path.file_name().and_then(|s| s.to_str()).unwrap_or("download");
    raw.trim_end_matches(".crdownload")
        .trim_end_matches(".part")
        .trim_end_matches(".tmp")
        .trim_end_matches(".opdownload")
        .to_string()
}
