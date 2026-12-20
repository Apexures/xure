use serde::{Deserialize, Serialize};
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use windows::core::PCWSTR;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ, REG_VALUE_TYPE,
};

use crate::physics::SpringPreset;
use crate::services::prayer::PrayerMethod;
use crate::theme::{
    AccentColor, BackdropMode, BongoStyle, BotColor, BotEyeStyle, CollapsedSlot, HarmonyMode,
    MascotHat, MechProfile, NotchStyle, OsdMode, OsdPosition, ParticleDensity, PlayerSkin,
    ScrubberMode, ThemeMode, VisualizerMode,
};

pub const CONFIG_SCHEMA_VERSION: u32 = 2;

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
pub struct AppearanceV2Config {
    /// Multiplier for frosted glass tint opacity (`0.25..=1.0`, higher = more legible).
    pub glass_opacity: f32,
    /// Minimum opacity enforced by accessibility / high-contrast guard (`0.25..=0.95`).
    pub glass_min_opacity: f32,
    /// `#7` Glass backdrop source (Wallpaper Blur, Live Refraction Lensing, or Solid).
    pub backdrop_mode: BackdropMode,
    pub refraction_strength: f32,
    pub refraction_fps: u32,
    pub chromatic_dispersion: f32,
    /// `#8` Audio-reactive iridescent edge border.
    pub audio_rim_enabled: bool,
    pub audio_rim_intensity: f32,
    pub audio_rim_mic_glow: bool,
    /// `#10` Circadian time-of-day tint & micro weather particles.
    pub circadian_enabled: bool,
    pub circadian_strength: f32,
    pub weather_fx_enabled: bool,
    pub weather_fx_density: f32,
    /// `#12` Top-edge Mini Ambilight glow strip.
    pub ambilight_enabled: bool,
    pub ambilight_music_only: bool,
    pub ambilight_height: f32,
    pub ambilight_opacity: f32,
}

