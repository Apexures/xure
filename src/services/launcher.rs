use std::path::Path;

#[derive(Debug, Clone)]
pub struct LaunchEntry {
    pub name: String,
    pub target: String,
    pub is_command: bool,
}

/// Scans Windows Start Menu shortcuts + built-in power tools for instant Mini Spotlight launching.
pub fn index_installed_apps() -> Vec<LaunchEntry> {
    let mut list = vec![
        LaunchEntry { name: "File Explorer".into(), target: "explorer.exe".into(), is_command: false },
        LaunchEntry { name: "Windows Settings".into(), target: "ms-settings:".into(), is_command: false },
        LaunchEntry { name: "Task Manager".into(), target: "taskmgr.exe".into(), is_command: false },
        LaunchEntry { name: "PowerShell".into(), target: "powershell.exe".into(), is_command: false },
        LaunchEntry { name: "Command Prompt (CMD)".into(), target: "cmd.exe".into(), is_command: false },
        LaunchEntry { name: "Calculator".into(), target: "calc.exe".into(), is_command: false },
        LaunchEntry { name: "Notepad".into(), target: "notepad.exe".into(), is_command: false },
        LaunchEntry { name: "Paint".into(), target: "mspaint.exe".into(), is_command: false },
    ];

    let mut dirs = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        dirs.push(format!("{pd}\\Microsoft\\Windows\\Start Menu\\Programs"));
    }
    if let Ok(ad) = std::env::var("APPDATA") {
        dirs.push(format!("{ad}\\Microsoft\\Windows\\Start Menu\\Programs"));
    }

    for d in dirs {
        scan_lnk_dir(Path::new(&d), 0, &mut list);
    }

    // Deduplicate case-insensitively
    let mut seen = std::collections::HashSet::new();
    list.retain(|e| seen.insert(e.name.to_ascii_lowercase()));
    list.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    list
}

fn scan_lnk_dir(dir: &Path, depth: usize, out: &mut Vec<LaunchEntry>) {
    if depth > 3 || out.len() > 260 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_lnk_dir(&path, depth + 1, out);
        } else if path
            .extension()
            .and_then(|s| s.to_str())
            .map(|e| e.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false)
        {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                let low = stem.to_ascii_lowercase();
                if low.contains("uninstall") || low.contains("readme") || low.contains("help") {
                    continue;
                }
                out.push(LaunchEntry {
                    name: stem.to_string(),
                    target: path.to_string_lossy().into_owned(),
                    is_command: false,
                });
            }
        }
    }
}

