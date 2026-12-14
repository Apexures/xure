use serde::{Deserialize, Serialize};
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use windows::core::PCWSTR;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ, REG_VALUE_TYPE,
};

use crate::services::prayer::PrayerMethod;
use crate::theme::{AccentColor, BotColor, BotEyeStyle, NotchStyle, ThemeMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    En,
    Id,
}

impl Default for Language {
    fn default() -> Self {
        Self::Id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpenMode {
    Hover,
    Click,
}

impl Default for OpenMode {
    fn default() -> Self {
        Self::Hover
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotchSize {
    Small,
    Medium,
    Large,
}

impl Default for NotchSize {
    fn default() -> Self {
        Self::Medium
    }
}

impl NotchSize {
    pub fn collapsed_height(self) -> f32 {
        match self {
            Self::Small => 28.0,
            Self::Medium => 36.0,
            Self::Large => 44.0,
        }
    }

    pub fn width_scale(self) -> f32 {
        match self {
            Self::Small => 0.88,
            Self::Medium => 1.0,
            Self::Large => 1.12,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotchPosition {
    Left,
    Center,
    Right,
}

impl Default for NotchPosition {
    fn default() -> Self {
        Self::Center
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CityLocation {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub tz_offset_hours: f64,
}

impl Default for CityLocation {
    fn default() -> Self {
        Self {
            name: "Jakarta".to_string(),
            lat: -6.2088,
            lon: 106.8456,
            tz_offset_hours: 7.0,
        }
    }
}

pub fn preset_cities() -> Vec<CityLocation> {
    vec![
        CityLocation { name: "Jakarta".into(), lat: -6.2088, lon: 106.8456, tz_offset_hours: 7.0 },
        CityLocation { name: "Bandung".into(), lat: -6.9175, lon: 107.6191, tz_offset_hours: 7.0 },
        CityLocation { name: "Surabaya".into(), lat: -7.2575, lon: 112.7521, tz_offset_hours: 7.0 },
        CityLocation { name: "Yogyakarta".into(), lat: -7.7956, lon: 110.3695, tz_offset_hours: 7.0 },
        CityLocation { name: "Semarang".into(), lat: -6.9667, lon: 110.4167, tz_offset_hours: 7.0 },
        CityLocation { name: "Malang".into(), lat: -7.9666, lon: 112.6326, tz_offset_hours: 7.0 },
        CityLocation { name: "Medan".into(), lat: 3.5952, lon: 98.6722, tz_offset_hours: 7.0 },
        CityLocation { name: "Palembang".into(), lat: -2.9761, lon: 104.7754, tz_offset_hours: 7.0 },
        CityLocation { name: "Batam".into(), lat: 1.0456, lon: 104.0305, tz_offset_hours: 7.0 },
        CityLocation { name: "Balikpapan".into(), lat: -1.2379, lon: 116.8529, tz_offset_hours: 8.0 },
        CityLocation { name: "Makassar".into(), lat: -5.1477, lon: 119.4327, tz_offset_hours: 8.0 },
        CityLocation { name: "Bali".into(), lat: -8.6705, lon: 115.2126, tz_offset_hours: 8.0 },
        CityLocation { name: "Singapore".into(), lat: 1.3521, lon: 103.8198, tz_offset_hours: 8.0 },
        CityLocation { name: "Kuala Lumpur".into(), lat: 3.1390, lon: 101.6869, tz_offset_hours: 8.0 },
        CityLocation { name: "Makkah".into(), lat: 21.3891, lon: 39.8579, tz_offset_hours: 3.0 },
        CityLocation { name: "Tokyo".into(), lat: 35.6762, lon: 139.6503, tz_offset_hours: 9.0 },
        CityLocation { name: "London".into(), lat: 51.5074, lon: -0.1278, tz_offset_hours: 0.0 },
        CityLocation { name: "New York".into(), lat: 40.7128, lon: -74.0060, tz_offset_hours: -5.0 },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoItem {
    pub id: u64,
    pub title: String,
    pub time_slot: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShelfFile {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CountdownEvent {
    pub title: String,
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldClockCity {
    pub name: String,
    pub tz_offset_hours: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct XureConfig {
    pub theme: ThemeMode,
    pub notch_style: NotchStyle,
    pub split_island: bool,
    pub adaptive_morph: bool,
    pub iridescent_rim: bool,
    pub bot_accessories: bool,
    pub accent: AccentColor,
    pub bot_color: BotColor,
    pub bot_eye_style: BotEyeStyle,
    pub vinyl_mode: bool,
    pub auto_lyrics: bool,
    pub notch_size: NotchSize,
    pub notch_position: NotchPosition,
    pub auto_hide_strip: bool,
    pub language: Language,
    pub open_mode: OpenMode,
    pub fullscreen_auto_hide: bool,
    pub follow_active_monitor: bool,
    pub idle_eyes: bool,
    pub prayer_method: PrayerMethod,
    pub prayer_sound: bool,
    pub city: CityLocation,
    pub pomodoro_focus_min: u32,
    pub pomodoro_short_break_min: u32,
    pub pomodoro_long_break_min: u32,
    pub translate_target_lang: String,
    pub currency_from: String,
    pub currency_to: String,
    pub currency_amount: f64,
    pub start_with_windows: bool,
    pub widget_page: usize,
}

impl Default for XureConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::FrostedGlass,
            notch_style: NotchStyle::Notch,
            split_island: true,
            adaptive_morph: true,
            iridescent_rim: true,
            bot_accessories: true,
            accent: AccentColor::Blue,
            bot_color: BotColor::Emerald,
            bot_eye_style: BotEyeStyle::Pill,
            vinyl_mode: true,
            auto_lyrics: true,
            notch_size: NotchSize::Medium,
            notch_position: NotchPosition::Center,
            auto_hide_strip: false,
            language: Language::Id,
            open_mode: OpenMode::Hover,
            fullscreen_auto_hide: true,
            follow_active_monitor: true,
            idle_eyes: true,
            prayer_method: PrayerMethod::Kemenag,
            prayer_sound: true,
            city: CityLocation::default(),
            pomodoro_focus_min: 25,
            pomodoro_short_break_min: 5,
            pomodoro_long_break_min: 15,
            translate_target_lang: "English".to_string(),
            currency_from: "USD".to_string(),
            currency_to: "IDR".to_string(),
            currency_amount: 100.0,
            start_with_windows: false,
            widget_page: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct XureData {
    pub todos: Vec<TodoItem>,
    pub next_todo_id: u64,
    pub focus_minutes_today: u32,
    pub focus_sessions_today: u32,
    pub focus_date: String,
    pub water_glasses_today: u32,
    pub shelf_files: Vec<ShelfFile>,
    pub countdown: CountdownEvent,
    pub calendar_events: Vec<CountdownEvent>,
    pub world_clocks: Vec<WorldClockCity>,
    pub recent_colors: Vec<String>,
    pub quick_note: String,
}

impl Default for XureData {
    fn default() -> Self {
        Self {
            todos: vec![
                TodoItem {
                    id: 1,
                    title: "Cek jadwal & prioritas hari ini".into(),
                    time_slot: "09:00".into(),
                    done: false,
                },
                TodoItem {
                    id: 2,
                    title: "Sesi fokus mendalam 25 menit".into(),
                    time_slot: "10:30".into(),
                    done: false,
                },
                TodoItem {
                    id: 3,
                    title: "Tinjau catatan & target minggu ini".into(),
                    time_slot: "16:00".into(),
                    done: false,
                },
            ],
            next_todo_id: 4,
            focus_minutes_today: 0,
            focus_sessions_today: 0,
            focus_date: String::new(),
            water_glasses_today: 0,
            shelf_files: Vec::new(),
            countdown: {
                let next_year = crate::services::astro::LocalDateTime::now().year + 1;
                CountdownEvent {
                    title: format!("Tahun Baru {next_year}"),
                    year: next_year,
                    month: 1,
                    day: 1,
                }
            },
            calendar_events: Vec::new(),
            world_clocks: vec![
                WorldClockCity { name: "Tokyo".into(), tz_offset_hours: 9.0 },
                WorldClockCity { name: "London".into(), tz_offset_hours: 0.0 },
                WorldClockCity { name: "New York".into(), tz_offset_hours: -5.0 },
            ],
            recent_colors: Vec::new(),
            quick_note: String::new(),
        }
    }
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("Xure");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn screenshots_dir() -> PathBuf {
    let base = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(data_dir);
    let dir = base.join("Pictures").join("Xure");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn atomic_write_json(path: &PathBuf, json: &str) {
    use std::sync::atomic::{AtomicU64, Ordering};
    use windows::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };

    static TMP_SEQ: AtomicU64 = AtomicU64::new(1);
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("xure.json");
    let tmp = path.with_file_name(format!("{fname}.{}.{seq}.tmp", std::process::id()));
    if fs::write(&tmp, json).is_err() {
        return;
    }

    let w_src = wide(&tmp.to_string_lossy());
    let w_dst = wide(&path.to_string_lossy());
    let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;
    let mut moved = false;
    for attempt in 0..5 {
        let ok = unsafe { MoveFileExW(PCWSTR(w_src.as_ptr()), PCWSTR(w_dst.as_ptr()), flags).is_ok() };
        if ok {
            moved = true;
            break;
        }
        if attempt < 4 {
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
    }
    if !moved {
        let _ = fs::remove_file(&tmp);
    }
}

impl XureConfig {
    pub fn load() -> Self {
        let path = data_dir().join("config.json");
        let mut cfg = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .unwrap_or_default();
        if cfg.start_with_windows {
            if let Some(target) = read_autostart_target() {
                if !target.exists() {
                    let _ = set_autostart(true);
                }
            }
        }
        cfg.start_with_windows = is_autostart_enabled();
        cfg
    }

    pub fn save(&self) {
        let path = data_dir().join("config.json");
        if let Ok(json) = serde_json::to_string_pretty(self) {
            atomic_write_json(&path, &json);
        }
    }
}

impl XureData {
    pub fn load(today_key: &str) -> Self {
        let path = data_dir().join("data.json");
        let mut data = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .unwrap_or_default();
        if data.focus_date != today_key {
            data.focus_date = today_key.to_string();
            data.focus_minutes_today = 0;
            data.focus_sessions_today = 0;
            data.water_glasses_today = 0;
        }
        data
    }

    pub fn save(&self) {
        let path = data_dir().join("data.json");
        if let Ok(json) = serde_json::to_string_pretty(self) {
            atomic_write_json(&path, &json);
        }
    }
}

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "Xure";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn read_autostart_target() -> Option<PathBuf> {
    unsafe {
        let mut hkey = HKEY::default();
        let subkey = wide(RUN_KEY);
        if RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(subkey.as_ptr()), 0, KEY_READ, &mut hkey).is_err() {
            return None;
        }
        let val = wide(RUN_VALUE);
        let mut typ = REG_VALUE_TYPE::default();
        let mut len = 0u32;
        if RegQueryValueExW(
            hkey,
            PCWSTR(val.as_ptr()),
            None,
            Some(&mut typ),
            None,
            Some(&mut len),
        )
        .is_err()
            || len < 2
            || len > 32_768
        {
            let _ = RegCloseKey(hkey);
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        let ok = RegQueryValueExW(
            hkey,
            PCWSTR(val.as_ptr()),
            None,
            Some(&mut typ),
            Some(buf.as_mut_ptr()),
            Some(&mut len),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        if !ok || typ != REG_SZ {
            return None;
        }
        let u16s: Vec<u16> = buf[..len as usize]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|&w| w != 0)
            .collect();
        let raw = String::from_utf16_lossy(&u16s);
        let trimmed = raw.trim();
        let path_str = if let Some(rest) = trimmed.strip_prefix('"') {
            rest.split('"').next().unwrap_or("")
        } else {
            trimmed.split_whitespace().next().unwrap_or("")
        };
        if path_str.is_empty() {
            None
        } else {
            Some(PathBuf::from(path_str))
        }
    }
}

pub fn is_autostart_enabled() -> bool {
    read_autostart_target().is_some_and(|p| p.exists())
}

pub fn set_autostart(enable: bool) -> bool {
    unsafe {
        let mut hkey = HKEY::default();
        let subkey = wide(RUN_KEY);
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }
        let val = wide(RUN_VALUE);
        let ok = if enable {
            if let Ok(exe) = std::env::current_exe() {
                let mut wcmd: Vec<u16> = Vec::with_capacity(exe.as_os_str().len() + 3);
                wcmd.push(b'"' as u16);
                wcmd.extend(exe.as_os_str().encode_wide());
                wcmd.push(b'"' as u16);
                wcmd.push(0);
                let bytes = std::slice::from_raw_parts(wcmd.as_ptr() as *const u8, wcmd.len() * 2);
                RegSetValueExW(hkey, PCWSTR(val.as_ptr()), 0, REG_SZ, Some(bytes)).is_ok()
            } else {
                false
            }
        } else {
            RegDeleteValueW(hkey, PCWSTR(val.as_ptr())).is_ok()
        };
        let _ = RegCloseKey(hkey);
        ok
    }
}