impl Default for AppearanceV2Config {
    fn default() -> Self {
        Self {
            glass_opacity: 0.62,
            glass_min_opacity: 0.35,
            backdrop_mode: BackdropMode::WallpaperBlur,
            refraction_strength: 0.45,
            refraction_fps: 30,
            chromatic_dispersion: 0.25,
            audio_rim_enabled: true,
            audio_rim_intensity: 0.72,
            audio_rim_mic_glow: true,
            circadian_enabled: false,
            circadian_strength: 0.32,
            weather_fx_enabled: false,
            weather_fx_density: 0.55,
            ambilight_enabled: false,
            ambilight_music_only: true,
            ambilight_height: 26.0,
            ambilight_opacity: 0.36,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MotionV2Config {
    /// Global Reduce Motion accessibility flag — turns off squash, sheen sweep, ripples, particles.
    pub reduce_motion: bool,
    pub spring_preset: SpringPreset,
    /// `#1` True Direct2D gooey metaball bridge between split dual-pill.
    pub gooey_enabled: bool,
    pub gooey_strength: f32,
    pub gooey_spread: f32,
    /// `#2` Velocity-driven squash & stretch on expand/collapse/tab morphs.
    pub squash_enabled: bool,
    pub squash_intensity: f32,
    /// `#3` Cursor-tracking glass specular sheen & optional micro-parallax card tilt.
    pub specular_enabled: bool,
    pub specular_strength: f32,
    pub parallax_enabled: bool,
    pub parallax_strength: f32,
    /// `#4` Expanding radial shockwave ripple on clicks & optional WASAPI bass kicks.
    pub ripple_on_click: bool,
    pub ripple_on_bass: bool,
    pub ripple_opacity: f32,
    pub ripple_radius_pct: f32,
    /// `#5` Zero-asset D2D particle bursts for milestone events.
    pub particles_enabled: bool,
    pub particle_pomodoro: bool,
    pub particle_todo: bool,
    pub particle_water: bool,
    pub particle_charger: bool,
    pub particle_density: ParticleDensity,
    /// `#6` Drag collapsed pill horizontally to snap Left / Center / Right.
    pub drag_to_move: bool,
    pub lock_position: bool,
    /// `#11` Dock-style fisheye magnification on top tab bar icons.
    pub dock_magnify_enabled: bool,
    pub dock_magnify_scale: f32,
    pub dock_magnify_radius: f32,
}

impl Default for MotionV2Config {
    fn default() -> Self {
        Self {
            reduce_motion: false,
            spring_preset: SpringPreset::Balanced,
            gooey_enabled: true,
            gooey_strength: 0.65,
            gooey_spread: 14.0,
            squash_enabled: true,
            squash_intensity: 0.55,
            specular_enabled: true,
            specular_strength: 0.60,
            parallax_enabled: false,
            parallax_strength: 0.35,
            ripple_on_click: true,
            ripple_on_bass: false,
            ripple_opacity: 0.45,
            ripple_radius_pct: 1.0,
            particles_enabled: true,
            particle_pomodoro: true,
            particle_todo: true,
            particle_water: true,
            particle_charger: true,
            particle_density: ParticleDensity::Medium,
            drag_to_move: true,
            lock_position: false,
            dock_magnify_enabled: true,
            dock_magnify_scale: 1.16,
            dock_magnify_radius: 68.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaV2Config {
    /// `#13` Album art presentation skin.
    pub player_skin: PlayerSkin,
    pub cassette_bass_shake: bool,
    /// `#14` Audio visualizer modes for collapsed vs expanded notch.
    pub viz_collapsed: VisualizerMode,
    pub viz_expanded: VisualizerMode,
    pub viz_sensitivity: f32,
    pub viz_smoothing: f32,
    /// `#15` Progress scrubber style.
    pub scrubber_mode: ScrubberMode,
    pub scrubber_hover_tip: bool,
    pub scrubber_animated_peaks: bool,
    /// `#16` Kinetic word-pop, depth fade, dual-language translation & global offset.
    pub word_pop_enabled: bool,
    pub word_pop_scale: f32,
    pub depth_lyrics_enabled: bool,
    pub dual_lang_lyrics: bool,
    pub dual_lang_target: String,
    pub global_lyrics_offset_ms: i64,
    /// `#17` 8-channel offline procedural ambient mixer levels `[Rain, Brown, Pink, Ocean, Fire, Wind, Crickets, Vinyl]`.
    pub ambient_levels: [f32; 8],
    pub ambient_master: f32,
    pub ambient_pause_on_media: bool,
}

impl Default for MediaV2Config {
    fn default() -> Self {
        Self {
            player_skin: PlayerSkin::Vinyl,
            cassette_bass_shake: true,
            viz_collapsed: VisualizerMode::Bars,
            viz_expanded: VisualizerMode::Bars,
            viz_sensitivity: 1.0,
            viz_smoothing: 0.65,
            scrubber_mode: ScrubberMode::Waveform,
            scrubber_hover_tip: true,
            scrubber_animated_peaks: true,
            word_pop_enabled: true,
            word_pop_scale: 1.06,
            depth_lyrics_enabled: true,
            dual_lang_lyrics: false,
            dual_lang_target: "Indonesian".to_string(),
            global_lyrics_offset_ms: 0,
            ambient_levels: [0.0; 8],
            ambient_master: 0.70,
            ambient_pause_on_media: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MascotV2Config {
    /// `#18` Bongo Cat keystroke rhythm mode (count-only, STRICT zero keylogging!).
    pub bongo_enabled: bool,
    pub bongo_style: BongoStyle,
    pub wpm_sweat_threshold: u32,
    /// `#19` Tamagotchi XP & cosmetic hat evolution.
    pub xp_enabled: bool,
    pub hat_override: MascotHat,
    /// `#20` Drag-to-feed hungry mouth & idle peek-a-boo.
    pub drag_feed_enabled: bool,
    pub peek_a_boo_enabled: bool,
    /// `#21` Context-aware foreground app mood & late-night sleep hour.
    pub app_mood_enabled: bool,
    pub sleep_hour_start: u32,
}

impl Default for MascotV2Config {
    fn default() -> Self {
        Self {
            bongo_enabled: false,
            bongo_style: BongoStyle::Paws,
            wpm_sweat_threshold: 85,
            xp_enabled: true,
            hat_override: MascotHat::Auto,
            drag_feed_enabled: true,
            peek_a_boo_enabled: true,
            app_mood_enabled: true,
            sleep_hour_start: 23,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LiveV2Config {
    /// `#23` Local AI Coding Agent status watcher (JSON file — zero network!).
    pub ai_agent_enabled: bool,
    pub ai_agent_auto_expand: bool,
    pub ai_agent_chime: bool,
    pub ai_agent_timeout_secs: u32,
    /// `#24` Hardware / USB plug-in HUD via `WM_DEVICECHANGE`.
    pub usb_hud_enabled: bool,
    pub usb_hud_duration_secs: u32,
    /// `#27` Notch Teleprompter right below webcam.
    pub teleprompter_auto_on_cam: bool,
    pub teleprompter_font_size: f32,
    pub teleprompter_scroll_speed: f32,
    pub teleprompter_opacity: f32,
    pub teleprompter_mirror: bool,
    /// `#28` Eye-Break 20-20-20 & breathing guide.
    pub eye_break_enabled: bool,
    pub eye_break_interval_min: u32,
    pub eye_break_duration_secs: u32,
    pub eye_break_skip_fullscreen: bool,
    pub eye_break_chime: bool,
    pub eye_break_478: bool,
    /// `#22` Notification mirror (graceful fallback on unpackaged portable EXE).
    pub notif_mirror_enabled: bool,
    pub notif_hide_body: bool,
    pub notif_duration_secs: u32,
    /// `#25` Window switcher max rows (`>win`).
    pub win_switcher_max_items: usize,
    /// `#26` Live download progress watcher.
    pub downloads_enabled: bool,
    pub downloads_min_kb: u64,
    pub downloads_auto_shelf: bool,
}

impl Default for LiveV2Config {
    fn default() -> Self {
        Self {
            ai_agent_enabled: false,
            ai_agent_auto_expand: true,
            ai_agent_chime: true,
            ai_agent_timeout_secs: 120,
            usb_hud_enabled: true,
            usb_hud_duration_secs: 4,
            teleprompter_auto_on_cam: true,
            teleprompter_font_size: 16.0,
            teleprompter_scroll_speed: 26.0,
            teleprompter_opacity: 0.86,
            teleprompter_mirror: false,
            eye_break_enabled: false,
            eye_break_interval_min: 20,
            eye_break_duration_secs: 20,
            eye_break_skip_fullscreen: true,
            eye_break_chime: true,
            eye_break_478: false,
            notif_mirror_enabled: false,
            notif_hide_body: false,
            notif_duration_secs: 4,
            win_switcher_max_items: 8,
            downloads_enabled: false,
            downloads_min_kb: 512,
            downloads_auto_shelf: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolsV2Config {
    /// `#33` Visibility flags for primary tabs `[Media, Widgets, Focus, Shelf, Quick]`.
    pub visible_tabs: [bool; 5],
    /// `#33` Idle collapsed pill slots `[left, center, right]`.
    pub collapsed_left: CollapsedSlot,
    pub collapsed_center: CollapsedSlot,
    pub collapsed_right: CollapsedSlot,
    /// `#29` Offline mechanical keyboard sound synth (Klack-style).
    pub mech_sound_enabled: bool,
    pub mech_profile: MechProfile,
    pub mech_volume: f32,
    pub mech_pitch_var: f32,
    pub mech_key_up: bool,
    /// `#30` Rich File Shelf & shake cursor summon.
    pub shelf_quick_hash: bool,
    pub shake_summon_enabled: bool,
    pub shake_sensitivity: f32,
    /// `#31` Opt-in Keystroke Presenter OSD.
    pub keystroke_osd_enabled: bool,
    pub keystroke_osd_mode: OsdMode,
    pub keystroke_osd_pos: OsdPosition,
    pub keystroke_osd_linger_ms: u32,
    pub keystroke_osd_font: f32,
    /// `#32` Color Loupe WCAG contrast ratio & palette harmony.
    pub loupe_wcag_enabled: bool,
    pub loupe_harmony_mode: HarmonyMode,
}

impl Default for ToolsV2Config {
    fn default() -> Self {
        Self {
            visible_tabs: [true; 5],
            collapsed_left: CollapsedSlot::Mascot,
            collapsed_center: CollapsedSlot::Clock,
            collapsed_right: CollapsedSlot::Weather,
            mech_sound_enabled: false,
            mech_profile: MechProfile::Thocky,
            mech_volume: 0.45,
            mech_pitch_var: 0.20,
            mech_key_up: true,
            shelf_quick_hash: true,
            shake_summon_enabled: false,
            shake_sensitivity: 0.60,
            keystroke_osd_enabled: false,
            keystroke_osd_mode: OsdMode::ShortcutsOnly,
            keystroke_osd_pos: OsdPosition::UnderNotch,
            keystroke_osd_linger_ms: 1200,
            keystroke_osd_font: 14.0,
            loupe_wcag_enabled: true,
            loupe_harmony_mode: HarmonyMode::Complementary,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PrivacyV2Config {
    /// `#34` Boss-Key (`Ctrl+Alt+H`) privacy mask rules.
    pub boss_key_enabled: bool,
    pub boss_mask_lyrics: bool,
    pub boss_mask_todo: bool,
    pub boss_mask_clipboard: bool,
    pub boss_mask_notes: bool,
    /// Performance Guard auto-throttling rules.
    pub auto_throttle_battery: bool,
    pub auto_throttle_fullscreen: bool,
}

impl Default for PrivacyV2Config {
    fn default() -> Self {
        Self {
            boss_key_enabled: true,
            boss_mask_lyrics: true,
            boss_mask_todo: true,
            boss_mask_clipboard: true,
            boss_mask_notes: true,
            auto_throttle_battery: true,
            auto_throttle_fullscreen: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileEntry {
    pub name: String,
    pub snapshot_json: String,
}

pub const BUILTIN_PROFILES: [&str; 6] = [
    "balanced",
    "cinematic",
    "minimal",
    "performance",
    "gaming",
    "stream",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct XureConfig {
    pub schema_version: u32,
    pub active_profile: String,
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
    pub appearance: AppearanceV2Config,
    pub motion: MotionV2Config,
    pub media: MediaV2Config,
    pub mascot: MascotV2Config,
    pub live: LiveV2Config,
    pub tools: ToolsV2Config,
    pub privacy: PrivacyV2Config,
    pub profiles: Vec<ProfileEntry>,
}

impl Default for XureConfig {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            active_profile: "balanced".to_string(),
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
            auto_hide_strip: true,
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
            appearance: AppearanceV2Config::default(),
            motion: MotionV2Config::default(),
            media: MediaV2Config::default(),
            mascot: MascotV2Config::default(),
            live: LiveV2Config::default(),
            tools: ToolsV2Config::default(),
            privacy: PrivacyV2Config::default(),
            profiles: Vec::new(),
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
    /// `#19` Tamagotchi XP & level progress.
    pub mascot_xp: u64,
    pub mascot_level: u32,
    /// `#27` Saved local teleprompter script.
    pub teleprompter_text: String,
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
            mascot_xp: 0,
            mascot_level: 1,
            teleprompter_text: String::new(),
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
    pub fn clamp_all(&mut self) {
        let clamp_f = |v: f32, lo: f32, hi: f32, fb: f32| {
            if v.is_finite() { v.clamp(lo, hi) } else { fb }
        };
        self.schema_version = CONFIG_SCHEMA_VERSION;
        self.appearance.glass_min_opacity = clamp_f(self.appearance.glass_min_opacity, 0.25, 0.95, 0.35);
        self.appearance.glass_opacity = clamp_f(
            self.appearance.glass_opacity,
            self.appearance.glass_min_opacity,
            1.0,
            0.62,
        );
        self.appearance.refraction_strength = clamp_f(self.appearance.refraction_strength, 0.0, 1.0, 0.45);
        self.appearance.refraction_fps = match self.appearance.refraction_fps {
            15 | 30 | 60 => self.appearance.refraction_fps,
            _ => 30,
        };
        self.appearance.chromatic_dispersion = clamp_f(self.appearance.chromatic_dispersion, 0.0, 1.0, 0.25);
        self.appearance.audio_rim_intensity = clamp_f(self.appearance.audio_rim_intensity, 0.1, 1.0, 0.72);
        self.appearance.circadian_strength = clamp_f(self.appearance.circadian_strength, 0.0, 1.0, 0.32);
        self.appearance.weather_fx_density = clamp_f(self.appearance.weather_fx_density, 0.1, 1.0, 0.55);
        self.appearance.ambilight_height = clamp_f(self.appearance.ambilight_height, 10.0, 64.0, 26.0);
        self.appearance.ambilight_opacity = clamp_f(self.appearance.ambilight_opacity, 0.08, 0.80, 0.36);
        self.motion.gooey_strength = clamp_f(self.motion.gooey_strength, 0.0, 1.0, 0.65);
        self.motion.gooey_spread = clamp_f(self.motion.gooey_spread, 6.0, 22.0, 14.0);
        self.motion.dock_magnify_scale = clamp_f(self.motion.dock_magnify_scale, 1.0, 1.35, 1.16);
        self.motion.dock_magnify_radius = clamp_f(self.motion.dock_magnify_radius, 36.0, 110.0, 68.0);
        self.media.word_pop_scale = clamp_f(self.media.word_pop_scale, 1.0, 1.14, 1.06);
        self.media.global_lyrics_offset_ms = self.media.global_lyrics_offset_ms.clamp(-3000, 3000);
        for lv in &mut self.media.ambient_levels {
            *lv = clamp_f(*lv, 0.0, 1.0, 0.0);
        }
        self.media.ambient_master = clamp_f(self.media.ambient_master, 0.0, 1.0, 0.70);
        self.mascot.wpm_sweat_threshold = self.mascot.wpm_sweat_threshold.clamp(30, 180);
        self.mascot.sleep_hour_start = self.mascot.sleep_hour_start.clamp(19, 23);
        self.live.ai_agent_timeout_secs = self.live.ai_agent_timeout_secs.clamp(15, 600);
        self.live.usb_hud_duration_secs = self.live.usb_hud_duration_secs.clamp(2, 10);
        self.live.teleprompter_font_size = clamp_f(self.live.teleprompter_font_size, 12.0, 26.0, 16.0);
        self.live.teleprompter_scroll_speed = clamp_f(self.live.teleprompter_scroll_speed, 6.0, 90.0, 26.0);
        self.live.teleprompter_opacity = clamp_f(self.live.teleprompter_opacity, 0.35, 0.98, 0.86);
        self.live.eye_break_interval_min = self.live.eye_break_interval_min.clamp(5, 90);
        self.live.eye_break_duration_secs = self.live.eye_break_duration_secs.clamp(10, 60);
        self.live.notif_duration_secs = self.live.notif_duration_secs.clamp(2, 10);
        self.live.win_switcher_max_items = self.live.win_switcher_max_items.clamp(4, 16);
        self.live.downloads_min_kb = self.live.downloads_min_kb.clamp(64, 51200);
        self.tools.mech_volume = clamp_f(self.tools.mech_volume, 0.05, 1.0, 0.45);
        self.tools.mech_pitch_var = clamp_f(self.tools.mech_pitch_var, 0.0, 0.5, 0.20);
        self.tools.shake_sensitivity = clamp_f(self.tools.shake_sensitivity, 0.2, 1.0, 0.60);
        self.tools.keystroke_osd_linger_ms = self.tools.keystroke_osd_linger_ms.clamp(400, 2500);
        self.tools.keystroke_osd_font = clamp_f(self.tools.keystroke_osd_font, 11.0, 22.0, 14.0);
        self.motion.squash_intensity = clamp_f(self.motion.squash_intensity, 0.0, 1.0, 0.55);
        self.motion.specular_strength = clamp_f(self.motion.specular_strength, 0.0, 1.0, 0.60);
        self.motion.parallax_strength = clamp_f(self.motion.parallax_strength, 0.0, 1.0, 0.35);
        self.motion.ripple_opacity = clamp_f(self.motion.ripple_opacity, 0.1, 1.0, 0.45);
        self.motion.ripple_radius_pct = clamp_f(self.motion.ripple_radius_pct, 0.5, 1.8, 1.0);
        self.media.viz_sensitivity = clamp_f(self.media.viz_sensitivity, 0.4, 2.5, 1.0);
        self.media.viz_smoothing = clamp_f(self.media.viz_smoothing, 0.1, 0.92, 0.65);
        self.pomodoro_focus_min = self.pomodoro_focus_min.clamp(1, 180);
        self.pomodoro_short_break_min = self.pomodoro_short_break_min.clamp(1, 60);
        self.pomodoro_long_break_min = self.pomodoro_long_break_min.clamp(1, 90);
        if !self.tools.visible_tabs.iter().any(|&v| v) {
            self.tools.visible_tabs[0] = true;
        }
        // Keep legacy `vinyl_mode` mirror synced with `media.player_skin`.
        self.vinyl_mode = self.media.player_skin == PlayerSkin::Vinyl;
        self.profiles.truncate(12);
    }

    pub fn sync_legacy_skin_if_needed(&mut self, had_media_section: bool) {
        if !had_media_section && !self.vinyl_mode {
            self.media.player_skin = PlayerSkin::Cover;
        }
    }

    pub fn apply_preset(&mut self, preset: &str) -> bool {
        let key = preset.trim().to_ascii_lowercase();
        match key.as_str() {
            "balanced" => {
                self.appearance = AppearanceV2Config::default();
                self.motion = MotionV2Config::default();
                self.media.viz_collapsed = VisualizerMode::Bars;
                self.media.viz_expanded = VisualizerMode::Bars;
                self.media.scrubber_mode = ScrubberMode::Waveform;
                self.iridescent_rim = true;
                self.split_island = true;
                self.active_profile = "balanced".into();
            }
            "cinematic" => {
                self.appearance.glass_opacity = 0.50;
                self.iridescent_rim = true;
                self.split_island = true;
                self.motion.reduce_motion = false;
                self.motion.spring_preset = SpringPreset::Bouncy;
                self.motion.squash_enabled = true;
                self.motion.squash_intensity = 0.85;
                self.motion.specular_enabled = true;
                self.motion.specular_strength = 0.90;
                self.motion.parallax_enabled = true;
                self.motion.parallax_strength = 0.65;
                self.motion.ripple_on_click = true;
                self.motion.ripple_on_bass = true;
                self.motion.ripple_opacity = 0.62;
                self.motion.particles_enabled = true;
                self.motion.particle_density = ParticleDensity::High;
                self.media.viz_collapsed = VisualizerMode::SoundJelly;
                self.media.viz_expanded = VisualizerMode::RadialHalo;
                self.media.scrubber_mode = ScrubberMode::Waveform;
                self.active_profile = "cinematic".into();
            }
            "minimal" => {
                self.notch_style = NotchStyle::MinimalEdge;
                self.iridescent_rim = false;
                self.motion.reduce_motion = false;
                self.motion.spring_preset = SpringPreset::Calm;
                self.motion.squash_enabled = false;
                self.motion.specular_enabled = false;
                self.motion.parallax_enabled = false;
                self.motion.ripple_on_click = false;
                self.motion.ripple_on_bass = false;
                self.motion.particles_enabled = false;
                self.media.viz_collapsed = VisualizerMode::Off;
                self.media.viz_expanded = VisualizerMode::MirroredWave;
                self.media.scrubber_mode = ScrubberMode::Line;
                self.active_profile = "minimal".into();
            }
            "performance" => {
                self.iridescent_rim = false;
                self.motion.reduce_motion = true;
                self.motion.spring_preset = SpringPreset::Snappy;
                self.motion.squash_enabled = false;
                self.motion.specular_enabled = false;
                self.motion.parallax_enabled = false;
                self.motion.ripple_on_click = false;
                self.motion.ripple_on_bass = false;
                self.motion.particles_enabled = false;
                self.media.viz_collapsed = VisualizerMode::Off;
                self.media.viz_expanded = VisualizerMode::Off;
                self.media.scrubber_mode = ScrubberMode::Line;
                self.privacy.auto_throttle_battery = true;
                self.privacy.auto_throttle_fullscreen = true;
                self.active_profile = "performance".into();
            }
            "gaming" => {
                self.fullscreen_auto_hide = true;
                self.privacy.auto_throttle_fullscreen = true;
                self.motion.spring_preset = SpringPreset::Snappy;
                self.motion.squash_intensity = 0.45;
                self.motion.ripple_on_bass = true;
                self.motion.particles_enabled = false;
                self.media.viz_collapsed = VisualizerMode::MirroredWave;
                self.media.viz_expanded = VisualizerMode::AnalogVu;
                self.active_profile = "gaming".into();
            }
            "stream" => {
                self.privacy.boss_key_enabled = true;
                self.privacy.boss_mask_lyrics = false;
                self.privacy.boss_mask_todo = true;
                self.privacy.boss_mask_clipboard = true;
                self.privacy.boss_mask_notes = true;
                self.motion.specular_enabled = true;
                self.motion.ripple_on_click = true;
                self.media.player_skin = PlayerSkin::Cassette;
                self.media.viz_expanded = VisualizerMode::SoundJelly;
                self.active_profile = "stream".into();
            }
            _ => {
                if let Some(entry) = self
                    .profiles
                    .iter()
                    .find(|p| p.name.eq_ignore_ascii_case(&key))
                    .cloned()
                {
                    if let Ok(mut snap) = serde_json::from_str::<XureConfig>(&entry.snapshot_json) {
                        snap.profiles = self.profiles.clone();
                        snap.start_with_windows = self.start_with_windows;
                        snap.active_profile = entry.name;
                        snap.clamp_all();
                        *self = snap;
                        return true;
                    }
                }
                return false;
            }
        }
        self.clamp_all();
        true
    }

    pub fn save_custom_profile(&mut self, name: &str) -> Result<(), String> {
        let trimmed = name.trim();
        if trimmed.is_empty() || trimmed.len() > 24 {
            return Err("Invalid profile name".into());
        }
        if BUILTIN_PROFILES.iter().any(|p| p.eq_ignore_ascii_case(trimmed)) {
            return Err("Reserved preset name".into());
        }
        let mut clone = self.clone();
        clone.profiles.clear();
        let snap = serde_json::to_string(&clone).map_err(|e| e.to_string())?;
        if let Some(existing) = self.profiles.iter_mut().find(|p| p.name.eq_ignore_ascii_case(trimmed)) {
            existing.snapshot_json = snap;
        } else {
            if self.profiles.len() >= 12 {
                self.profiles.remove(0);
            }
            self.profiles.push(ProfileEntry {
                name: trimmed.to_string(),
                snapshot_json: snap,
            });
        }
        self.active_profile = trimmed.to_string();
        Ok(())
    }

    pub fn delete_custom_profile(&mut self, name: &str) -> bool {
        let before = self.profiles.len();
        self.profiles.retain(|p| !p.name.eq_ignore_ascii_case(name));
        if self.active_profile.eq_ignore_ascii_case(name) {
            self.active_profile = "balanced".into();
        }
        self.profiles.len() != before
    }

    pub fn reset_section(&mut self, section: &str) {
        let def = Self::default();
        match section {
            "appearance" => {
                self.theme = def.theme;
                self.notch_style = def.notch_style;
                self.accent = def.accent;
                self.notch_size = def.notch_size;
                self.iridescent_rim = def.iridescent_rim;
                self.appearance = def.appearance;
            }
            "motion" => {
                self.motion = def.motion;
                self.split_island = def.split_island;
                self.adaptive_morph = def.adaptive_morph;
            }
            "media" => {
                self.media = def.media;
                self.vinyl_mode = def.vinyl_mode;
                self.auto_lyrics = def.auto_lyrics;
            }
            "mascot" => {
                self.idle_eyes = def.idle_eyes;
                self.bot_color = def.bot_color;
                self.bot_eye_style = def.bot_eye_style;
                self.bot_accessories = def.bot_accessories;
                self.mascot = def.mascot;
            }
            "live" => {
                self.live = def.live;
            }
            "tools" => {
                self.tools = def.tools;
                self.open_mode = def.open_mode;
                self.notch_position = def.notch_position;
                self.auto_hide_strip = def.auto_hide_strip;
            }
            "profiles" => {
                self.city = def.city;
                self.prayer_method = def.prayer_method;
                self.prayer_sound = def.prayer_sound;
            }
            "shortcuts" => {
                self.privacy = def.privacy;
                self.fullscreen_auto_hide = def.fullscreen_auto_hide;
                self.follow_active_monitor = def.follow_active_monitor;
            }
            "all" => {
                let keep_autostart = self.start_with_windows;
                let keep_lang = self.language;
                *self = def;
                self.start_with_windows = keep_autostart;
                self.language = keep_lang;
            }
            _ => {}
        }
        self.clamp_all();
    }

    pub fn export_to_file(&self) -> Result<PathBuf, String> {
        let dir = data_dir();
        let path = dir.join("xure-config-export.json");
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&path, json).map_err(|e| e.to_string())?;
        Ok(path)
    }

    pub fn import_from_file(&mut self) -> Result<PathBuf, String> {
        let dir = data_dir();
        let path = dir.join("xure-config-export.json");
        let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        self.import_json_str(&raw)?;
        let _ = fs::copy(dir.join("config.json"), dir.join("config.import.bak"));
        self.save();
        Ok(path)
    }

    pub fn import_json_str(&mut self, raw: &str) -> Result<(), String> {
        let mut parsed: XureConfig = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        parsed.start_with_windows = self.start_with_windows;
        parsed.clamp_all();
        *self = parsed;
        Ok(())
    }

    pub fn load() -> Self {
        let path = data_dir().join("config.json");
        let mut cfg = match fs::read_to_string(&path) {
            Ok(raw) => {
                let val_opt = serde_json::from_str::<serde_json::Value>(&raw).ok();
                let schema_ver = val_opt
                    .as_ref()
                    .and_then(|v| v.get("schema_version"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let had_media = val_opt
                    .as_ref()
                    .and_then(|v| v.get("media"))
                    .is_some();
                if schema_ver < CONFIG_SCHEMA_VERSION as u64 {
                    let _ = fs::write(data_dir().join("config.v1.bak"), &raw);
                }
                let mut parsed = serde_json::from_str::<Self>(&raw).unwrap_or_default();
                parsed.sync_legacy_skin_if_needed(had_media);
                parsed.clamp_all();
                parsed
            }
            Err(_) => Self::default(),
        };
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_v1_json_and_preserves_vinyl_off() {
        let v1 = r#"{ "theme": "OledBlack", "vinyl_mode": false, "auto_lyrics": false }"#;
        let val: serde_json::Value = serde_json::from_str(v1).unwrap();
        let had_media = val.get("media").is_some();
        let mut cfg: XureConfig = serde_json::from_str(v1).unwrap();
        cfg.sync_legacy_skin_if_needed(had_media);
        cfg.clamp_all();
        assert_eq!(cfg.schema_version, CONFIG_SCHEMA_VERSION);
        assert_eq!(cfg.theme, ThemeMode::OledBlack);
        assert_eq!(cfg.media.player_skin, PlayerSkin::Cover);
        assert!(!cfg.auto_lyrics);
    }

    #[test]
    fn clamp_handles_nan_extremes_and_empty_tabs() {
        let mut cfg = XureConfig::default();
        cfg.appearance.glass_opacity = f32::NAN;
        cfg.motion.squash_intensity = 9.0;
        cfg.media.viz_sensitivity = -3.0;
        cfg.tools.visible_tabs = [false; 5];
        cfg.clamp_all();
        assert!((cfg.appearance.glass_opacity - 0.62).abs() < 0.01);
        assert!((cfg.motion.squash_intensity - 1.0).abs() < 0.01);
        assert!((cfg.media.viz_sensitivity - 0.4).abs() < 0.01);
        assert!(cfg.tools.visible_tabs.iter().any(|&v| v));
    }

    #[test]
    fn presets_and_custom_profiles_roundtrip() {
        let mut cfg = XureConfig::default();
        assert!(cfg.apply_preset("cinematic"));
        assert_eq!(cfg.media.viz_expanded, VisualizerMode::RadialHalo);
        cfg.save_custom_profile("MyStudio").unwrap();
        assert!(cfg.apply_preset("minimal"));
        assert_eq!(cfg.media.viz_collapsed, VisualizerMode::Off);
        assert!(cfg.apply_preset("mystudio"));
        assert_eq!(cfg.media.viz_expanded, VisualizerMode::RadialHalo);
        assert!(cfg.delete_custom_profile("MyStudio"));
    }
}