/// Built-in Xure instant chevron commands (`> awake`, `> obsidian`, `> ocr`, etc.).
pub fn builtin_commands(id: bool) -> Vec<LaunchEntry> {
    if id {
        vec![
            LaunchEntry { name: "> awake  —  Aktif / Matikan Anti-Tidur".into(), target: ">awake".into(), is_command: true },
            LaunchEntry { name: "> island  —  Siluet Floating Island".into(), target: ">island".into(), is_command: true },
            LaunchEntry { name: "> notch  —  Siluet Notch Klasik".into(), target: ">notch".into(), is_command: true },
            LaunchEntry { name: "> cyber  —  Siluet Cyber HUD".into(), target: ">cyber".into(), is_command: true },
            LaunchEntry { name: "> edge  —  Siluet Tepi Laser".into(), target: ">edge".into(), is_command: true },
            LaunchEntry { name: "> stealth  —  Siluet Garis Tipis".into(), target: ">stealth".into(), is_command: true },
            LaunchEntry { name: "> dotmatrix  —  Siluet Dot Matrix".into(), target: ">dotmatrix".into(), is_command: true },
            LaunchEntry { name: "> cassette  —  Siluet Bingkai Kaset".into(), target: ">cassette".into(), is_command: true },
            LaunchEntry { name: "> crt  —  Tema CRT Green Phosphor".into(), target: ">crt".into(), is_command: true },
            LaunchEntry { name: "> paper  —  Tema Matte Paper".into(), target: ">paper".into(), is_command: true },
            LaunchEntry { name: "> nothing  —  Tema Nothing Mono".into(), target: ">nothing".into(), is_command: true },
            LaunchEntry { name: "> liquid  —  Tema Liquid Glass".into(), target: ">liquid".into(), is_command: true },
            LaunchEntry { name: "> obsidian  —  Tema Obsidian Gelap".into(), target: ">obsidian".into(), is_command: true },
            LaunchEntry { name: "> nord  —  Tema Midnight Nord".into(), target: ">nord".into(), is_command: true },
            LaunchEntry { name: "> mocha  —  Tema Catppuccin Mocha".into(), target: ">mocha".into(), is_command: true },
            LaunchEntry { name: "> titanium  —  Tema Warm Titanium".into(), target: ">titanium".into(), is_command: true },
            LaunchEntry { name: "> neon  —  Tema Cyber Neon".into(), target: ">neon".into(), is_command: true },
            LaunchEntry { name: "> light  —  Tema Kaca Terang".into(), target: ">light".into(), is_command: true },
            LaunchEntry { name: "> ocr  —  Smart OCR Offline".into(), target: ">ocr".into(), is_command: true },
            LaunchEntry { name: "> snip  —  Tangkapan Layar".into(), target: ">snip".into(), is_command: true },
            LaunchEntry { name: "> color  —  Ambil Warna (Loupe)".into(), target: ">color".into(), is_command: true },
            LaunchEntry { name: "> mirror  —  Cermin Webcam Cepat".into(), target: ">mirror".into(), is_command: true },
            LaunchEntry { name: "> prompter  —  Buka / Tutup Teleprompter".into(), target: ">prompter".into(), is_command: true },
            LaunchEntry { name: "> win  —  Pindah Jendela Aktif (Ketik Filter)".into(), target: ">win".into(), is_command: true },
            LaunchEntry { name: "> eyebreak  —  Mulai Istirahat Mata 20-20-20".into(), target: ">eyebreak".into(), is_command: true },
            LaunchEntry { name: "> privacy  —  Mode Privasi / Boss-Key".into(), target: ">privacy".into(), is_command: true },
            LaunchEntry { name: "> profile cinematic  —  Profil Sinematik".into(), target: ">profile cinematic".into(), is_command: true },
            LaunchEntry { name: "> profile performance  —  Profil Hemat Daya".into(), target: ">profile performance".into(), is_command: true },
            LaunchEntry { name: "> profile balanced  —  Profil Seimbang".into(), target: ">profile balanced".into(), is_command: true },
            LaunchEntry { name: "> profile minimal  —  Profil Minimalis".into(), target: ">profile minimal".into(), is_command: true },
            LaunchEntry { name: "> profile gaming  —  Profil Gaming".into(), target: ">profile gaming".into(), is_command: true },
            LaunchEntry { name: "> profile stream  —  Profil Stream".into(), target: ">profile stream".into(), is_command: true },
            LaunchEntry { name: "> settings  —  Buka Pengaturan Xure".into(), target: ">settings".into(), is_command: true },
            LaunchEntry { name: "> lock  —  Kunci PC".into(), target: ">lock".into(), is_command: true },
            LaunchEntry { name: "> sleep  —  Tidurkan PC".into(), target: ">sleep".into(), is_command: true },
        ]
    } else {
        vec![
            LaunchEntry { name: "> awake  —  Toggle Keep Awake".into(), target: ">awake".into(), is_command: true },
            LaunchEntry { name: "> island  —  Floating Island Silhouette".into(), target: ">island".into(), is_command: true },
            LaunchEntry { name: "> notch  —  Classic Notch Silhouette".into(), target: ">notch".into(), is_command: true },
            LaunchEntry { name: "> cyber  —  Cyber HUD Silhouette".into(), target: ">cyber".into(), is_command: true },
            LaunchEntry { name: "> edge  —  Minimal Edge Silhouette".into(), target: ">edge".into(), is_command: true },
            LaunchEntry { name: "> stealth  —  Stealth Hairline Silhouette".into(), target: ">stealth".into(), is_command: true },
            LaunchEntry { name: "> dotmatrix  —  Dot Matrix Silhouette".into(), target: ">dotmatrix".into(), is_command: true },
            LaunchEntry { name: "> cassette  —  Cassette Frame Silhouette".into(), target: ">cassette".into(), is_command: true },
            LaunchEntry { name: "> crt  —  CRT Green Phosphor Theme".into(), target: ">crt".into(), is_command: true },
            LaunchEntry { name: "> paper  —  Matte Paper Theme".into(), target: ">paper".into(), is_command: true },
            LaunchEntry { name: "> nothing  —  Nothing Mono Theme".into(), target: ">nothing".into(), is_command: true },
            LaunchEntry { name: "> liquid  —  Liquid Glass Theme".into(), target: ">liquid".into(), is_command: true },
            LaunchEntry { name: "> obsidian  —  Obsidian Dark Theme".into(), target: ">obsidian".into(), is_command: true },
            LaunchEntry { name: "> nord  —  Midnight Nord Theme".into(), target: ">nord".into(), is_command: true },
            LaunchEntry { name: "> mocha  —  Catppuccin Mocha Theme".into(), target: ">mocha".into(), is_command: true },
            LaunchEntry { name: "> titanium  —  Warm Titanium Theme".into(), target: ">titanium".into(), is_command: true },
            LaunchEntry { name: "> neon  —  Cyber Neon Theme".into(), target: ">neon".into(), is_command: true },
            LaunchEntry { name: "> light  —  Crystal Light Theme".into(), target: ">light".into(), is_command: true },
            LaunchEntry { name: "> ocr  —  Launch Smart OCR".into(), target: ">ocr".into(), is_command: true },
            LaunchEntry { name: "> snip  —  Launch Screen Snip".into(), target: ">snip".into(), is_command: true },
            LaunchEntry { name: "> color  —  Launch Color Picker".into(), target: ">color".into(), is_command: true },
            LaunchEntry { name: "> mirror  —  Quick Webcam Mirror".into(), target: ">mirror".into(), is_command: true },
            LaunchEntry { name: "> prompter  —  Toggle Notch Teleprompter".into(), target: ">prompter".into(), is_command: true },
            LaunchEntry { name: "> win  —  Window Switcher (Type to Filter)".into(), target: ">win".into(), is_command: true },
            LaunchEntry { name: "> eyebreak  —  Start 20-20-20 Eye Break".into(), target: ">eyebreak".into(), is_command: true },
            LaunchEntry { name: "> privacy  —  Toggle Boss-Key Privacy Mask".into(), target: ">privacy".into(), is_command: true },
            LaunchEntry { name: "> profile cinematic  —  Cinematic Profile".into(), target: ">profile cinematic".into(), is_command: true },
            LaunchEntry { name: "> profile performance  —  Performance Profile".into(), target: ">profile performance".into(), is_command: true },
            LaunchEntry { name: "> profile balanced  —  Balanced Profile".into(), target: ">profile balanced".into(), is_command: true },
            LaunchEntry { name: "> profile minimal  —  Minimal Profile".into(), target: ">profile minimal".into(), is_command: true },
            LaunchEntry { name: "> profile gaming  —  Gaming Profile".into(), target: ">profile gaming".into(), is_command: true },
            LaunchEntry { name: "> profile stream  —  Stream Profile".into(), target: ">profile stream".into(), is_command: true },
            LaunchEntry { name: "> settings  —  Open Xure Settings".into(), target: ">settings".into(), is_command: true },
            LaunchEntry { name: "> lock  —  Lock PC".into(), target: ">lock".into(), is_command: true },
            LaunchEntry { name: "> sleep  —  Sleep PC".into(), target: ">sleep".into(), is_command: true },
        ]
    }
}

/// Fuzzy-matches user query against `>` commands and indexed installed Windows apps.
/// Strict word-start matching prevents normal AI questions from ever being hijacked.
pub fn search_spotlight(query: &str, apps: &[LaunchEntry], id: bool) -> Vec<LaunchEntry> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let low = q.to_ascii_lowercase();
    if low.starts_with('>') || low.starts_with('/') {
        let key = low.trim_start_matches(['>', '/', ' ']);
        let mut cmds: Vec<LaunchEntry> = builtin_commands(id)
            .into_iter()
            .filter(|c| key.is_empty() || c.name.to_ascii_lowercase().contains(key) || c.target.contains(key))
            .take(4)
            .collect();
        if cmds.is_empty() && !key.is_empty() {
            for app in apps {
                if app.name.to_ascii_lowercase().contains(key) {
                    cmds.push(app.clone());
                    if cmds.len() >= 4 {
                        break;
                    }
                }
            }
        }
        return cmds;
    }
    // Skip short 1-char typing, multi-word AI sentences, math expressions, or currency queries
    let word_count = low.split_whitespace().count();
    if low.len() < 2
        || word_count > 2
        || q.len() > 24
        || q.contains('?')
        || q.ends_with('=')
        || q.chars().any(|c| "+*/^".contains(c))
    {
        return Vec::new();
    }
    let mut exact_prefix = Vec::new();
    let mut word_prefix = Vec::new();
    for app in apps {
        let al = app.name.to_ascii_lowercase();
        if al.starts_with(&low) {
            exact_prefix.push(app.clone());
        } else if al.split_whitespace().any(|w| w.starts_with(&low)) {
            word_prefix.push(app.clone());
        }
    }
    exact_prefix.extend(word_prefix);
    exact_prefix.truncate(4);
    exact_prefix
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spotlight_matches_commands_and_apps() {
        let apps = vec![
            LaunchEntry { name: "Visual Studio Code".into(), target: "code.lnk".into(), is_command: false },
            LaunchEntry { name: "Google Chrome".into(), target: "chrome.lnk".into(), is_command: false },
        ];
        let res = search_spotlight("chrome", &apps, true);
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].name, "Google Chrome");

        let cmds = search_spotlight("> awake", &apps, true);
        assert_eq!(cmds.len(), 1);
        assert_eq!(cmds[0].target, ">awake");
    }
}
