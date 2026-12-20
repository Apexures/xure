use std::collections::HashMap;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;

use crate::config::{Language, OpenMode, ShelfFile, TodoItem, XureConfig, XureData};
use crate::i18n::Strings;
use crate::icons::{draw_icon, Icon};
use crate::physics::{squash_stretch, Spring};
use crate::render::{convert_image_file, D2DRenderer, FontWeight, MotionFxState, TextAlign};
use crate::services::astro::{
    days_in_month, days_until, month_full, moon_phase, week_strip, weekday_of_date, world_clock_hhmm,
    LocalDateTime,
};
use crate::services::currency::ExchangeRates;
use crate::services::launcher::{index_installed_apps, search_spotlight, LaunchEntry};
use crate::services::lyrics::{self, LyricsTrack};
use crate::services::math::{currency_symbol, eval_math, format_currency, format_number, parse_currency_query};
use crate::services::prayer::{
    compute_prayer_times, format_countdown_localized, format_mins, PrayerTimes,
};
use crate::services::qr::{encode_qr, QrMatrix};
use crate::services::translate;
use crate::services::weather::{self, WeatherData};
use crate::system::ambient::{AmbientPlayer, AmbientSound};
use crate::system::audio::{
    get_active_power_plan, get_battery_status, get_monitor_brightness, list_app_audio_sessions,
    list_audio_outputs, lock_workstation, play_notification_chime, query_radios,
    set_active_power_plan, set_app_session_volume, set_default_audio_output, set_keep_awake,
    set_monitor_brightness, sleep_workstation, toggle_radio, AppAudioSession, AudioOutputDevice,
    BatteryStatus, PowerPlanMode, RadioStatus, VolumeMonitor,
};
use crate::system::audio_viz::{AudioSpectrum, NUM_BANDS};
use crate::system::backdrop::{extract_album_palette, extract_vibrant_accent, extract_wallpaper_accent};
use crate::system::camera::CameraMirror;
use crate::system::clipboard::{
    create_zip_from_files, open_path_in_shell, parse_color_preview, read_clipboard_text,
    reveal_in_explorer, start_file_drag_out, write_clipboard_bgra, write_clipboard_text,
    ClipboardEntry,
};
use crate::system::media::{MediaCommand, MediaController, MediaSnapshot};
use crate::system::telemetry::{
    format_net_speed, get_lock_key_states, query_bluetooth_batteries, SystemMetrics,
    TelemetryMonitor, NET_HISTORY_LEN,
};
use crate::theme::{rgba, Palette};
use crate::ui::mascot::MascotState;
use crate::ui::{BgResult, HitAction, HitZone, NotchTab, PomodoroPhase, PomodoroState, QuickMode, RectF};

pub const WINDOW_CANVAS_W: i32 = 740;
pub const WINDOW_CANVAS_H: i32 = 356;

const COLLAPSED_W: f32 = 122.0;
const COLLAPSED_ACTIVE_IDLE_W: f32 = 214.0;
const COLLAPSED_COMPACT_W: f32 = 108.0;
const COLLAPSED_MEDIA_W: f32 = 304.0;
const COLLAPSED_PEEK_W: f32 = 344.0;
const COLLAPSED_PEEK_H: f32 = 46.0;
const COLLAPSED_HUD_W: f32 = 264.0;
const COLLAPSED_H: f32 = 36.0;
const COLLAPSED_HUD_H: f32 = 38.0;
const STRIP_W: f32 = 120.0;
const STRIP_H: f32 = 4.5;
const HOVER_OPEN_DELAY_MS: u128 = 180;
/// Balanced visual vocal lookahead (ms) compensating for Chrome SMTC + Windows DWM frame pipeline
/// without rushing ahead of the singer (sweet spot between 0ms and 550ms).
const LYRIC_VISUAL_LEAD_MS: i64 = 220;
const EXPANDED_W: f32 = 648.0;
const EXPANDED_H: f32 = 308.0;
const TOAST_W: f32 = 420.0;
const TOAST_H: f32 = 74.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveInput {
    None,
    TodoTitle,
    QuickNote,
    QuickPrompt,
}

#[derive(Debug, Clone)]
pub struct ToastBanner {
    pub title: String,
    pub body: String,
    pub copy_text: Option<String>,
    pub can_pin_snip: bool,
    pub expires_at: Instant,
}

pub struct NotchApp {
    pub config: XureConfig,
    pub data: XureData,
    pub expanded: bool,
    pub opened_via_hover: bool,
    pub pinned: bool,
    pub hidden_fullscreen: bool,
    pub ghost_mode: bool,
    pub drag_hovering: bool,
    pub dodge_until: Option<Instant>,
    pub ghost_cooldown_until: Option<Instant>,
    pub iridescent_until: Option<Instant>,
    pub strip_revealed: bool,
    pub hover_since: Option<Instant>,
    pub active_tab: NotchTab,
    pub width_spring: Spring,
    pub height_spring: Spring,
    pub content_alpha: Spring,
    pub tab_pill_x: Spring,
    pub tab_pill_w: Spring,
    pub tab_pill_init: bool,
    pub tab_slide_x: Spring,
    pub tab_fade: Spring,
    pub widget_slide_x: Spring,
    pub substate_fade: Spring,
    pub last_substate_id: u8,
    pub split_bubble_spring: Spring,
    pub press_pulse: Spring,

    pub mouse_x: f32,
    pub mouse_y: f32,
    pub dragging_volume: bool,
    pub dragging_brightness: bool,
    pub hit_zones: Vec<HitZone>,

    // Live system data
    pub wallpaper_accent: Option<D2D1_COLOR_F>,
    pub media: MediaController,
    pub media_snap: MediaSnapshot,
    pub spectrum: AudioSpectrum,
    pub spectrum_bands: [f32; NUM_BANDS],
    pub vinyl_angle: f32,
    pub ambient: AmbientPlayer,
    pub cached_art_key: String,
    pub cached_art_bmp: Option<ID2D1Bitmap1>,
    pub clip_thumb_cache: HashMap<usize, ID2D1Bitmap1>,
    pub album_accent: Option<D2D1_COLOR_F>,
    pub album_mesh: Option<[D2D1_COLOR_F; 3]>,
    pub floating_lyrics: bool,
    pub show_lyrics: bool,
    pub lyrics_track: LyricsTrack,
    pub last_lyrics_key: String,
    pub last_lyrics_dur_ms: i64,
    pub track_seen_at: Instant,
    pub last_lyric_idx: usize,
    pub lyrics_scroll: Spring,
    pub lyrics_offset_ms: i64,
    pub lyrics_offsets: HashMap<String, i64>,
    pub plain_lyrics_scroll: usize,

    pub weather: WeatherData,
    pub weather_show_hourly: bool,
    pub last_weather_fetch: Option<Instant>,
    pub rates: ExchangeRates,
    pub last_rates_fetch: Option<Instant>,
    pub battery: BatteryStatus,
    pub low_battery_alerted: bool,
    pub keep_awake: bool,
    pub radios: RadioStatus,
    pub telemetry: TelemetryMonitor,
    pub sys_metrics: SystemMetrics,
    pub volume_monitor: VolumeMonitor,
    pub last_vol_seq: u64,
    pub last_vol_ext_seq: u64,
    pub volume: f32,
    pub volume_bar: Spring,
    pub muted: bool,
    pub volume_hud_until: Option<Instant>,
    pub brightness_hud_until: Option<Instant>,
    pub track_peek_until: Option<Instant>,
    pub lock_hud: Option<(String, bool, Instant)>,
    pub caps_state: bool,
    pub num_state: bool,
    pub bt_batteries: Vec<(String, u8)>,
    pub last_bt_poll: Instant,
    pub quick_timer_total: u32,
    pub quick_timer_rem: u32,
    pub quick_timer_running: bool,
    pub quick_timer_tick: Instant,
    pub brightness: u32,
    pub extra_dimmer: bool,
    pub power_plan: PowerPlanMode,
    pub audio_outputs: Vec<AudioOutputDevice>,
    pub app_sessions: Vec<AppAudioSession>,
    pub show_app_mixer: bool,
    pub last_snip_bgra: Option<Arc<(u32, u32, Vec<u8>)>>,
    pub selected_cal_day: Option<u32>,
    pub last_hw_poll: Instant,

    // Prayer notification tracking
    pub prayer_times: PrayerTimes,
    pub last_notified_prayer: String,

    // Productivity & Calendar
    pub cal_year: i32,
    pub cal_month: u32,
    pub pomodoro: PomodoroState,
    pub todo_input: String,
    pub active_input: ActiveInput,

    // Clipboard
    pub clipboard_history: Vec<ClipboardEntry>,

    // 100% Free Quick Tools: Mini Spotlight Search, Calculator, Free Translate, Live Currency
    pub quick_mode: QuickMode,
    pub quick_input: String,
    pub currency_input: String,
    pub quick_output: String,
    pub quick_loading: bool,
    pub installed_apps: Vec<LaunchEntry>,
    pub spotlight_results: Vec<LaunchEntry>,

    // Instant QR Share overlay & Quick Webcam Mirror Peek
    pub active_qr: Option<(QrMatrix, String)>,
    pub camera: CameraMirror,
    pub mirror_bmp: Option<ID2D1Bitmap1>,

    // Interactive mascot, idle animation & toast
    pub mascot: MascotState,
    pub started_at: Instant,
    pub last_active_at: Instant,
    pub idle_secs: u64,
    pub toast: Option<ToastBanner>,

    // Background channel
    pub bg_tx: mpsc::Sender<BgResult>,
    pub bg_rx: mpsc::Receiver<BgResult>,

    // Pending actions for main loop
    pub pending_launch_ocr: bool,
    pub pending_launch_snip: bool,
    pub pending_launch_color: bool,
    pub pending_open_settings: bool,
    pub pending_notch_relocate: bool,

    // Phase 1 v2.0 FX, Performance Guard & Boss-Key Privacy Mask
    pub motion_fx: MotionFxState,
    pub privacy_masked: bool,
    pub bass_ripple_cd: f32,
    pub perf_throttled: bool,

    // Phase 2 v2.0 Shaders, Weather FX preview, Dual-Lang Lyrics & Live Refraction state
    pub weather_fx_preview: Option<(String, Instant)>,
    pub translated_lyrics: Vec<String>,
    pub last_translated_key: String,
    pub live_lensing_fallback: bool,
    pub drag_move_start_x: Option<f32>,

    // Phase 3 v2.0 Companion Mascot, AI Agent, Eye-Break, Teleprompter & Hardware HUD
    pub agent_bridge: crate::system::agent_bridge::AgentBridge,
    pub input_hook: crate::system::input_hook::SharedInputHook,
    pub app_category: crate::system::app_context::AppCategory,
    pub eye_break_accum_secs: f32,
    pub eye_break_active_rem: f32,
    pub eye_break_phase_t: f32,
    pub teleprompter_open: bool,
    pub teleprompter_playing: bool,
    pub teleprompter_scroll: f32,
    pub prev_cam_active: bool,
    pub last_usb_hud: Option<Instant>,

    // Phase 4 v2.0 Deep OS Integrations & Power-User Micro-Tools
    pub notif_mirror: crate::system::notifications::NotificationMirror,
    pub download_watcher: crate::system::downloads::DownloadWatcher,
    pub active_download: Option<crate::system::downloads::DownloadItem>,
    pub mech_seed: u32,
    pub last_osd_token: Option<String>,
}

impl NotchApp {
    pub fn new() -> Self {
        let now = LocalDateTime::now();
        let config = XureConfig::load();
        let data = XureData::load(&now.date_key());
        let (bg_tx, bg_rx) = mpsc::channel();
        let prayer_times = compute_prayer_times(
            now.year,
            now.month,
            now.day,
            config.city.lat,
            config.city.lon,
            config.city.tz_offset_hours,
            config.prayer_method,
        );
        let volume_monitor = VolumeMonitor::start();
        let (volume, muted, last_vol_seq, last_vol_ext_seq) = volume_monitor.snapshot();
        let mut telemetry = TelemetryMonitor::new();
        let sys_metrics = telemetry.sample();
        let pomodoro = PomodoroState::new(config.pomodoro_focus_min);

        let (caps_state, num_state) = get_lock_key_states();
        let init_h = config.notch_size.collapsed_height();
        let init_w = (if config.idle_eyes { COLLAPSED_W } else { COLLAPSED_COMPACT_W }) * config.notch_size.width_scale();
        let init_currency = if (config.currency_amount - config.currency_amount.round()).abs() < 1e-6 {
            format!("{}", config.currency_amount.round() as i64)
        } else {
            format!("{}", config.currency_amount)
        };
        let init_auto_lyrics = config.auto_lyrics;
        let mut app = Self {
            config,
            data,
            expanded: false,
            opened_via_hover: false,
            pinned: false,
            hidden_fullscreen: false,
            ghost_mode: false,
            drag_hovering: false,
            dodge_until: None,
            ghost_cooldown_until: None,
            iridescent_until: None,
            strip_revealed: true,
            hover_since: None,
            active_tab: NotchTab::Media,
            // Asymmetric Dynamic Island springs: crisp horizontal lead + organic vertical settle!
            width_spring: Spring::new(init_w, 365.0, 30.0),
            height_spring: Spring::new(init_h, 285.0, 28.0),
            content_alpha: Spring::new(0.0, 260.0, 27.0),
            tab_pill_x: Spring::new(0.0, 420.0, 32.0),
            tab_pill_w: Spring::new(68.0, 420.0, 32.0),
            tab_pill_init: false,
            tab_slide_x: Spring::new(0.0, 390.0, 31.0),
            tab_fade: Spring::new(1.0, 320.0, 29.0),
            widget_slide_x: Spring::new(0.0, 380.0, 30.0),
            substate_fade: Spring::new(1.0, 360.0, 30.0),
            last_substate_id: 0,
            split_bubble_spring: Spring::new(0.0, 340.0, 28.0),
            press_pulse: Spring::new(1.0, 540.0, 28.0),
            mouse_x: -1.0,
            mouse_y: -1.0,
            dragging_volume: false,
            dragging_brightness: false,
            hit_zones: Vec::with_capacity(64),
            wallpaper_accent: extract_wallpaper_accent(),
            media: MediaController::start(),
            media_snap: MediaSnapshot::default(),
            spectrum: AudioSpectrum::new(),
            spectrum_bands: [0.0; NUM_BANDS],
            vinyl_angle: 0.0,
            ambient: AmbientPlayer::new(),
            cached_art_key: String::new(),
            cached_art_bmp: None,
            clip_thumb_cache: HashMap::new(),
            album_accent: None,
            album_mesh: None,
            floating_lyrics: false,
            show_lyrics: init_auto_lyrics,
            lyrics_track: LyricsTrack::default(),
            last_lyrics_key: String::new(),
            last_lyrics_dur_ms: 0,
            track_seen_at: Instant::now(),
            last_lyric_idx: 0,
            lyrics_scroll: Spring::new(0.0, 420.0, 34.0),
            lyrics_offset_ms: 0,
            lyrics_offsets: HashMap::new(),
            plain_lyrics_scroll: 0,
            weather: WeatherData::default(),
            weather_show_hourly: false,
            last_weather_fetch: None,
            rates: ExchangeRates::default(),
            last_rates_fetch: None,
            battery: get_battery_status(),
            low_battery_alerted: false,
            keep_awake: false,
            radios: RadioStatus::default(),
            telemetry,
            sys_metrics,
            volume_monitor,
            last_vol_seq,
            last_vol_ext_seq,
            volume,
            volume_bar: Spring::new(volume, 520.0, 38.0),
            muted,
            volume_hud_until: None,
            brightness_hud_until: None,
            track_peek_until: None,
            lock_hud: None,
            caps_state,
            num_state,
            bt_batteries: Vec::new(),
            last_bt_poll: Instant::now(),
            quick_timer_total: 0,
            quick_timer_rem: 0,
            quick_timer_running: false,
            quick_timer_tick: Instant::now(),
            brightness: 75,
            extra_dimmer: false,
            power_plan: get_active_power_plan(),
            audio_outputs: Vec::new(),
            app_sessions: Vec::new(),
            show_app_mixer: false,
            last_snip_bgra: None,
            selected_cal_day: None,
            last_hw_poll: Instant::now(),
            prayer_times,
            last_notified_prayer: String::new(),
            cal_year: now.year,
            cal_month: now.month,
            pomodoro,
            todo_input: String::new(),
            active_input: ActiveInput::None,
            clipboard_history: Vec::new(),
            quick_mode: QuickMode::Search,
            quick_input: String::new(),
            currency_input: init_currency,
            quick_output: String::new(),
            quick_loading: false,
            installed_apps: Vec::new(),
            spotlight_results: Vec::new(),
            active_qr: None,
            camera: CameraMirror::new(),
            mirror_bmp: None,
            mascot: MascotState::new(),
            started_at: Instant::now(),
            last_active_at: Instant::now(),
            idle_secs: 0,
            toast: None,
            bg_tx,
            bg_rx,
            pending_launch_ocr: false,
            pending_launch_snip: false,
            pending_launch_color: false,
            pending_open_settings: false,
            pending_notch_relocate: false,
            motion_fx: MotionFxState::new(),
            privacy_masked: false,
            bass_ripple_cd: 0.0,
            perf_throttled: false,
            weather_fx_preview: None,
            translated_lyrics: Vec::new(),
            last_translated_key: String::new(),
            live_lensing_fallback: false,
            drag_move_start_x: None,
            agent_bridge: crate::system::agent_bridge::AgentBridge::new(),
            input_hook: crate::system::input_hook::SharedInputHook::new(),
            app_category: crate::system::app_context::AppCategory::General,
            eye_break_accum_secs: 0.0,
            eye_break_active_rem: 0.0,
            eye_break_phase_t: 0.0,
            teleprompter_open: false,
            teleprompter_playing: true,
            teleprompter_scroll: 0.0,
            prev_cam_active: false,
            last_usb_hud: None,
            notif_mirror: crate::system::notifications::NotificationMirror::new(),
            download_watcher: crate::system::downloads::DownloadWatcher::new(),
            active_download: None,
            mech_seed: 1,
            last_osd_token: None,
        };
        app.refresh_weather();
        app.refresh_rates();
        app.refresh_radios();
        app.refresh_audio_devices();
        // Lazily index Start Menu apps in background for instant Mini Spotlight search
        let tx = app.bg_tx.clone();
        std::thread::spawn(move || {
            let apps = index_installed_apps();
            let _ = tx.send(BgResult::AppsIndexed(apps));
        });
        app
    }

    pub fn s(&self) -> Strings {
        Strings::of(self.config.language)
    }

    pub fn set_expanded(&mut self, expand: bool) {
        self.expanded = expand;
        self.last_active_at = Instant::now();
        if !expand {
            self.opened_via_hover = false;
            self.active_input = ActiveInput::None;
            self.dragging_volume = false;
            self.dragging_brightness = false;
            self.active_qr = None;
            if self.camera.is_open() {
                self.camera.close();
                self.mirror_bmp = None;
            }
        }
        self.sync_targets();
    }

    pub fn switch_to_tab(&mut self, next_tab: NotchTab) {
        if self.active_tab == next_tab {
            return;
        }
        let ord = |t: NotchTab| -> i32 {
            match t {
                NotchTab::Media => 0,
                NotchTab::Widgets => 1,
                NotchTab::Today => 2,
                NotchTab::Shelf => 3,
                NotchTab::Quick => 4,
                NotchTab::Control => 5,
            }
        };
        let dir = if ord(next_tab) >= ord(self.active_tab) { 1.0 } else { -1.0 };
        self.active_tab = next_tab;
        self.tab_slide_x.value = dir * 24.0;
        self.tab_slide_x.set_target(0.0);
        self.tab_fade.value = 0.32;
        self.tab_fade.set_target(1.0);
        if next_tab == NotchTab::Control {
            self.refresh_audio_devices();
        }
        if next_tab == NotchTab::Quick {
            self.flash_iridescent(1800);
        }
        self.sync_targets();
    }

    pub fn cycle_primary_tab(&mut self, step: i32) {
        let cur = NotchTab::PRIMARY
            .iter()
            .position(|&t| t == self.active_tab)
            .unwrap_or(0) as i32;
        let len = NotchTab::PRIMARY.len() as i32;
        let next_idx = ((cur + step) % len + len) % len;
        let target = NotchTab::PRIMARY[next_idx as usize];
        self.switch_to_tab(target);
    }

    pub fn flash_iridescent(&mut self, ms: u64) {
        if self.config.iridescent_rim {
            self.iridescent_until = Some(Instant::now() + Duration::from_millis(ms));
        }
    }

    pub fn open_tab(&mut self, tab: NotchTab, focus_input: bool) {
        self.switch_to_tab(tab);
        self.expanded = true;
        self.opened_via_hover = false;
        if focus_input && tab == NotchTab::Quick {
            self.active_input = ActiveInput::QuickPrompt;
        }
        if tab == NotchTab::Control {
            self.refresh_audio_devices();
        }
        self.sync_targets();
    }

    pub fn show_toast(&mut self, title: impl Into<String>, body: impl Into<String>, copy_text: Option<String>, secs: u64) {
        self.show_toast_ext(title, body, copy_text, false, secs);
    }

    pub fn show_toast_ext(
        &mut self,
        title: impl Into<String>,
        body: impl Into<String>,
        copy_text: Option<String>,
        can_pin_snip: bool,
        secs: u64,
    ) {
        self.toast = Some(ToastBanner {
            title: title.into(),
            body: body.into(),
            copy_text,
            can_pin_snip,
            expires_at: Instant::now() + Duration::from_secs(secs),
        });
        self.flash_iridescent(2000);
        self.sync_targets();
    }

    /// Lock-free (<5ns) sync from event-driven WASAPI VolumeMonitor!
    /// Returns true if volume/mute changed so the caller can immediately render.
    pub fn sync_external_volume(&mut self) -> bool {
        let (v, m, seq, ext_seq) = self.volume_monitor.snapshot();
        if seq == self.last_vol_seq && ext_seq == self.last_vol_ext_seq {
            return false;
        }
        let external_event = ext_seq != self.last_vol_ext_seq;
        self.last_vol_seq = seq;
        self.last_vol_ext_seq = ext_seq;
        if self.dragging_volume {
            return false;
        }
        let changed = (v - self.volume).abs() > 0.001 || m != self.muted;
        self.volume = v;
        self.volume_bar.target = v;
        self.muted = m;
        if external_event && !self.expanded {
            self.brightness_hud_until = None;
            self.volume_hud_until = Some(Instant::now() + Duration::from_millis(1600));
            self.sync_targets();
        }
        changed || external_event
    }

    /// Adjusts system master volume via mouse wheel on the collapsed notch & triggers the Alcove-style HUD pill!
    pub fn adjust_volume_step(&mut self, delta: f32) {
        self.volume = (self.volume + delta).clamp(0.0, 1.0);
        self.volume_bar.target = self.volume;
        self.volume_monitor.set_volume(self.volume);
        if self.volume > 0.0 && self.muted {
            self.muted = false;
            self.volume_monitor.set_mute(false);
        }
        self.brightness_hud_until = None;
        self.volume_hud_until = Some(Instant::now() + Duration::from_millis(1600));
        self.sync_targets();
    }

    /// Adjusts screen brightness via Shift+Scroll over collapsed notch & shows the golden Brightness HUD pill!
    pub fn adjust_brightness_step(&mut self, delta: i32) {
        let next = (self.brightness as i32 + delta).clamp(5, 100) as u32;
        self.brightness = next;
        set_monitor_brightness(next);
        self.volume_hud_until = None;
        self.brightness_hud_until = Some(Instant::now() + Duration::from_millis(1800));
        self.sync_targets();
    }

    pub fn is_morphing(&self) -> bool {
        self.width_spring.is_moving()
            || self.height_spring.is_moving()
            || self.content_alpha.is_moving()
    }

    pub fn effective_lyrics_pos_ms(&self) -> i64 {
        (self.media_snap.live_position_ms()
            + LYRIC_VISUAL_LEAD_MS
            + self.lyrics_offset_ms
            + self.config.media.global_lyrics_offset_ms)
            .max(0)
    }

    /// `#16` Requests a cached one-shot batch translation for synced lyrics when enabled.
    pub fn trigger_lyrics_translation_if_needed(&mut self) {
        if !self.config.media.dual_lang_lyrics || !self.lyrics_track.is_synced() {
            return;
        }
        let target = self.config.media.dual_lang_target.clone();
        let req_key = format!("{}|{target}", self.lyrics_track.track_key);
        if self.last_translated_key == req_key {
            return;
        }
        self.last_translated_key = req_key.clone();
        self.translated_lyrics.clear();
        let lines: Vec<String> = self.lyrics_track.synced.iter().map(|l| l.text.clone()).collect();
        let tx = self.bg_tx.clone();
        let is_id = self.config.language == Language::Id;
        std::thread::spawn(move || {
            if let Ok(tr) = crate::services::translate::translate_lyrics_cached(&req_key, &target, &lines, is_id) {
                let _ = tx.send(BgResult::LyricsTranslated { track_key: req_key, lines: tr });
            }
        });
    }

    /// `#10` Triggers a temporary 4-second weather particle preview ("rain" | "snow" | "storm").
    pub fn trigger_weather_preview(&mut self, kind: &str) {
        self.weather_fx_preview = Some((kind.to_string(), Instant::now() + Duration::from_secs(4)));
        self.flash_iridescent(900);
    }

    /// `#17` Applies current config mixer levels (respecting `ambient_pause_on_media`).
    pub fn sync_ambient_mixer(&mut self) {
        if self.config.media.ambient_pause_on_media
            && self.media_snap.has_session
            && self.media_snap.is_playing
        {
            self.ambient.set_mixer_levels([0.0; 8], 0.0);
        } else {
            self.ambient.set_mixer_levels(
                self.config.media.ambient_levels,
                self.config.media.ambient_master,
            );
        }
    }

    pub fn active_collapsed_lyric(&self) -> Option<(&str, f32)> {
        if !self.config.auto_lyrics
            || !self.media_snap.has_session
            || !self.media_snap.is_playing
            || !self.lyrics_track.is_synced()
        {
            return None;
        }
        let pos_ms = self.effective_lyrics_pos_ms();
        let lw = self.lyrics_track.window_karaoke(pos_ms, self.media_snap.duration_ms);
        if lw.in_intro {
            return None;
        }
        let trimmed = lw.cur.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some((trimmed, lw.line_progress))
        }
    }

    pub fn trigger_lyrics_fetch(&mut self) {
        if self.media_snap.title.is_empty() {
            return;
        }
        let s = self.s();
        self.last_lyrics_key = self.media_snap.track_key.clone();
        self.lyrics_track = LyricsTrack {
            track_key: self.media_snap.track_key.clone(),
            status: s.fetching_lyrics().into(),
            ..Default::default()
        };
        let tx = self.bg_tx.clone();
        let k = self.media_snap.track_key.clone();
        let title = self.media_snap.title.clone();
        let artist = self.media_snap.artist.clone();
        let dur_ms = self.media_snap.duration_ms;
        let is_id = self.config.language == Language::Id;
        std::thread::spawn(move || {
            let res = lyrics::fetch_lyrics(k, &title, &artist, dur_ms, is_id);
            let _ = tx.send(BgResult::Lyrics(res));
        });
    }

    pub fn expanded_target_size(&self) -> (f32, f32) {
        if !self.config.adaptive_morph {
            return (EXPANDED_W, EXPANDED_H);
        }
        if self.camera.is_open() {
            return (648.0, 296.0);
        }
        if self.active_qr.is_some() {
            return (560.0, 272.0);
        }
        match self.active_tab {
            NotchTab::Media => (648.0, 286.0),
            NotchTab::Widgets => (664.0, 304.0),
            NotchTab::Today => (676.0, 304.0),
            NotchTab::Shelf => (656.0, 298.0),
            NotchTab::Quick => {
                if self.quick_mode == QuickMode::Search
                    && self.spotlight_results.is_empty()
                    && self.quick_output.is_empty()
                {
                    (576.0, 224.0)
                } else {
                    (616.0, 292.0)
                }
            }
            NotchTab::Control => (648.0, 310.0),
        }
    }

    pub fn has_dual_live_activity(&self) -> bool {
        self.config.split_island
            && !self.expanded
            && !self.drag_hovering
            && self.toast.is_none()
            && self.media_snap.has_session
            && self.media_snap.is_playing
            && (self.quick_timer_running || self.pomodoro.running)
    }

    pub fn has_live_activity(&self) -> bool {
        (self.media_snap.has_session && self.media_snap.is_playing)
            || self.quick_timer_running
            || self.pomodoro.running
            || self.drag_hovering
            || self.toast.is_some()
            || self.volume_hud_until.map(|t| Instant::now() < t).unwrap_or(false)
            || self.brightness_hud_until.map(|t| Instant::now() < t).unwrap_or(false)
            || self.lock_hud.as_ref().map(|(_, _, t)| Instant::now() < *t).unwrap_or(false)
            || self.track_peek_until.map(|t| Instant::now() < t).unwrap_or(false)
    }

    /// `#19` Awards Tamagotchi XP and levels up automatically with particle burst & toast.
    pub fn award_xp(&mut self, amount: u64) {
        if !self.config.mascot.xp_enabled {
            return;
        }
        self.data.mascot_xp = self.data.mascot_xp.saturating_add(amount);
        let new_level = ((self.data.mascot_xp / 100) as u32 + 1).max(1);
        if new_level > self.data.mascot_level {
            self.data.mascot_level = new_level;
            self.mascot.pet();
            self.spawn_milestone_burst(rgba(168, 118, 255, 1.0));
            let s = self.s();
            self.show_toast(
                if s.id { "Xure Bot Naik Level!" } else { "Xure Bot Leveled Up!" },
                format!("Level {new_level}"),
                None,
                4,
            );
        }
        self.data.save();
    }

    /// `#23` Triggers a simulated AI Agent approval request for testing from Settings.
    pub fn simulate_agent_approval(&mut self) {
        let st = self.agent_bridge.simulate_approval();
        if self.config.live.ai_agent_chime {
            play_notification_chime();
        }
        self.flash_iridescent(4000);
        self.show_toast(
            format!("{} · {}", st.source, if self.s().id { "Butuh Izin" } else { "Approval Needed" }),
            st.title,
            None,
            8,
        );
    }

    /// `#24` Handles `WM_DEVICECHANGE` arrival/removal with 350ms debounce.
    pub fn on_usb_device_change(&mut self, arrived: bool) {
        if !self.config.live.usb_hud_enabled {
            return;
        }
        if self.last_usb_hud.map(|t| t.elapsed().as_millis() < 350).unwrap_or(false) {
            return;
        }
        self.last_usb_hud = Some(Instant::now());
        let s = self.s();
        let title = match (arrived, s.id) {
            (true, true) => "Perangkat Terhubung",
            (true, false) => "Device Connected",
            (false, true) => "Perangkat Dilepas",
            (false, false) => "Device Removed",
        };
        let body = if arrived {
            if s.id { "USB / Audio / Periferal terdeteksi" } else { "USB / Audio / Peripheral detected" }
        } else if s.id {
            "Perangkat telah terputus dengan aman"
        } else {
            "Device safely disconnected"
        };
        self.show_toast(title, body, None, self.config.live.usb_hud_duration_secs as u64);
        if arrived {
            self.mascot.on_charger_plugged();
            self.flash_iridescent(1400);
        }
    }

    /// `#28` Starts or skips the Eye-Break 20-20-20 breathing guide.
    pub fn trigger_eye_break_now(&mut self) {
        self.eye_break_accum_secs = 0.0;
        self.eye_break_active_rem = self.config.live.eye_break_duration_secs as f32;
        self.eye_break_phase_t = 0.0;
        if self.config.live.eye_break_chime {
            play_notification_chime();
        }
        self.sync_targets();
    }

    pub fn skip_eye_break(&mut self) {
        self.eye_break_active_rem = 0.0;
        self.eye_break_accum_secs = 0.0;
        self.sync_targets();
    }

    /// `#27` Loads saved teleprompter script (falls back to `%LOCALAPPDATA%\Xure\teleprompter.txt`).
    pub fn current_teleprompter_script(&self) -> String {
        if !self.data.teleprompter_text.trim().is_empty() {
            return self.data.teleprompter_text.clone();
        }
        let path = crate::config::data_dir().join("teleprompter.txt");
        std::fs::read_to_string(path).unwrap_or_else(|_| {
            if self.s().id {
                "Selamat datang! Edit file teleprompter.txt di folder data Xure untuk menampilkan skrip kamu tepat di bawah webcam."
            } else {
                "Welcome! Edit teleprompter.txt inside Xure's data folder to scroll your script right beneath your webcam."
            }
            .to_string()
        })
    }

    pub fn apply_spring_preset(&mut self) {
        let (stiff, damp) = self.config.motion.spring_preset.size_params();
        self.width_spring.stiffness = (stiff * 1.18).clamp(160.0, 480.0);
        self.width_spring.damping = damp;
        self.height_spring.stiffness = stiff;
        self.height_spring.damping = damp;
    }

    pub fn toggle_privacy_mask(&mut self) {
        if !self.config.privacy.boss_key_enabled {
            return;
        }
        self.privacy_masked = !self.privacy_masked;
        let s = self.s();
        self.show_toast(
            if self.privacy_masked { s.privacy_masked_label() } else if s.id { "Mode Privasi Dimatikan" } else { "Privacy Mode Off" },
            if self.privacy_masked { "Ctrl+Alt+H" } else { "" },
            None,
            3,
        );
        self.sync_targets();
    }

    pub fn spawn_milestone_burst(&mut self, color: D2D1_COLOR_F) {
        if !self.config.motion.particles_enabled
            || self.config.motion.reduce_motion
            || self.perf_throttled
        {
            return;
        }
        let pill = self.current_pill_rect();
        let cnt = self.config.motion.particle_density.count();
        self.motion_fx.spawn_burst(pill.x + pill.w * 0.5, pill.y + pill.h * 0.45, cnt, color);
    }

    pub fn preview_fx_burst(&mut self) {
        let pill = self.current_pill_rect();
        let accent = self.album_accent.unwrap_or(rgba(64, 156, 255, 1.0));
        self.motion_fx.spawn_ripple(
            pill.x + pill.w * 0.5,
            pill.y + pill.h * 0.5,
            (pill.w * 0.45).max(54.0) * self.config.motion.ripple_radius_pct,
            D2D1_COLOR_F { a: self.config.motion.ripple_opacity, ..accent },
        );
        self.motion_fx.spawn_burst(
            pill.x + pill.w * 0.5,
            pill.y + pill.h * 0.5,
            self.config.motion.particle_density.count(),
            accent,
        );
        self.press_pulse.value = 0.96;
        self.press_pulse.target = 1.0;
        self.flash_iridescent(1400);
    }

    fn effective_motion_enabled(&self) -> bool {
        !self.config.motion.reduce_motion && !self.perf_throttled
    }

    pub fn sync_targets(&mut self) {
        self.apply_spring_preset();
        let dual = self.has_dual_live_activity();
        self.split_bubble_spring.set_target(if dual { 1.0 } else { 0.0 });

        // Ensure `sync_targets` sizes comfortably during Eye-Break breathing overlay
        if self.expanded {
            let (tw, th) = self.expanded_target_size();
            self.width_spring.set_target(tw);
            self.height_spring.set_target(th);
            self.content_alpha.set_target(1.0);
        } else if self.eye_break_active_rem > 0.0 {
            self.width_spring.set_target(320.0);
            self.height_spring.set_target(74.0);
            self.content_alpha.set_target(0.0);
        } else if self.drag_hovering {
            self.width_spring.set_target(424.0);
            self.height_spring.set_target(96.0);
            self.content_alpha.set_target(0.0);
        } else if self.toast.is_some() {
            self.width_spring.set_target(TOAST_W + 24.0);
            self.height_spring.set_target(TOAST_H);
            self.content_alpha.set_target(0.0);
        } else if self.volume_hud_until.map(|t| Instant::now() < t).unwrap_or(false)
            || self.brightness_hud_until.map(|t| Instant::now() < t).unwrap_or(false)
            || self.lock_hud.as_ref().map(|(_, _, t)| Instant::now() < *t).unwrap_or(false)
        {
            self.width_spring.set_target(COLLAPSED_HUD_W);
            self.height_spring.set_target(COLLAPSED_HUD_H);
            self.content_alpha.set_target(0.0);
        } else if self.track_peek_until.map(|t| Instant::now() < t).unwrap_or(false)
            && self.media_snap.has_session
            && !self.media_snap.title.is_empty()
        {
            self.width_spring.set_target(COLLAPSED_PEEK_W);
            self.height_spring.set_target(COLLAPSED_PEEK_H);
            self.content_alpha.set_target(0.0);
        } else if self.config.auto_hide_strip && !self.strip_revealed {
            self.width_spring.set_target(STRIP_W);
            self.height_spring.set_target(STRIP_H);
            self.content_alpha.set_target(0.0);
        } else {
            let sz_scale = self.config.notch_size.width_scale();
            let ch = self.config.notch_size.collapsed_height();
            let w = if let Some((lyric, _)) = self.active_collapsed_lyric() {
                let chars = lyric.chars().count() as f32;
                let text_w = (chars * 6.4 + 14.0).clamp(110.0, 232.0) * sz_scale;
                let mascot_w = if self.config.idle_eyes { 28.0 * sz_scale } else { 0.0 };
                (text_w + 124.0 * sz_scale + mascot_w).clamp(248.0, 412.0)
            } else if self.media_snap.has_session && self.media_snap.is_playing {
                (COLLAPSED_MEDIA_W * sz_scale).clamp(256.0, 360.0)
            } else if self.config.idle_eyes {
                let has_left_activity = self.quick_timer_running
                    || self.pomodoro.running
                    || self.sys_metrics.net_down_bps >= 200 * 1024;
                let base_w = if has_left_activity { COLLAPSED_ACTIVE_IDLE_W } else { COLLAPSED_W };
                (base_w * sz_scale).clamp(108.0, 256.0)
            } else {
                let has_left_activity = self.quick_timer_running
                    || self.pomodoro.running
                    || self.sys_metrics.net_down_bps >= 200 * 1024;
                let base_w = if has_left_activity { 198.0 } else { COLLAPSED_COMPACT_W };
                (base_w * sz_scale).clamp(96.0, 224.0)
            };
            self.width_spring.set_target(w);
            self.height_spring.set_target(ch);
            self.content_alpha.set_target(0.0);
        }
    }

    pub fn current_pill_rect(&self) -> RectF {
        let w = self.width_spring.value.clamp(96.0, 696.0);
        let h = self.height_spring.value.clamp(4.0, 326.0);
        let is_strip = !self.expanded && h <= 12.0;
        let y = self.config.notch_style.top_offset(is_strip);
        let split_shift = if !self.expanded {
            self.split_bubble_spring.value * 40.0
        } else {
            0.0
        };
        let x = ((WINDOW_CANVAS_W as f32) - w) * 0.5 - split_shift;
        RectF::new(x, y, w, h)
    }

    pub fn refresh_audio_devices(&mut self) {
        let tx = self.bg_tx.clone();
        std::thread::spawn(move || {
            let outs = list_audio_outputs();
            let sess = list_app_audio_sessions();
            let _ = tx.send(BgResult::AudioOutputs(outs));
            let _ = tx.send(BgResult::AppSessions(sess));
        });
    }

    pub fn refresh_weather(&mut self) {
        let tx = self.bg_tx.clone();
        let city = self.config.city.name.clone();
        let lat = self.config.city.lat;
        let lon = self.config.city.lon;
        let tz = self.config.city.tz_offset_hours;
        self.last_weather_fetch = Some(Instant::now());
        std::thread::spawn(move || {
            if let Ok(w) = weather::fetch_weather(&city, lat, lon, tz) {
                let _ = tx.send(BgResult::Weather(w));
            }
        });
    }

    pub fn refresh_rates(&mut self) {
        let tx = self.bg_tx.clone();
        self.last_rates_fetch = Some(Instant::now());
        std::thread::spawn(move || {
            if let Ok(r) = crate::services::currency::fetch_exchange_rates() {
                let _ = tx.send(BgResult::Rates(r));
            }
        });
    }

    pub fn refresh_radios(&mut self) {
        let tx = self.bg_tx.clone();
        std::thread::spawn(move || {
            let r = query_radios();
            let _ = tx.send(BgResult::Radios(r));
        });
    }

    pub fn recompute_prayer(&mut self) {
        let now = LocalDateTime::now();
        self.prayer_times = compute_prayer_times(
            now.year,
            now.month,
            now.day,
            self.config.city.lat,
            self.config.city.lon,
            self.config.city.tz_offset_hours,
            self.config.prayer_method,
        );
    }

    pub fn on_clipboard_text(&mut self, text: String) {
        let clean = text.trim();
        if clean.is_empty() {
            return;
        }
        let clean = clean.to_string();
        let hex_color = parse_color_preview(&clean);
        if let Some(pos) = self.clipboard_history.iter().position(|e| e.image_bgra.is_none() && e.text == clean) {
            let pinned = self.clipboard_history[pos].pinned;
            self.clipboard_history.remove(pos);
            self.clipboard_history.insert(
                0,
                ClipboardEntry {
                    text: clean,
                    pinned,
                    hex_color,
                    image_bgra: None,
                },
            );
        } else {
            self.clipboard_history.insert(
                0,
                ClipboardEntry {
                    text: clean,
                    pinned: false,
                    hex_color,
                    image_bgra: None,
                },
            );
            self.trim_clipboard_history();
        }
    }

    pub fn on_clipboard_image(&mut self, w: u32, h: u32, bgra: Vec<u8>) {
        let label = format!("🖼 {}×{} px", w, h);
        // Avoid consecutive duplicate image entries of identical dimensions & sample byte checksum
        if let Some(first) = self.clipboard_history.first() {
            if let Some(ref prev_img) = first.image_bgra {
                if prev_img.0 == w && prev_img.1 == h && prev_img.2.get(0..32) == bgra.get(0..32) {
                    return;
                }
            }
        }
        self.clipboard_history.insert(
            0,
            ClipboardEntry {
                text: label,
                pinned: false,
                hex_color: None,
                image_bgra: Some(Arc::new((w, h, bgra))),
            },
        );
        self.trim_clipboard_history();
    }

    fn trim_clipboard_history(&mut self) {
        while self.clipboard_history.len() > 24 {
            if let Some(idx) = self.clipboard_history.iter().rposition(|e| !e.pinned) {
                self.clipboard_history.remove(idx);
            } else {
                break;
            }
        }
    }

    pub fn add_shelf_files(&mut self, paths: Vec<String>) {
        let mut added = 0usize;
        for p in paths {
            if self.data.shelf_files.iter().any(|f| f.path.eq_ignore_ascii_case(&p)) {
                continue;
            }
            let meta_size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            let name = std::path::Path::new(&p)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.clone());
            self.data.shelf_files.insert(
                0,
                ShelfFile {
                    path: p,
                    name,
                    size_bytes: meta_size,
                },
            );
            added += 1;
        }
        if added > 0 {
            self.data.shelf_files.truncate(20);
            self.data.save();
            self.mascot.pet();
            self.open_tab(NotchTab::Shelf, false);
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        hwnd: windows::Win32::Foundation::HWND,
        cursor_screen: (i32, i32),
        anchor_screen: (f32, f32),
    ) -> bool {
        let mut dirty = self.sync_external_volume();
        let s = self.s();

        while let Ok(msg) = self.bg_rx.try_recv() {
            dirty = true;
            match msg {
                BgResult::Lyrics(track) => {
                    if track.track_key == self.last_lyrics_key {
                        let saved_off = self.lyrics_offsets.get(&track.track_key).copied().unwrap_or(0);
                        self.lyrics_track = track;
                        self.last_lyric_idx = 0;
                        self.lyrics_offset_ms = saved_off;
                        self.plain_lyrics_scroll = 0;
                        self.lyrics_scroll.value = 0.0;
                        self.lyrics_scroll.target = 0.0;
                        self.translated_lyrics.clear();
                        self.last_translated_key.clear();
                        self.trigger_lyrics_translation_if_needed();
                        self.sync_targets();
                    }
                }
                BgResult::LyricsTranslated { track_key, lines } => {
                    if track_key == self.last_translated_key {
                        self.translated_lyrics = lines;
                    }
                }
                BgResult::Weather(w) => self.weather = w,
                BgResult::Rates(r) => self.rates = r,
                BgResult::Radios(r) => self.radios = r,
                BgResult::Brightness(b) => {
                    if !self.dragging_brightness {
                        self.brightness = b;
                    }
                }
                BgResult::BtBatteries(list) => {
                    // Detect newly connected Bluetooth device with battery & trigger AirPods-style popup!
                    for (name, pct) in &list {
                        if !self.bt_batteries.iter().any(|(n, _)| n == name) {
                            self.show_toast(s.bt_connected(), format!("{name} · {pct}%"), None, 5);
                            self.mascot.pet();
                            break;
                        }
                    }
                    self.bt_batteries = list;
                }
                BgResult::AudioOutputs(outs) => {
                    self.audio_outputs = outs;
                }
                BgResult::AppSessions(sess) => {
                    self.app_sessions = sess;
                }
                BgResult::AppsIndexed(apps) => {
                    self.installed_apps = apps;
                }
                BgResult::TranslateAnswer(res) => {
                    self.quick_loading = false;
                    match res {
                        Ok(ans) => self.quick_output = ans,
                        Err(e) => self.quick_output = format!("Error: {e}"),
                    }
                    self.sync_targets();
                }
                BgResult::OcrDone(res) => match res {
                    Ok(txt) if !txt.trim().is_empty() => {
                        write_clipboard_text(hwnd, &txt);
                        self.on_clipboard_text(txt.clone());
                        self.show_toast(s.toast_ocr_copied(), txt.replace('\n', " "), Some(txt), 7);
                    }
                    Ok(_) => self.show_toast("Smart OCR", s.toast_ocr_empty(), None, 4),
                    Err(e) => self.show_toast("Smart OCR", e, None, 5),
                },
                BgResult::SnipDone { res, pinned_bgra } => {
                    self.last_snip_bgra = pinned_bgra;
                    match res {
                        Ok(path) => self.show_toast_ext(
                            s.toast_snip_saved(),
                            path.clone(),
                            Some(path),
                            self.last_snip_bgra.is_some(),
                            7,
                        ),
                        Err(e) => self.show_toast(s.tool_snip(), e, None, 4),
                    }
                }
                BgResult::ColorPicked { formatted, hex, rgb } => {
                    write_clipboard_text(hwnd, &formatted);
                    self.on_clipboard_text(formatted.clone());
                    self.data.recent_colors.retain(|c| !c.eq_ignore_ascii_case(&hex));
                    self.data.recent_colors.insert(0, hex.clone());
                    self.data.recent_colors.truncate(8);
                    self.data.save();
                    self.show_toast(
                        s.toast_color_copied(),
                        format!("{formatted}   ·   rgb({}, {}, {})", rgb.0, rgb.1, rgb.2),
                        Some(formatted),
                        6,
                    );
                }
                BgResult::ShelfOpDone { title, body, added_path, copy_text } => {
                    if let Some(p) = added_path {
                        self.add_shelf_files(vec![p]);
                    }
                    self.show_toast(title, body, copy_text, 4);
                }
            }
        }

        if let Some(ref t) = self.toast {
            if Instant::now() >= t.expires_at {
                self.toast = None;
                self.sync_targets();
                dirty = true;
            }
        }

        if let Some(until) = self.volume_hud_until {
            if Instant::now() >= until {
                self.volume_hud_until = None;
                self.sync_targets();
                dirty = true;
            }
        }
        if let Some(until) = self.brightness_hud_until {
            if Instant::now() >= until {
                self.brightness_hud_until = None;
                self.sync_targets();
                dirty = true;
            }
        }
        if let Some(until) = self.track_peek_until {
            if Instant::now() >= until {
                self.track_peek_until = None;
                self.sync_targets();
                dirty = true;
            }
        }
        if let Some((_, _, until)) = self.lock_hud {
            if Instant::now() >= until {
                self.lock_hud = None;
                self.sync_targets();
                dirty = true;
            }
        }

        // Caps Lock / Num Lock instant HUD detection (zero-cost Win32 key state read)
        let (caps_now, num_now) = get_lock_key_states();
        if caps_now != self.caps_state {
            self.caps_state = caps_now;
            if !self.expanded {
                self.lock_hud = Some(("CAPS LOCK".into(), caps_now, Instant::now() + Duration::from_millis(1500)));
                self.sync_targets();
                dirty = true;
            }
        } else if num_now != self.num_state {
            self.num_state = num_now;
            if !self.expanded {
                self.lock_hud = Some(("NUM LOCK".into(), num_now, Instant::now() + Duration::from_millis(1500)));
                self.sync_targets();
                dirty = true;
            }
        }

        // Tick 1-click Quick Timer
        if self.quick_timer_running {
            let el = self.quick_timer_tick.elapsed().as_secs() as u32;
            if el >= 1 {
                self.quick_timer_tick = Instant::now();
                dirty = true;
                if el >= self.quick_timer_rem {
                    self.quick_timer_rem = 0;
                    self.quick_timer_running = false;
                    play_notification_chime();
                    self.mascot.pet();
                    self.show_toast(s.toast_timer_done(), s.quick_timer(), None, 6);
                } else {
                    self.quick_timer_rem -= el;
                }
            }
        }

        // Poll Bluetooth peripheral batteries cleanly on background thread every 8 seconds
        if self.last_bt_poll.elapsed().as_secs() >= 8 {
            self.last_bt_poll = Instant::now();
            let tx = self.bg_tx.clone();
            std::thread::spawn(move || {
                let list = query_bluetooth_batteries();
                let _ = tx.send(BgResult::BtBatteries(list));
            });
        }

        // Poll SMTC media snapshot
        let new_media = self.media.snapshot();
        let track_switched = new_media.track_key != self.media_snap.track_key && !new_media.title.is_empty();
        let media_changed = new_media.track_key != self.media_snap.track_key
            || new_media.is_playing != self.media_snap.is_playing
            || new_media.has_session != self.media_snap.has_session;
        if track_switched {
            self.track_seen_at = Instant::now();
        }
        if track_switched && !self.expanded && new_media.is_playing {
            // Alcove / DynamicLake style Track-Change Peek banner for 3.2s!
            self.track_peek_until = Some(Instant::now() + Duration::from_millis(3200));
        }
        // Wait up to 650ms on fresh YouTube track switch for Chrome SMTC to populate real EndTime (duration_ms),
        // AND re-fetch if a prior dur=0 fetch failed and real duration just arrived!
        let dur_ready = new_media.duration_ms > 5_000 || self.track_seen_at.elapsed().as_millis() >= 650;
        let need_fresh_fetch = new_media.track_key != self.last_lyrics_key && dur_ready;
        let need_dur_retry = new_media.track_key == self.last_lyrics_key
            && self.last_lyrics_dur_ms <= 5_000
            && new_media.duration_ms > 5_000
            && !self.lyrics_track.is_synced();
        if (self.config.auto_lyrics || self.show_lyrics)
            && !new_media.title.is_empty()
            && (need_fresh_fetch || need_dur_retry)
        {
            self.last_lyrics_key = new_media.track_key.clone();
            self.last_lyrics_dur_ms = new_media.duration_ms;
            self.lyrics_track = LyricsTrack {
                track_key: new_media.track_key.clone(),
                status: s.fetching_lyrics().into(),
                ..Default::default()
            };
            let tx = self.bg_tx.clone();
            let k = new_media.track_key.clone();
            let title = new_media.title.clone();
            let artist = new_media.artist.clone();
            let dur_ms = new_media.duration_ms;
            let is_id = self.config.language == Language::Id;
            std::thread::spawn(move || {
                let res = lyrics::fetch_lyrics(k, &title, &artist, dur_ms, is_id);
                let _ = tx.send(BgResult::Lyrics(res));
            });
        }
        self.media_snap = new_media;
        if media_changed {
            self.sync_targets();
            dirty = true;
        }

        // Tick Pomodoro
        if let Some(done_mins) = self.pomodoro.tick() {
            dirty = true;
            play_notification_chime();
            if done_mins > 0 {
                let today = LocalDateTime::now().date_key();
                if self.data.focus_date != today {
                    self.data.focus_date = today;
                    self.data.focus_minutes_today = 0;
                    self.data.focus_sessions_today = 0;
                }
                self.data.focus_minutes_today += done_mins;
                self.data.focus_sessions_today += 1;
                self.data.save();
                if self.config.motion.particle_pomodoro {
                    self.spawn_milestone_burst(rgba(255, 204, 72, 1.0));
                }
                self.award_xp(50);
                self.show_toast(
                    s.toast_pomo_done(),
                    format!("+{done_mins} {} · {}", if s.id { "mnt" } else { "min" }, s.focus_today()),
                    None,
                    6,
                );
            } else {
                self.show_toast(s.toast_break_done(), s.pomo_focus(), None, 5);
            }
        }

        // Periodic hardware & telemetry poll (every 2 seconds — deferred while morphing for 0 frame drops!)
        if !self.is_morphing() && self.last_hw_poll.elapsed().as_secs() >= 2 {
            self.last_hw_poll = Instant::now();
            let prev_bat = self.battery;
            let cur_bat = get_battery_status();
            // Dynamic Island Charger Plugged/Unplugged & Low Battery Alert!
            if cur_bat.has_battery && prev_bat.has_battery {
                if cur_bat.charging != prev_bat.charging {
                    let title = if cur_bat.charging { s.toast_charging() } else { s.toast_unplugged() };
                    self.show_toast(title, format!("{}%", cur_bat.percent), None, 4);
                    if cur_bat.charging {
                        self.mascot.on_charger_plugged();
                        if self.config.motion.particle_charger {
                            self.spawn_milestone_burst(rgba(52, 224, 148, 1.0));
                        }
                    }
                }
                if !cur_bat.charging && cur_bat.percent <= 20 && !self.low_battery_alerted {
                    self.low_battery_alerted = true;
                    play_notification_chime();
                    self.show_toast(s.toast_low_battery(), format!("{}%", cur_bat.percent), None, 6);
                } else if cur_bat.charging || cur_bat.percent > 24 {
                    self.low_battery_alerted = false;
                }
            }
            self.battery = cur_bat;
            self.perf_throttled = (self.config.privacy.auto_throttle_battery && cur_bat.battery_saver)
                || (self.config.privacy.auto_throttle_fullscreen && self.hidden_fullscreen);
            self.sys_metrics = self.telemetry.sample();
            // `#21` Context-Aware App Mood (every 2s — zero overhead when OFF)
            if self.config.mascot.app_mood_enabled {
                self.app_category = crate::system::app_context::foreground_app_category(hwnd);
            } else {
                self.app_category = crate::system::app_context::AppCategory::General;
            }
            // `#27` Notify once when webcam turns active
            if self.sys_metrics.cam_active && !self.prev_cam_active && self.config.live.teleprompter_auto_on_cam {
                self.show_toast(
                    if s.id { "Kamera Aktif · Teleprompter" } else { "Camera Active · Teleprompter" },
                    if s.id { "Ketik >prompter untuk buka skrip di bawah kamera" } else { "Run >prompter to open script under webcam" },
                    None,
                    5,
                );
            }
            self.prev_cam_active = self.sys_metrics.cam_active;
            // `#26` Lightweight Downloads folder watcher (every 2s — zero overhead when OFF)
            let prev_dl = self.active_download.clone();
            self.active_download = self.download_watcher.poll(
                self.config.live.downloads_enabled,
                self.config.live.downloads_min_kb,
            );
            if let Some(ref dl) = self.active_download {
                if prev_dl.as_ref().map(|p| &p.path) != Some(&dl.path) {
                    let speed_txt = if dl.rate_bps > 0 {
                        format!(" · {}/s", fmt_bytes(dl.rate_bps))
                    } else {
                        String::new()
                    };
                    self.show_toast(
                        if s.id { "Mengunduh File" } else { "Downloading File" },
                        format!("{} ({}{speed_txt})", dl.name, fmt_bytes(dl.bytes)),
                        None,
                        4,
                    );
                }
            } else if let Some(done) = prev_dl {
                self.show_toast(
                    if s.id { "Unduhan Selesai" } else { "Download Complete" },
                    done.name,
                    None,
                    5,
                );
            }
            // `#23` Local AI Coding Agent JSON watcher (zero network!)
            if let Some(ev) = self.agent_bridge.poll(
                self.config.live.ai_agent_enabled,
                self.config.live.ai_agent_timeout_secs,
            ) {
                match ev.state {
                    crate::system::agent_bridge::AgentState::ApprovalNeeded => {
                        if self.config.live.ai_agent_chime {
                            play_notification_chime();
                        }
                        self.flash_iridescent(4000);
                        self.show_toast(
                            format!("{} · {}", ev.source, if s.id { "Butuh Izin" } else { "Approval Needed" }),
                            if ev.title.is_empty() { ev.detail } else { ev.title },
                            None,
                            10,
                        );
                        if self.config.live.ai_agent_auto_expand {
                            self.sync_targets();
                        }
                    }
                    crate::system::agent_bridge::AgentState::Done => {
                        self.spawn_milestone_burst(rgba(52, 224, 148, 1.0));
                        self.show_toast(
                            format!("{} · {}", ev.source, if s.id { "Selesai" } else { "Done" }),
                            ev.title,
                            None,
                            5,
                        );
                    }
                    crate::system::agent_bridge::AgentState::Error => {
                        self.show_toast(
                            format!("{} · Error", ev.source),
                            if ev.title.is_empty() { ev.detail } else { ev.title },
                            None,
                            6,
                        );
                    }
                    _ => {}
                }
            }
            if self.expanded && self.active_tab == NotchTab::Control && !self.dragging_brightness {
                let tx = self.bg_tx.clone();
                let refresh_mixer = self.show_app_mixer || self.audio_outputs.is_empty();
                std::thread::spawn(move || {
                    if let Some(b) = get_monitor_brightness() {
                        let _ = tx.send(BgResult::Brightness(b));
                    }
                    if refresh_mixer {
                        let _ = tx.send(BgResult::AudioOutputs(list_audio_outputs()));
                        let _ = tx.send(BgResult::AppSessions(list_app_audio_sessions()));
                    }
                });
            }
            if self.last_weather_fetch.map(|t| t.elapsed().as_secs() > 1800).unwrap_or(true) {
                self.refresh_weather();
            }
            if self.last_rates_fetch.map(|t| t.elapsed().as_secs() > 3600).unwrap_or(true) {
                self.refresh_rates();
            }
            let now = LocalDateTime::now();
            let cur_min = now.minutes_since_midnight();
            let list = if s.id { self.prayer_times.entries() } else { self.prayer_times.entries_en() };
            for (name, pmin) in list {
                let key = format!("{}:{name}", now.date_key());
                if cur_min == pmin && self.last_notified_prayer != key {
                    self.last_notified_prayer = key;
                    if self.config.prayer_sound {
                        play_notification_chime();
                    }
                    self.show_toast(
                        format!("{} · {name}", s.prayer_title()),
                        format!("{} · {}", format_mins(pmin), self.config.city.name),
                        None,
                        10,
                    );
                }
            }
            dirty = true;
        }

        // Activate real WASAPI loopback capture ONLY while music is actively playing & visualizer is ON (0% idle CPU)
        if self.config.media.ambient_pause_on_media
            && self.config.media.ambient_levels.iter().any(|&v| v > 0.005)
        {
            self.sync_ambient_mixer();
        }
        let viz_on = if self.expanded {
            self.config.media.viz_expanded != crate::theme::VisualizerMode::Off
        } else {
            self.config.media.viz_collapsed != crate::theme::VisualizerMode::Off
        };
        let viz_needed = self.media_snap.has_session
            && self.media_snap.is_playing
            && !self.hidden_fullscreen
            && (!self.expanded || self.active_tab == NotchTab::Media)
            && (viz_on || self.config.motion.ripple_on_bass || self.config.idle_eyes);
        self.spectrum.set_active(viz_needed);
        if viz_needed {
            let raw_bands = self.spectrum.bands();
            let sens = self.config.media.viz_sensitivity;
            let sm = self.config.media.viz_smoothing.clamp(0.1, 0.92);
            for i in 0..NUM_BANDS {
                let target = (raw_bands[i] * sens).clamp(0.0, 1.0);
                self.spectrum_bands[i] = self.spectrum_bands[i] * sm + target * (1.0 - sm);
            }
            if matches!(
                self.config.media.player_skin,
                crate::theme::PlayerSkin::Vinyl
                    | crate::theme::PlayerSkin::Cassette
                    | crate::theme::PlayerSkin::HoloCd
            ) {
                self.vinyl_angle = (self.vinyl_angle + dt * 42.0) % 360.0;
            }
            // `#4` Optional bass-kick shockwave ripple
            self.bass_ripple_cd = (self.bass_ripple_cd - dt).max(0.0);
            let bass_lvl = (self.spectrum_bands[0] + self.spectrum_bands[1]) * 0.5;
            if self.config.motion.ripple_on_bass
                && self.effective_motion_enabled()
                && bass_lvl > 0.72
                && self.bass_ripple_cd <= 0.0
            {
                let pill = self.current_pill_rect();
                let col = self.album_accent.unwrap_or(rgba(64, 156, 255, 1.0));
                self.motion_fx.spawn_ripple(
                    pill.x + pill.w * 0.5,
                    pill.y + pill.h * 0.5,
                    (pill.w * 0.34).max(34.0) * self.config.motion.ripple_radius_pct,
                    D2D1_COLOR_F { a: self.config.motion.ripple_opacity * 0.75, ..col },
                );
                self.bass_ripple_cd = 0.42;
            }
        }

        if self.media_snap.has_session && self.media_snap.is_playing && self.lyrics_track.is_synced() {
            let lw = self
                .lyrics_track
                .window_karaoke(self.effective_lyrics_pos_ms(), self.media_snap.duration_ms);
            if lw.active_idx != self.last_lyric_idx {
                if lw.active_idx > self.last_lyric_idx && self.last_lyric_idx > 0 {
                    self.lyrics_scroll.value = 26.0;
                    self.lyrics_scroll.target = 0.0;
                }
                self.last_lyric_idx = lw.active_idx;
                if !self.expanded && self.config.auto_lyrics {
                    self.sync_targets();
                }
            }
        }

        // Smart 180ms Hover Delay so brushing past the Notch toward Chrome tabs doesn't accidentally pop it open!
        // Also respect post-Alt/Dodge cooldown so releasing Alt right over a Chrome tab doesn't snap the Notch open!
        let in_ghost_cooldown = self
            .ghost_cooldown_until
            .map(|u| Instant::now() < u)
            .unwrap_or(false);
        if !self.expanded && !self.ghost_mode && !in_ghost_cooldown && self.config.open_mode == OpenMode::Hover {
            if let Some(since) = self.hover_since {
                if since.elapsed().as_millis() >= HOVER_OPEN_DELAY_MS {
                    self.hover_since = None;
                    self.opened_via_hover = true;
                    self.set_expanded(true);
                    dirty = true;
                }
            }
        } else {
            self.hover_since = None;
        }

        // Detect collapsed sub-state switches for smooth internal crossfade!
        let cur_substate: u8 = if self.drag_hovering {
            6
        } else if self.toast.is_some() {
            5
        } else if self.volume_hud_until.map(|t| Instant::now() < t).unwrap_or(false) {
            4
        } else if self.brightness_hud_until.map(|t| Instant::now() < t).unwrap_or(false) {
            3
        } else if self.lock_hud.as_ref().map(|(_, _, t)| Instant::now() < *t).unwrap_or(false) {
            2
        } else if self.track_peek_until.map(|t| Instant::now() < t).unwrap_or(false) {
            1
        } else {
            0
        };
        if cur_substate != self.last_substate_id {
            self.last_substate_id = cur_substate;
            self.substate_fade.value = 0.25;
            self.substate_fade.set_target(1.0);
        }
        self.sync_targets();

        if let Some((_, until)) = self.weather_fx_preview {
            if Instant::now() >= until {
                self.weather_fx_preview = None;
                dirty = true;
            }
        }
        if let Some(until) = self.iridescent_until {
            if Instant::now() >= until {
                self.iridescent_until = None;
                dirty = true;
            }
        }

        let s1 = self.width_spring.step(dt);
        let s2 = self.height_spring.step(dt);
        let s3 = self.content_alpha.step(dt);
        let s4 = self.tab_pill_x.step(dt);
        let s5 = self.tab_pill_w.step(dt);
        let s6 = self.lyrics_scroll.step(dt);
        let s7 = self.volume_bar.step(dt);
        let s8 = self.tab_slide_x.step(dt);
        let s9 = self.tab_fade.step(dt);
        let s10 = self.widget_slide_x.step(dt);
        let s11 = self.substate_fade.step(dt);
        let s12 = self.split_bubble_spring.step(dt);
        let s13 = self.press_pulse.step(dt);
        let fx_active = self.motion_fx.step(dt);
        // `#18` / `#29` / `#31` Shared non-blocking keyboard hook coordinator (0 overhead when all 3 OFF!)
        let need_hook = self.config.mascot.bongo_enabled
            || self.config.tools.mech_sound_enabled
            || self.config.tools.keystroke_osd_enabled;
        self.input_hook.configure(
            need_hook,
            self.config.tools.keystroke_osd_enabled,
            self.config.tools.keystroke_osd_mode == crate::theme::OsdMode::ShortcutsOnly,
        );
        let (key_down, key_up) = self.input_hook.poll_pulses();
        if key_down > 0 {
            if self.config.mascot.bongo_enabled {
                let sweat = self.input_hook.rolling_wpm >= self.config.mascot.wpm_sweat_threshold;
                self.mascot.on_key_pulse(self.config.mascot.bongo_style, sweat);
                dirty = true;
            }
            if self.config.tools.mech_sound_enabled {
                self.mech_seed = self.mech_seed.wrapping_add(1);
                crate::system::mech_sound::play_mech_click(
                    self.config.tools.mech_profile,
                    self.config.tools.mech_volume,
                    self.config.tools.mech_pitch_var,
                    false,
                    self.mech_seed,
                );
            }
        }
        if key_up > 0 && self.config.tools.mech_sound_enabled && self.config.tools.mech_key_up {
            self.mech_seed = self.mech_seed.wrapping_add(1);
            crate::system::mech_sound::play_mech_click(
                self.config.tools.mech_profile,
                self.config.tools.mech_volume,
                self.config.tools.mech_pitch_var,
                true,
                self.mech_seed,
            );
        }
        if self.config.tools.keystroke_osd_enabled {
            let next_tok = crate::system::input_hook::SharedInputHook::current_osd_token(
                self.config.tools.keystroke_osd_linger_ms,
            );
            if next_tok != self.last_osd_token {
                self.last_osd_token = next_tok;
                dirty = true;
            }
        } else if self.last_osd_token.is_some() {
            self.last_osd_token = None;
        }
        // `#28` Eye-Break 20-20-20 timer & breathing circle animation
        if self.eye_break_active_rem > 0.0 {
            self.eye_break_active_rem = (self.eye_break_active_rem - dt).max(0.0);
            self.eye_break_phase_t += dt;
            dirty = true;
        } else if self.config.live.eye_break_enabled
            && !(self.config.live.eye_break_skip_fullscreen && self.hidden_fullscreen)
        {
            self.eye_break_accum_secs += dt;
            if self.eye_break_accum_secs >= (self.config.live.eye_break_interval_min as f32) * 60.0 {
                self.trigger_eye_break_now();
                dirty = true;
            }
        }
        // `#27` Auto-scroll teleprompter when open & playing
        if self.teleprompter_open && self.teleprompter_playing {
            self.teleprompter_scroll += self.config.live.teleprompter_scroll_speed * dt;
            dirty = true;
        }
        let m_dirty = if self.config.idle_eyes && !self.hidden_fullscreen {
            let bass = if self.media_snap.is_playing && self.media_snap.has_session {
                (self.spectrum_bands[0] + self.spectrum_bands[1] + self.spectrum_bands[2]) / 3.0
            } else {
                0.0
            };
            let code = self.weather.symbol_code.as_str();
            let raining = code.contains("rain") || code.contains("thunder");
            let low_bat = self.battery.has_battery && !self.battery.charging && self.battery.percent <= 20;
            self.mascot.set_context(bass, raining, low_bat, self.config.bot_accessories);
            // `#19` Resolve Tamagotchi cosmetic hat (override or smart Auto)
            let hour = LocalDateTime::now().hour as u32;
            let late_night = hour >= self.config.mascot.sleep_hour_start || hour < 6;
            let lvl = self.data.mascot_level;
            self.mascot.active_hat = match self.config.mascot.hat_override {
                crate::theme::MascotHat::Auto => {
                    if raining {
                        crate::theme::MascotHat::Raincoat
                    } else if late_night {
                        crate::theme::MascotHat::Nightcap
                    } else if self.app_category == crate::system::app_context::AppCategory::Coding {
                        crate::theme::MascotHat::CoderGlasses
                    } else if self.app_category == crate::system::app_context::AppCategory::Call
                        || (self.media_snap.is_playing && lvl >= 2)
                    {
                        crate::theme::MascotHat::GamingHeadset
                    } else if lvl >= 3 {
                        crate::theme::MascotHat::Wizard
                    } else {
                        crate::theme::MascotHat::None
                    }
                }
                other if lvl >= other.unlock_level() => other,
                _ => crate::theme::MascotHat::None,
            };
            self.mascot.drag_feeding = self.config.mascot.drag_feed_enabled && self.drag_hovering;
            self.mascot.peek_a_boo = self.config.mascot.peek_a_boo_enabled && self.idle_secs >= 60;
            let agent_busy = self.config.live.ai_agent_enabled
                && matches!(
                    self.agent_bridge.current.state,
                    crate::system::agent_bridge::AgentState::Thinking
                        | crate::system::agent_bridge::AgentState::Editing
                        | crate::system::agent_bridge::AgentState::ApprovalNeeded
                );
            self.mascot.update(
                dt,
                cursor_screen,
                anchor_screen,
                self.started_at.elapsed().as_secs_f32(),
                self.idle_secs,
                self.expanded,
                self.media_snap.is_playing && self.media_snap.has_session,
                self.pomodoro.running || self.app_category == crate::system::app_context::AppCategory::Coding,
                self.quick_loading || agent_busy,
            )
        } else {
            false
        };
        if s1 || s2 || s3 || s4 || s5 || s6 || s7 || s8 || s9 || s10 || s11 || s12 || s13
            || fx_active
            || m_dirty
            || self.iridescent_until.is_some()
            || self.weather_fx_preview.is_some()
            || self.config.appearance.weather_fx_enabled
            || self.drag_hovering
            || self.active_input != ActiveInput::None
            || (self.media_snap.is_playing && self.media_snap.has_session)
            || self.pomodoro.running
            || self.ambient.current() != AmbientSound::Off
        {
            dirty = true;
        }

        dirty
    }

    /// True ONLY when pixels are actively animating at monitor refresh rate (VSync loop).
    pub fn needs_vsync_frames(&self) -> bool {
        self.width_spring.is_moving()
            || self.height_spring.is_moving()
            || self.content_alpha.is_moving()
            || self.tab_pill_x.is_moving()
            || self.tab_pill_w.is_moving()
            || self.lyrics_scroll.is_moving()
            || self.volume_bar.is_moving()
            || self.tab_slide_x.is_moving()
            || self.tab_fade.is_moving()
            || self.widget_slide_x.is_moving()
            || self.substate_fade.is_moving()
            || self.split_bubble_spring.is_moving()
            || self.press_pulse.is_moving()
            || self.motion_fx.is_active()
            || self.eye_break_active_rem > 0.0
            || (self.teleprompter_open && self.teleprompter_playing)
            || self.iridescent_until.is_some()
            || self.weather_fx_preview.is_some()
            || self.config.appearance.weather_fx_enabled
            || self.drag_hovering
            || self.hover_since.is_some()
            || (self.expanded && self.active_input != ActiveInput::None)
            || (self.config.idle_eyes && !self.hidden_fullscreen && self.mascot.needs_fast_frames())
            || (self.media_snap.is_playing && self.media_snap.has_session && !self.hidden_fullscreen)
            || (self.expanded && self.active_tab == NotchTab::Today && self.ambient.current() != AmbientSound::Off)
            || (self.expanded && self.camera.is_open())
    }

    pub fn handle_char(&mut self, ch: char, hwnd: windows::Win32::Foundation::HWND) -> bool {
        match self.active_input {
            ActiveInput::None => false,
            ActiveInput::TodoTitle => match ch {
                '\r' | '\n' => {
                    let title = self.todo_input.trim().to_string();
                    if !title.is_empty() {
                        let id = self.data.next_todo_id;
                        self.data.next_todo_id += 1;
                        self.data.todos.insert(
                            0,
                            TodoItem {
                                id,
                                title,
                                time_slot: LocalDateTime::now().hhmm(),
                                done: false,
                            },
                        );
                        self.todo_input.clear();
                        self.data.save();
                    }
                    true
                }
                '\x08' => {
                    self.todo_input.pop();
                    true
                }
                '\x16' => {
                    if let Some(txt) = read_clipboard_text(hwnd) {
                        for c in txt.replace(['\r', '\n'], " ").chars() {
                            if self.todo_input.chars().count() < 80 && !c.is_control() {
                                self.todo_input.push(c);
                            }
                        }
                    }
                    true
                }
                '\x1b' => {
                    self.active_input = ActiveInput::None;
                    true
                }
                c if !c.is_control() && self.todo_input.chars().count() < 80 => {
                    self.todo_input.push(c);
                    true
                }
                _ => false,
            },
            ActiveInput::QuickNote => match ch {
                '\x08' => {
                    self.data.quick_note.pop();
                    self.data.save();
                    true
                }
                '\x1b' => {
                    self.active_input = ActiveInput::None;
                    true
                }
                '\r' => {
                    if self.data.quick_note.chars().count() < 260 {
                        self.data.quick_note.push('\n');
                        self.data.save();
                    }
                    true
                }
                '\x16' => {
                    if let Some(txt) = read_clipboard_text(hwnd) {
                        for c in txt.replace('\r', "").chars().take(180) {
                            if self.data.quick_note.chars().count() < 260 {
                                self.data.quick_note.push(c);
                            }
                        }
                        self.data.save();
                    }
                    true
                }
                c if !c.is_control() && self.data.quick_note.chars().count() < 260 => {
                    self.data.quick_note.push(c);
                    self.data.save();
                    true
                }
                _ => false,
            },
            ActiveInput::QuickPrompt if self.quick_mode == QuickMode::Currency => match ch {
                '\r' | '\n' => {
                    if let Ok(v) = self.currency_input.trim().replace(',', "").parse::<f64>() {
                        if v >= 0.0 && v.is_finite() {
                            self.config.currency_amount = v;
                            self.config.save();
                        }
                    }
                    true
                }
                '\x08' => {
                    self.currency_input.pop();
                    true
                }
                '\x16' => {
                    if let Some(txt) = read_clipboard_text(hwnd) {
                        let filtered: String = txt
                            .chars()
                            .filter(|c| c.is_ascii_digit() || *c == '.')
                            .take(14)
                            .collect();
                        if !filtered.is_empty() {
                            self.currency_input = filtered;
                        }
                    }
                    true
                }
                '\x1b' => {
                    self.active_input = ActiveInput::None;
                    true
                }
                c if (c.is_ascii_digit() || (c == '.' && !self.currency_input.contains('.')))
                    && self.currency_input.len() < 14 =>
                {
                    if self.currency_input == "0" && c != '.' {
                        self.currency_input.clear();
                    }
                    self.currency_input.push(c);
                    true
                }
                _ => false,
            },
            ActiveInput::QuickPrompt => match ch {
                '\r' | '\n' => {
                    self.submit_quick_tool();
                    true
                }
                '\x08' => {
                    self.quick_input.pop();
                    if self.quick_mode == QuickMode::Search {
                        self.evaluate_live_math_or_currency();
                    }
                    true
                }
                '\x16' => {
                    if let Some(txt) = read_clipboard_text(hwnd) {
                        let clean = txt.replace(['\r', '\n'], " ");
                        for c in clean.chars().take(240) {
                            if self.quick_input.len() < 320 {
                                self.quick_input.push(c);
                            }
                        }
                        if self.quick_mode == QuickMode::Search {
                            self.evaluate_live_math_or_currency();
                        }
                    }
                    true
                }
                '\x1b' => {
                    self.active_input = ActiveInput::None;
                    true
                }
                c if !c.is_control() && self.quick_input.len() < 320 => {
                    self.quick_input.push(c);
                    if self.quick_mode == QuickMode::Search {
                        self.evaluate_live_math_or_currency();
                    }
                    true
                }
                _ => false,
            },
        }
    }

    pub fn clear_active_input(&mut self) {
        match self.active_input {
            ActiveInput::QuickPrompt if self.quick_mode == QuickMode::Currency => {
                self.currency_input.clear();
            }
            ActiveInput::QuickPrompt => {
                self.quick_input.clear();
                self.quick_output.clear();
                self.spotlight_results.clear();
                self.sync_targets();
            }
            ActiveInput::TodoTitle => self.todo_input.clear(),
            ActiveInput::QuickNote => {
                self.data.quick_note.clear();
                self.data.save();
            }
            ActiveInput::None => {}
        }
    }

    pub fn delete_word_active_input(&mut self) {
        fn pop_word(s: &mut String) {
            while s.ends_with(char::is_whitespace) {
                s.pop();
            }
            while !s.is_empty() && !s.ends_with(char::is_whitespace) {
                s.pop();
            }
        }
        match self.active_input {
            ActiveInput::QuickPrompt if self.quick_mode == QuickMode::Currency => {
                self.currency_input.clear();
            }
            ActiveInput::QuickPrompt => {
                pop_word(&mut self.quick_input);
                self.evaluate_live_math_or_currency();
            }
            ActiveInput::TodoTitle => pop_word(&mut self.todo_input),
            ActiveInput::QuickNote => {
                pop_word(&mut self.data.quick_note);
                self.data.save();
            }
            ActiveInput::None => {}
        }
    }

    #[inline]
    pub fn caret_str(&self) -> &'static str {
        // Smooth rhythmic caret blink (~1.1Hz)
        if ((self.started_at.elapsed().as_secs_f32() * 5.8).sin()) >= -0.15 {
            "│"
        } else {
            " "
        }
    }

    fn evaluate_live_math_or_currency(&mut self) {
        let s = self.s();
        let raw_q = self.quick_input.trim();
        if raw_q.to_ascii_lowercase().starts_with(">win") {
            let filter = raw_q[4..].trim();
            let wins = crate::system::window_switcher::list_open_windows(
                windows::Win32::Foundation::HWND::default(),
                self.config.live.win_switcher_max_items,
                filter,
            );
            self.spotlight_results = wins
                .into_iter()
                .map(|(h, t)| LaunchEntry {
                    name: t,
                    target: format!(">focus:{h}"),
                    is_command: true,
                })
                .collect();
            self.quick_output.clear();
            self.sync_targets();
            return;
        }
        self.spotlight_results = search_spotlight(&self.quick_input, &self.installed_apps, s.id);
        let q = self.quick_input.trim();
        if q.is_empty() {
            self.quick_output.clear();
            self.sync_targets();
            return;
        }
        if let Some((amt, from, to)) = parse_currency_query(q) {
            if let Some(res) = self.rates.convert(amt, &from, &to) {
                self.spotlight_results.clear();
                self.quick_output = format!(
                    "{} {}  =  {}{} {}",
                    format_number(amt),
                    from,
                    currency_symbol(&to),
                    format_currency(res, &to),
                    to
                );
                self.sync_targets();
                return;
            }
        }
        if q.ends_with('=') || q.chars().any(|c| "+-*/^()".contains(c)) {
            if let Some(val) = eval_math(q) {
                self.spotlight_results.clear();
                self.quick_output = format!("= {}", format_number(val));
            }
        }
        self.sync_targets();
    }

    pub fn submit_quick_tool(&mut self) {
        let s = self.s();
        let prompt = self.quick_input.trim().to_string();
        if prompt.is_empty() {
            return;
        }
        if self.quick_mode == QuickMode::Search {
            if !self.spotlight_results.is_empty() {
                let entry = self.spotlight_results[0].clone();
                self.run_spotlight_entry(&entry);
                return;
            }
            if let Some((amt, from, to)) = parse_currency_query(&prompt) {
                if let Some(res) = self.rates.convert(amt, &from, &to) {
                    self.quick_output = format!(
                        "{} {}  =  {}{} {}",
                        format_number(amt),
                        from,
                        currency_symbol(&to),
                        format_currency(res, &to),
                        to
                    );
                    return;
                }
            }
            if let Some(val) = eval_math(&prompt) {
                self.quick_output = format!("{} = {}", prompt.trim_end_matches('=').trim(), format_number(val));
                return;
            }
            self.quick_output = s.quick_ready_hint().into();
            return;
        }

        if self.quick_mode == QuickMode::Translate {
            self.spotlight_results.clear();
            self.quick_loading = true;
            self.quick_output = s.quick_translating().into();
            let tx = self.bg_tx.clone();
            let target = self.config.translate_target_lang.clone();
            let is_id = self.config.language == Language::Id;
            std::thread::spawn(move || {
                let res = translate::translate_free(&target, &prompt, is_id);
                let _ = tx.send(BgResult::TranslateAnswer(res));
            });
        }
    }

    pub fn handle_mouse_move(&mut self, x: f32, y: f32) -> bool {
        self.mouse_x = x;
        self.mouse_y = y;

        if self.dragging_volume {
            if let Some(hz) = self.hit_zones.iter().find(|h| matches!(h.action, HitAction::VolumeSlider)) {
                let frac = ((x - hz.rect.x) / hz.rect.w).clamp(0.0, 1.0);
                self.volume = frac;
                self.volume_bar.value = frac;
                self.volume_bar.target = frac;
                self.volume_monitor.set_volume(frac);
                return true;
            }
        }
        if self.dragging_brightness {
            if let Some(hz) = self.hit_zones.iter().find(|h| matches!(h.action, HitAction::BrightnessSlider)) {
                let frac = ((x - hz.rect.x) / hz.rect.w).clamp(0.0, 1.0);
                self.brightness = (frac * 100.0).round() as u32;
                set_monitor_brightness(self.brightness);
                return true;
            }
        }

        // Rubbing cursor back-and-forth over Xure Eyes pets them!
        if self.config.idle_eyes {
            if let Some(hz) = self.hit_zones.iter().find(|h| matches!(h.action, HitAction::PetMascot)) {
                if hz.rect.contains(x, y) {
                    if self.mascot.on_hover_rub(x) {
                        return true;
                    }
                } else {
                    self.mascot.reset_rub();
                }
            }
        }

        if !self.expanded && !self.ghost_mode && self.config.open_mode == OpenMode::Hover {
            let pill = self.current_pill_rect();
            if pill.h > 14.0 && pill.contains(x, y) {
                if self.hover_since.is_none() {
                    self.hover_since = Some(Instant::now());
                }
                return true;
            } else {
                self.hover_since = None;
            }
        }
        self.expanded
    }

    pub fn handle_mouse_up(&mut self) {
        self.dragging_volume = false;
        self.dragging_brightness = false;
    }

    pub fn handle_click(&mut self, x: f32, y: f32, hwnd: windows::Win32::Foundation::HWND) -> bool {
        self.mouse_x = x;
        self.mouse_y = y;

        if !self.expanded {
            if let Some(action) = self.hit_zones.iter().rev().find(|h| h.rect.contains(x, y)).map(|h| h.action.clone()) {
                return self.execute_action(action, hwnd);
            }
            let pill = self.current_pill_rect();
            if pill.contains(x, y) {
                self.set_expanded(true);
                return true;
            }
            return false;
        }

        let pill = self.current_pill_rect();
        if !pill.contains(x, y) {
            if !self.pinned {
                self.set_expanded(false);
            }
            return true;
        }

        if let Some((action, rect)) = self
            .hit_zones
            .iter()
            .rev()
            .find(|h| h.rect.contains(x, y))
            .map(|h| (h.action.clone(), h.rect))
        {
            if self.config.motion.ripple_on_click && self.effective_motion_enabled() {
                let col = self.album_accent.unwrap_or(rgba(110, 185, 255, 1.0));
                let rad = (rect.w.max(rect.h) * 0.72).clamp(24.0, 96.0) * self.config.motion.ripple_radius_pct;
                self.motion_fx.spawn_ripple(x, y, rad, D2D1_COLOR_F { a: self.config.motion.ripple_opacity, ..col });
            }
            match action {
                HitAction::MediaSeek(_) => {
                    let frac = ((x - rect.x) / rect.w).clamp(0.0, 1.0);
                    return self.execute_action(HitAction::MediaSeek(frac), hwnd);
                }
                HitAction::VolumeSlider => {
                    self.dragging_volume = true;
                    let frac = ((x - rect.x) / rect.w).clamp(0.0, 1.0);
                    self.volume = frac;
                    self.volume_bar.value = frac;
                    self.volume_bar.target = frac;
                    self.volume_monitor.set_volume(frac);
                    return true;
                }
                HitAction::BrightnessSlider => {
                    self.dragging_brightness = true;
                    let frac = ((x - rect.x) / rect.w).clamp(0.0, 1.0);
                    self.brightness = (frac * 100.0).round() as u32;
                    set_monitor_brightness(self.brightness);
                    return true;
                }
                HitAction::AppSessionVolume { pid, rect_x, rect_w } => {
                    let frac = ((x - rect_x) / rect_w.max(1.0)).clamp(0.0, 1.0);
                    if let Some(sess) = self.app_sessions.iter_mut().find(|s| s.pid == pid) {
                        sess.volume = frac;
                        sess.muted = frac <= 0.01;
                    }
                    std::thread::spawn(move || {
                        set_app_session_volume(pid, frac);
                    });
                    return true;
                }
                other => return self.execute_action(other, hwnd),
            }
        }

        self.active_input = ActiveInput::None;
        true
    }

    fn execute_action(&mut self, action: HitAction, hwnd: windows::Win32::Foundation::HWND) -> bool {
        let s = self.s();
        self.press_pulse.value = 0.965;
        self.press_pulse.set_target(1.0);
        match action {
            HitAction::SelectTab(tab) => {
                self.switch_to_tab(tab);
                self.active_input = if tab == NotchTab::Quick {
                    ActiveInput::QuickPrompt
                } else {
                    ActiveInput::None
                };
            }
            HitAction::ToggleControlCenter => {
                let next = if self.active_tab == NotchTab::Control {
                    NotchTab::Media
                } else {
                    NotchTab::Control
                };
                self.switch_to_tab(next);
                self.active_input = ActiveInput::None;
            }
            HitAction::OpenSettingsWindow => {
                self.pending_open_settings = true;
            }
            HitAction::TogglePin => self.pinned = !self.pinned,
            HitAction::MediaPrev => self.media.send(MediaCommand::Previous),
            HitAction::MediaPlayPause => self.media.send(MediaCommand::PlayPause),
            HitAction::MediaNext => self.media.send(MediaCommand::Next),
            HitAction::MediaSeek(frac) => {
                if self.media_snap.duration_ms > 0 {
                    let target = ((self.media_snap.duration_ms as f64) * (frac as f64)) as i64;
                    self.media.send(MediaCommand::SeekMs(target));
                }
            }
            HitAction::MediaSeekMs(target_ms) => {
                let raw_ms = (target_ms - self.lyrics_offset_ms - LYRIC_VISUAL_LEAD_MS).max(0);
                self.media.send(MediaCommand::SeekMs(raw_ms));
            }
            HitAction::ToggleFloatingLyrics => {
                self.floating_lyrics = !self.floating_lyrics;
                let msg = if self.floating_lyrics { s.on_word() } else { s.off_word() };
                self.show_toast(s.float_lyrics_btn(), msg, None, 2);
            }
            HitAction::ToggleLyrics => {
                self.show_lyrics = !self.show_lyrics;
                if self.show_lyrics
                    && self.media_snap.has_session
                    && self.last_lyrics_key != self.media_snap.track_key
                {
                    self.trigger_lyrics_fetch();
                }
            }
            HitAction::LyricsOffsetAdjust(delta_ms) => {
                self.lyrics_offset_ms = (self.lyrics_offset_ms + delta_ms).clamp(-45_000, 45_000);
                if !self.last_lyrics_key.is_empty() {
                    self.lyrics_offsets.insert(self.last_lyrics_key.clone(), self.lyrics_offset_ms);
                }
            }
            HitAction::LyricsOffsetReset => {
                self.lyrics_offset_ms = 0;
                if !self.last_lyrics_key.is_empty() {
                    self.lyrics_offsets.remove(&self.last_lyrics_key);
                }
            }
            HitAction::PlainLyricsScroll(delta) => {
                let max_scroll = self.lyrics_track.plain.len().saturating_sub(5);
                let next = (self.plain_lyrics_scroll as i32 + delta).clamp(0, max_scroll as i32);
                self.plain_lyrics_scroll = next as usize;
            }
            HitAction::ToggleVinyl => {
                self.config.media.player_skin = self.config.media.player_skin.next();
                self.config.vinyl_mode = self.config.media.player_skin == crate::theme::PlayerSkin::Vinyl;
                self.config.save();
            }
            HitAction::CycleAmbientSound => {
                let next = self.ambient.current().next();
                self.ambient.set_mode(next);
            }
            HitAction::ToggleWeatherHourly => {
                self.weather_show_hourly = !self.weather_show_hourly;
            }
            HitAction::ShelfConvertImage(idx) => {
                if let Some(f) = self.data.shelf_files.get(idx).cloned() {
                    let is_jpg = f.path.to_ascii_lowercase().ends_with(".jpg")
                        || f.path.to_ascii_lowercase().ends_with(".jpeg");
                    let title = s.converted_toast().to_string();
                    let tx = self.bg_tx.clone();
                    std::thread::spawn(move || {
                        let msg = match convert_image_file(&f.path, !is_jpg) {
                            Ok(out_path) => {
                                let name = std::path::Path::new(&out_path)
                                    .file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| out_path.clone());
                                BgResult::ShelfOpDone {
                                    title,
                                    body: name,
                                    added_path: Some(out_path),
                                    copy_text: None,
                                }
                            }
                            Err(e) => BgResult::ShelfOpDone {
                                title,
                                body: e,
                                added_path: None,
                                copy_text: None,
                            },
                        };
                        let _ = tx.send(msg);
                    });
                }
            }
            HitAction::ShelfHashFile(idx) => {
                if let Some(f) = self.data.shelf_files.get(idx).cloned() {
                    let tx = self.bg_tx.clone();
                    let is_id = s.id;
                    std::thread::spawn(move || {
                        let res = crate::system::hash::sha256_file_hex(std::path::Path::new(&f.path));
                        let (title, body, copy_text) = match res {
                            Ok(hex) => (
                                if is_id { "SHA-256 Disalin" } else { "SHA-256 Copied" }.into(),
                                format!("{}…", &hex[..16]),
                                Some(hex),
                            ),
                            Err(e) => ("SHA-256 Error".into(), e, None),
                        };
                        let _ = tx.send(BgResult::ShelfOpDone { title, body, added_path: None, copy_text });
                    });
                }
            }
            HitAction::ShelfZipAll => {
                let paths: Vec<String> = self.data.shelf_files.iter().map(|f| f.path.clone()).collect();
                if !paths.is_empty() {
                    let first_parent = std::path::Path::new(&paths[0])
                        .parent()
                        .map(|p| p.to_path_buf())
                        .unwrap_or_else(crate::config::screenshots_dir);
                    let now = LocalDateTime::now();
                    let zname = format!(
                        "Xure_Archive_{:04}{:02}{:02}_{:02}{:02}{:02}.zip",
                        now.year, now.month, now.day, now.hour, now.minute, now.second
                    );
                    let dest = first_parent.join(&zname);
                    let tx = self.bg_tx.clone();
                    std::thread::spawn(move || {
                        let msg = match create_zip_from_files(&paths, &dest) {
                            Ok(out_path) => BgResult::ShelfOpDone {
                                title: "ZIP Archive".into(),
                                body: zname,
                                added_path: Some(out_path.clone()),
                                copy_text: Some(out_path),
                            },
                            Err(e) => BgResult::ShelfOpDone {
                                title: "ZIP Archive".into(),
                                body: e,
                                added_path: None,
                                copy_text: None,
                            },
                        };
                        let _ = tx.send(msg);
                    });
                }
            }
            HitAction::ShowQrText(txt) => {
                self.active_qr = encode_qr(&txt).map(|m| (m, txt));
                self.sync_targets();
            }
            HitAction::CloseQr => {
                self.active_qr = None;
                self.sync_targets();
            }
            HitAction::SpotlightRun(idx) => {
                if let Some(entry) = self.spotlight_results.get(idx).cloned() {
                    self.run_spotlight_entry(&entry);
                }
            }
            HitAction::ToggleCameraMirror => {
                if self.camera.is_open() {
                    self.camera.close();
                    self.mirror_bmp = None;
                } else {
                    self.active_qr = None;
                    self.camera.open();
                }
                self.sync_targets();
            }
            HitAction::WidgetPage(p) => {
                let next_p = p % 3;
                if next_p != self.config.widget_page {
                    let dir = if next_p > self.config.widget_page { 1.0 } else { -1.0 };
                    self.widget_slide_x.value = dir * 28.0;
                    self.widget_slide_x.set_target(0.0);
                    self.config.widget_page = next_p;
                    self.config.save();
                }
            }
            HitAction::TodoToggle(id) => {
                if let Some(item) = self.data.todos.iter_mut().find(|t| t.id == id) {
                    item.done = !item.done;
                    let now_done = item.done;
                    self.data.save();
                    if now_done {
                        self.mascot.pet();
                        if self.config.motion.particle_todo {
                            self.spawn_milestone_burst(rgba(52, 224, 148, 1.0));
                        }
                        self.award_xp(15);
                    }
                }
            }
            HitAction::TodoDelete(id) => {
                self.data.todos.retain(|t| t.id != id);
                self.data.save();
            }
            HitAction::TodoFocusInput => self.active_input = ActiveInput::TodoTitle,
            HitAction::NoteFocusInput => self.active_input = ActiveInput::QuickNote,
            HitAction::CalendarPrevMonth => {
                if self.cal_month == 1 {
                    self.cal_month = 12;
                    self.cal_year -= 1;
                } else {
                    self.cal_month -= 1;
                }
                self.selected_cal_day = None;
            }
            HitAction::CalendarNextMonth => {
                if self.cal_month == 12 {
                    self.cal_month = 1;
                    self.cal_year += 1;
                } else {
                    self.cal_month += 1;
                }
                self.selected_cal_day = None;
            }
            HitAction::CalendarSelectDay(day) => {
                self.selected_cal_day = Some(day);
                // Pre-fill Todo input with selected date tag so user can immediately add a dated agenda task!
                let tag = format!("[{:02}/{:02}] ", day, self.cal_month);
                if !self.todo_input.starts_with('[') {
                    self.todo_input = format!("{tag}{}", self.todo_input);
                } else if let Some(idx) = self.todo_input.find("] ") {
                    self.todo_input = format!("{tag}{}", &self.todo_input[idx + 2..]);
                }
                self.active_input = ActiveInput::TodoTitle;
            }
            HitAction::AddWaterGlass => {
                self.data.water_glasses_today = (self.data.water_glasses_today + 1) % 13;
                self.data.save();
                if self.data.water_glasses_today == 8 {
                    self.mascot.pet();
                    if self.config.motion.particle_water {
                        self.spawn_milestone_burst(rgba(50, 197, 255, 1.0));
                    }
                    self.award_xp(25);
                } else if self.data.water_glasses_today > 0 {
                    self.award_xp(5);
                }
            }
            HitAction::PomodoroStartPause => {
                if self.pomodoro.remaining_secs == 0 {
                    self.pomodoro.switch_phase(
                        self.pomodoro.phase,
                        self.config.pomodoro_focus_min,
                        self.config.pomodoro_short_break_min,
                        self.config.pomodoro_long_break_min,
                    );
                }
                self.pomodoro.running = !self.pomodoro.running;
                self.pomodoro.last_tick = Instant::now();
            }
            HitAction::PomodoroReset => {
                self.pomodoro.switch_phase(
                    self.pomodoro.phase,
                    self.config.pomodoro_focus_min,
                    self.config.pomodoro_short_break_min,
                    self.config.pomodoro_long_break_min,
                );
            }
            HitAction::PomodoroMode(phase) => {
                self.pomodoro.switch_phase(
                    phase,
                    self.config.pomodoro_focus_min,
                    self.config.pomodoro_short_break_min,
                    self.config.pomodoro_long_break_min,
                );
            }
            HitAction::StartQuickTimer(mins) => {
                let secs = mins.max(1) * 60;
                self.quick_timer_total = secs;
                self.quick_timer_rem = secs;
                self.quick_timer_running = true;
                self.quick_timer_tick = Instant::now();
                self.mascot.pet();
            }
            HitAction::CancelQuickTimer => {
                self.quick_timer_running = false;
                self.quick_timer_rem = 0;
            }
            HitAction::ShelfOpen(idx) => {
                if let Some(f) = self.data.shelf_files.get(idx) {
                    open_path_in_shell(&f.path);
                }
            }
            HitAction::ShelfReveal(idx) => {
                if let Some(f) = self.data.shelf_files.get(idx) {
                    reveal_in_explorer(&f.path);
                }
            }
            HitAction::ShelfDragStart(idx) => {
                if let Some(f) = self.data.shelf_files.get(idx) {
                    let path = f.path.clone();
                    let _ = start_file_drag_out(&path);
                }
            }
            HitAction::ShelfRemove(idx) => {
                if idx < self.data.shelf_files.len() {
                    self.data.shelf_files.remove(idx);
                    self.data.save();
                }
            }
            HitAction::ShelfClear => {
                self.data.shelf_files.clear();
                self.data.save();
            }
            HitAction::ClipCopy(idx) => {
                if let Some(e) = self.clipboard_history.get(idx) {
                    if let Some(ref img) = e.image_bgra {
                        let _ = write_clipboard_bgra(hwnd, img.0, img.1, &img.2);
                    } else {
                        let txt = e.text.clone();
                        write_clipboard_text(hwnd, &txt);
                    }
                    self.show_toast(s.clipboard_title(), s.copied(), None, 2);
                }
            }
            HitAction::ClipPin(idx) => {
                if let Some(e) = self.clipboard_history.get_mut(idx) {
                    e.pinned = !e.pinned;
                }
            }
            HitAction::ClipClear => self.clipboard_history.retain(|e| e.pinned),
            HitAction::QuickSetMode(m) => {
                self.switch_to_tab(NotchTab::Quick);
                self.quick_mode = m;
                self.active_input = ActiveInput::QuickPrompt;
                self.spotlight_results.clear();
                self.quick_output.clear();
                self.sync_targets();
            }
            HitAction::QuickFocusInput => self.active_input = ActiveInput::QuickPrompt,
            HitAction::QuickSubmit => self.submit_quick_tool(),
            HitAction::QuickCopyOutput => {
                if !self.quick_output.is_empty() {
                    write_clipboard_text(hwnd, &self.quick_output);
                    self.show_toast(s.tab_quick(), s.copied(), None, 2);
                }
            }
            HitAction::QuickClear => {
                self.quick_input.clear();
                self.quick_output.clear();
                self.spotlight_results.clear();
                self.active_input = ActiveInput::QuickPrompt;
            }
            HitAction::QuickCycleTranslateLang => {
                let langs = ["English", "Indonesian", "Japanese", "Korean", "Arabic", "Spanish"];
                let pos = langs
                    .iter()
                    .position(|l| l.eq_ignore_ascii_case(&self.config.translate_target_lang))
                    .unwrap_or(0);
                self.config.translate_target_lang = langs[(pos + 1) % langs.len()].to_string();
                self.config.save();
            }
            HitAction::QuickExample(q) => {
                self.quick_mode = QuickMode::Search;
                self.quick_input = q.clone();
                self.active_input = ActiveInput::QuickPrompt;
                self.evaluate_live_math_or_currency();
                if !q.starts_with('>') {
                    self.submit_quick_tool();
                }
            }
            HitAction::CurrencySwap => {
                std::mem::swap(&mut self.config.currency_from, &mut self.config.currency_to);
                self.config.save();
            }
            HitAction::CurrencyCycleFrom => {
                let codes = ["USD", "IDR", "EUR", "JPY", "SGD", "MYR", "GBP", "AUD", "KRW", "SAR"];
                let pos = codes.iter().position(|c| *c == self.config.currency_from).unwrap_or(0);
                self.config.currency_from = codes[(pos + 1) % codes.len()].to_string();
                self.config.save();
            }
            HitAction::CurrencyCycleTo => {
                let codes = ["IDR", "USD", "EUR", "JPY", "SGD", "MYR", "GBP", "AUD", "KRW", "SAR"];
                let pos = codes.iter().position(|c| *c == self.config.currency_to).unwrap_or(0);
                self.config.currency_to = codes[(pos + 1) % codes.len()].to_string();
                self.config.save();
            }
            HitAction::CurrencySetPreset(v) => {
                self.currency_input = if (v - v.round()).abs() < 1e-6 {
                    format!("{}", v.round() as i64)
                } else {
                    format!("{v}")
                };
                self.config.currency_amount = v;
                self.config.save();
                self.active_input = ActiveInput::QuickPrompt;
            }
            HitAction::CurrencyClearInput => {
                self.currency_input.clear();
                self.active_input = ActiveInput::QuickPrompt;
            }
            HitAction::CurrencyCopyResult => {
                let amt = self.currency_input.trim().replace(',', "").parse::<f64>().unwrap_or(0.0);
                let converted = self
                    .rates
                    .convert(amt, &self.config.currency_from, &self.config.currency_to)
                    .unwrap_or(0.0);
                let formatted = format!(
                    "{}{} {}",
                    currency_symbol(&self.config.currency_to),
                    format_currency(converted, &self.config.currency_to),
                    self.config.currency_to
                );
                write_clipboard_text(hwnd, &formatted);
                self.show_toast(s.quick_fx_mode(), s.copied(), None, 2);
            }
            HitAction::ToggleMute => self.muted = self.volume_monitor.toggle_mute(),
            HitAction::CycleAudioOutput => {
                if self.audio_outputs.len() >= 2 {
                    let cur_idx = self.audio_outputs.iter().position(|d| d.is_default).unwrap_or(0);
                    let next_idx = (cur_idx + 1) % self.audio_outputs.len();
                    let next_id = self.audio_outputs[next_idx].id.clone();
                    let next_name = self.audio_outputs[next_idx].name.clone();
                    for (i, d) in self.audio_outputs.iter_mut().enumerate() {
                        d.is_default = i == next_idx;
                    }
                    std::thread::spawn(move || {
                        set_default_audio_output(&next_id);
                    });
                    self.show_toast(s.audio_output_lbl(), next_name, None, 2);
                } else {
                    self.refresh_audio_devices();
                }
            }
            HitAction::ToggleAppMixer => {
                self.show_app_mixer = !self.show_app_mixer;
                if self.show_app_mixer {
                    self.refresh_audio_devices();
                }
            }
            HitAction::ToggleExtraDimmer => {
                self.extra_dimmer = !self.extra_dimmer;
                self.show_toast(
                    s.dimmer_lbl(),
                    if self.extra_dimmer { s.on_word() } else { s.off_word() },
                    None,
                    2,
                );
            }
            HitAction::CyclePowerPlan => {
                let next = self.power_plan.next();
                self.power_plan = next;
                std::thread::spawn(move || {
                    set_active_power_plan(next);
                });
            }
            HitAction::CopyHexSwatch(hex) => {
                write_clipboard_text(hwnd, &hex);
                self.show_toast(s.toast_color_copied(), hex, None, 2);
            }
            HitAction::PinLastSnip => {
                if let Some(ref img) = self.last_snip_bgra {
                    crate::ui::overlay::spawn_pinned_snip_window(Arc::clone(img));
                }
                self.toast = None;
                self.sync_targets();
            }
            HitAction::ToggleWifi => {
                toggle_radio(true);
                self.radios.wifi_on = !self.radios.wifi_on;
            }
            HitAction::ToggleBluetooth => {
                toggle_radio(false);
                self.radios.bt_on = !self.radios.bt_on;
            }
            HitAction::ActionLock => {
                self.set_expanded(false);
                lock_workstation();
            }
            HitAction::ActionSleep => {
                self.set_expanded(false);
                sleep_workstation();
            }
            HitAction::LaunchOcr => {
                self.set_expanded(false);
                self.pending_launch_ocr = true;
            }
            HitAction::LaunchSnip => {
                self.set_expanded(false);
                self.pending_launch_snip = true;
            }
            HitAction::LaunchColorPicker => {
                self.set_expanded(false);
                self.pending_launch_color = true;
            }
            HitAction::ToggleKeepAwake => {
                self.keep_awake = !self.keep_awake;
                set_keep_awake(self.keep_awake);
                self.show_toast(
                    s.keep_awake(),
                    if self.keep_awake { s.toast_awake_on() } else { s.toast_awake_off() },
                    None,
                    3,
                );
            }
            HitAction::NoteCopy => {
                if !self.data.quick_note.is_empty() {
                    write_clipboard_text(hwnd, &self.data.quick_note);
                }
            }
            HitAction::NoteClear => {
                self.data.quick_note.clear();
                self.data.save();
            }
            HitAction::CycleTheme => {
                self.config.theme = self.config.theme.next();
                self.config.save();
            }
            HitAction::ToastCopy => {
                if let Some(ref t) = self.toast {
                    if let Some(ref c) = t.copy_text {
                        write_clipboard_text(hwnd, c);
                    }
                }
                self.toast = None;
                self.sync_targets();
            }
            HitAction::ToastDismiss => {
                self.toast = None;
                self.sync_targets();
            }
            HitAction::PetMascot => {
                self.mascot.pet();
                self.flash_iridescent(1800);
            }
            HitAction::AgentDecision(approve) => {
                self.agent_bridge.write_decision(approve);
                self.toast = None;
                self.sync_targets();
            }
            HitAction::SkipEyeBreak => {
                self.skip_eye_break();
            }
            HitAction::VolumeSlider | HitAction::BrightnessSlider | HitAction::AppSessionVolume { .. } => {}
        }
        true
    }

    pub fn invalidate_gpu_caches(&mut self) {
        self.cached_art_bmp = None;
        self.cached_art_key.clear();
        self.clip_thumb_cache.clear();
        self.mirror_bmp = None;
    }

    pub fn render(&mut self, r: &D2DRenderer, blurred_backdrop: Option<&ID2D1Bitmap1>, vsync: bool) -> bool {
        self.hit_zones.clear();

        if self.media_snap.track_key != self.cached_art_key {
            self.cached_art_key = self.media_snap.track_key.clone();
            self.album_accent = self
                .media_snap
                .art_pbgra
                .as_ref()
                .and_then(|arc| extract_vibrant_accent(arc.0, arc.1, &arc.2));
            self.album_mesh = self
                .media_snap
                .art_pbgra
                .as_ref()
                .and_then(|arc| extract_album_palette(arc.0, arc.1, &arc.2));
            self.cached_art_bmp = self
                .media_snap
                .art_pbgra
                .as_ref()
                .and_then(|arc: &Arc<(u32, u32, Vec<u8>)>| r.create_bitmap_from_pbgra(arc.0, arc.1, &arc.2));
        }

        // `#1` Build GPU Gooey Metaball bridge bitmap BEFORE `begin_frame()` so target switching is 100% safe.
        let pal_pre = Palette::for_theme(self.config.theme, self.config.accent, self.wallpaper_accent);
        let pill_pre = self.current_pill_rect();
        let split_pre = self.split_bubble_spring.value.clamp(0.0, 1.15);
        let gooey_bmp = if !self.hidden_fullscreen
            && !self.expanded
            && split_pre > 0.03
            && self.config.motion.gooey_enabled
            && self.effective_motion_enabled()
        {
            let gap = (8.0 * split_pre).clamp(1.0, 18.0);
            r.build_gooey_bridge_bitmap(
                gap + 38.0,
                pill_pre.h.max(24.0),
                gap,
                self.config.motion.gooey_spread,
                self.config.motion.gooey_strength,
                pal_pre.bg_bottom,
            )
        } else {
            None
        };

        r.begin_frame();
        if self.hidden_fullscreen {
            return r.end_frame_synced(vsync);
        }

        let elapsed = self.started_at.elapsed().as_secs_f32();
        let pal = pal_pre;
        let pill = pill_pre;
        let morph_t = ((pill.h - COLLAPSED_H) / (EXPANDED_H - COLLAPSED_H)).clamp(0.0, 1.0);
        let base_r = (pill.h * 0.5).min(18.0);
        let bottom_r = base_r + (24.0 - base_r) * morph_t;
        let ear_r = 10.0 + 4.0 * morph_t;
        let bg = if self.config.theme.uses_wallpaper_blur() {
            blurred_backdrop
        } else {
            None
        };
        let track_peeking = !self.expanded
            && self.track_peek_until.map(|t| Instant::now() < t).unwrap_or(false)
            && self.media_snap.has_session
            && !self.media_snap.title.is_empty();
        let mesh = if (self.expanded && self.active_tab == NotchTab::Media && self.media_snap.has_session)
            || track_peeking
            || (!self.expanded && self.active_collapsed_lyric().is_some())
        {
            self.album_mesh.or_else(|| self.album_accent.or(Some(pal.accent)).map(|a| [a, a, a]))
        } else {
            None
        };

        let cw = WINDOW_CANVAS_W as f32;
        let ch = WINDOW_CANVAS_H as f32;

        let ghost_active = !self.expanded && self.ghost_mode;
        if ghost_active {
            r.push_opacity_layer(0.18, cw, ch);
        }

        // Auto-Hide Slim Top-Edge Strip (5px indicator line — zero tab overlap!)
        if !self.expanded && !self.drag_hovering && pill.h <= 12.0 {
            let sh = pill.h.max(4.0);
            let sy = if self.config.notch_style == crate::theme::NotchStyle::FloatingIsland { 2.0 } else { 0.0 };
            let strip_col = if self.media_snap.has_session && self.media_snap.is_playing {
                self.album_accent.unwrap_or(pal.accent)
            } else {
                D2D1_COLOR_F { a: 0.72, ..pal.accent }
            };
            r.fill_rounded_rect(
                pill.x,
                sy,
                pill.w,
                sh,
                sh * 0.5,
                D2D1_COLOR_F { a: 0.90, ..pal.bg_top },
            );
            r.fill_rounded_rect(
                pill.x + 12.0,
                sy + (sh - 2.0).max(1.0) * 0.5,
                (pill.w - 24.0).max(24.0),
                2.0,
                1.0,
                strip_col,
            );
            if ghost_active {
                r.pop_opacity_layer();
            }
            return r.end_frame_synced(vsync);
        }

        // Compute Iridescent Siri/Aurora Rim strength (`#8` audio-reactive + contextual mic glow!)
        let audio_energy = if self.media_snap.has_session && self.media_snap.is_playing {
            (self.spectrum_bands[0] + self.spectrum_bands[1] + self.spectrum_bands[4]) / 3.0
        } else {
            0.0
        };
        let audio_rim_boost = if self.config.appearance.audio_rim_enabled && self.effective_motion_enabled() {
            if self.config.appearance.audio_rim_mic_glow && self.sys_metrics.mic_active {
                0.78 * self.config.appearance.audio_rim_intensity
            } else {
                (audio_energy * 1.15 * self.config.appearance.audio_rim_intensity).clamp(0.0, 0.96)
            }
        } else {
            0.0
        };
        let irid_base = if !self.config.iridescent_rim {
            0.0
        } else if self.drag_hovering {
            0.95
        } else if let Some(until) = self.iridescent_until {
            let rem = until.saturating_duration_since(Instant::now()).as_secs_f32();
            (rem / 0.8).clamp(0.0, 0.85)
        } else if (self.expanded && self.active_tab == NotchTab::Quick) || track_peeking || self.quick_loading {
            0.68
        } else {
            0.0
        };
        let irid = if self.config.live.ai_agent_enabled
            && self.agent_bridge.current.state == crate::system::agent_bridge::AgentState::ApprovalNeeded
        {
            0.92
        } else {
            irid_base.max(audio_rim_boost)
        };

        let laser_prog = if !self.expanded {
            if self.quick_timer_running && self.quick_timer_total > 0 {
                Some(1.0 - (self.quick_timer_rem as f32 / self.quick_timer_total as f32))
            } else if self.pomodoro.running {
                Some(self.pomodoro.progress())
            } else if self.config.notch_style == crate::theme::NotchStyle::MinimalEdge
                && self.media_snap.has_session
                && self.media_snap.duration_ms > 0
            {
                Some((self.media_snap.live_position_ms() as f32 / self.media_snap.duration_ms as f32).clamp(0.0, 1.0))
            } else {
                None
            }
        } else {
            None
        };

        // Subtle tactile press-scale pulse + `#2` velocity-driven squash & stretch!
        let pulse = self.press_pulse.value.clamp(0.95, 1.02);
        let (sq_x, sq_y) = if self.config.motion.squash_enabled && self.effective_motion_enabled() {
            squash_stretch(
                self.width_spring.velocity,
                self.height_spring.velocity,
                self.config.motion.squash_intensity,
            )
        } else {
            (1.0, 1.0)
        };
        let eff_sx = pulse * sq_x;
        let eff_sy = pulse * sq_y;
        if (eff_sx - 1.0).abs() > 0.002 || (eff_sy - 1.0).abs() > 0.002 {
            r.set_transform_scale_offset(pill.x + pill.w * 0.5, pill.y, eff_sx, eff_sy, 0.0, 0.0);
        }

        // Apply user-configured glass opacity slider (respecting accessibility minimum).
        let eff_opacity = self.config.appearance.glass_opacity.max(self.config.appearance.glass_min_opacity);
        let mut pal = pal;
        if pal.is_light {
            pal.glass_tint_top.a = (eff_opacity * 0.92).clamp(0.25, 0.96);
            pal.glass_tint_bottom.a = (eff_opacity * 1.04).clamp(0.30, 0.98);
        } else {
            pal.glass_tint_top.a = (eff_opacity * 0.72).clamp(0.22, 0.94);
            pal.glass_tint_bottom.a = (eff_opacity * 0.94).clamp(0.30, 0.97);
        }

        r.draw_notch_shell_styled(
            self.config.notch_style,
            pill.x,
            pill.y,
            pill.w,
            pill.h,
            bottom_r,
            ear_r,
            &pal,
            cw,
            ch,
            bg,
            mesh,
            irid,
            laser_prog,
            elapsed,
        );

        // `#3` Specular sheen, `#9` CRT scanlines, `#10` Circadian tint & micro Weather particles!
        let weather_code_opt: Option<&str> = if let Some((ref kind, until)) = self.weather_fx_preview {
            if Instant::now() < until { Some(kind.as_str()) } else { None }
        } else if self.config.appearance.weather_fx_enabled && self.effective_motion_enabled() {
            Some(self.weather.symbol_code.as_str())
        } else {
            None
        };
        let need_interior_fx = (self.config.motion.specular_enabled
            && self.effective_motion_enabled()
            && pill.contains(self.mouse_x, self.mouse_y)
            && self.config.theme.resolved() != crate::theme::ThemeMode::MattePaper)
            || self.config.theme.resolved() == crate::theme::ThemeMode::CrtPhosphor
            || self.config.appearance.circadian_enabled
            || weather_code_opt.is_some();
        if need_interior_fx {
            r.push_clip(pill.x, pill.y, pill.w, pill.h);
            if self.config.appearance.circadian_enabled {
                let tint = crate::theme::circadian_tint_color(
                    LocalDateTime::now().minutes_since_midnight(),
                    self.config.appearance.circadian_strength,
                );
                r.fill_rounded_rect(pill.x, pill.y, pill.w, pill.h, bottom_r, tint);
            }
            if let Some(code) = weather_code_opt {
                r.draw_weather_particles(
                    pill.x,
                    pill.y,
                    pill.w,
                    pill.h,
                    code,
                    self.config.appearance.weather_fx_density,
                    elapsed,
                );
            }
            if self.config.theme.resolved() == crate::theme::ThemeMode::CrtPhosphor {
                r.draw_crt_scanlines(pill.x, pill.y, pill.w, pill.h);
            }
            if self.config.motion.specular_enabled
                && self.effective_motion_enabled()
                && pill.contains(self.mouse_x, self.mouse_y)
                && self.config.theme.resolved() != crate::theme::ThemeMode::MattePaper
            {
                r.draw_cursor_specular_sheen(
                    pill.x,
                    pill.y,
                    pill.w,
                    pill.h,
                    self.mouse_x,
                    self.mouse_y,
                    self.config.motion.specular_strength,
                    pal.is_light,
                );
            }
            r.pop_clip();
        }

        // Split Dual-Pill Companion Bubble (`#1` GPU Gooey Metaball bridge underneath when available!)
        let split_t = self.split_bubble_spring.value.clamp(0.0, 1.15);
        if !self.expanded && split_t > 0.03 {
            if let Some(ref gbmp) = gooey_bmp {
                let gap = (8.0 * split_t).clamp(1.0, 18.0);
                let gw = gap + 38.0;
                r.draw_bitmap_hq(gbmp, pill.x + pill.w - 19.0, pill.y, gw, pill.h.max(24.0), 0.96);
            }
            self.render_split_companion_bubble(r, pill, split_t, bg, &pal);
        }

        let exp_alpha = ((self.content_alpha.value - 0.14) / 0.86).clamp(0.0, 1.0);
        let col_alpha = ((1.0 - self.content_alpha.value * 2.2) * self.substate_fade.value).clamp(0.0, 1.0);

        if col_alpha > 0.02 && pill.h < 165.0 {
            if col_alpha < 0.99 {
                r.push_opacity_layer(col_alpha, cw, ch);
            }
            if self.eye_break_active_rem > 0.0 {
                // `#28` Calming Eye-Break 20-20-20 Breathing Circle Guide
                let cy = pill.y + pill.h * 0.5;
                let cycle = if self.config.live.eye_break_478 { 19.0 } else { 12.0 };
                let p = self.eye_break_phase_t % cycle;
                let (phase_lbl, breath_t) = if self.config.live.eye_break_478 {
                    if p < 4.0 { (if self.s().id { "Tarik napas..." } else { "Inhale..." }, p / 4.0) }
                    else if p < 11.0 { (if self.s().id { "Tahan..." } else { "Hold..." }, 1.0) }
                    else { (if self.s().id { "Hembuskan..." } else { "Exhale..." }, 1.0 - (p - 11.0) / 8.0) }
                } else if p < 4.0 {
                    (if self.s().id { "Tarik napas..." } else { "Inhale..." }, p / 4.0)
                } else if p < 8.0 {
                    (if self.s().id { "Tahan..." } else { "Hold..." }, 1.0)
                } else {
                    (if self.s().id { "Hembuskan..." } else { "Exhale..." }, 1.0 - (p - 8.0) / 4.0)
                };
                let ring_r = 11.0 + breath_t.clamp(0.0, 1.0) * 11.0;
                r.draw_ambient_glow(pill.x + 34.0, cy, ring_r * 1.4, ring_r * 1.4, pal.success, 0.30);
                r.stroke_circle(pill.x + 34.0, cy, ring_r, 2.2, pal.success);
                r.fill_circle(pill.x + 34.0, cy, 4.0, pal.text_primary);
                let title = if self.s().id {
                    format!("Istirahat Mata · {}d", self.eye_break_active_rem.ceil() as i32)
                } else {
                    format!("Eye Break · {}s", self.eye_break_active_rem.ceil() as i32)
                };
                r.draw_text(&title, pill.x + 62.0, pill.y + 16.0, pill.w - 134.0, 20.0, 12.2, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
                r.draw_text(phase_lbl, pill.x + 62.0, pill.y + 37.0, pill.w - 134.0, 18.0, 11.2, FontWeight::Regular, TextAlign::Left, false, pal.success);
                let skip_r = RectF::new(pill.x + pill.w - 66.0, cy - 13.0, 52.0, 26.0);
                self.draw_btn(r, skip_r, if self.s().id { "Lewati" } else { "Skip" }, false, &pal);
                self.hit_zones.push(HitZone { rect: skip_r, action: HitAction::SkipEyeBreak });
            } else if self.drag_hovering {
                self.render_drop_zone(r, pill, &pal);
            } else if let Some(toast) = self.toast.clone() {
                self.render_toast(r, pill, &toast, &pal);
            } else if self.volume_hud_until.map(|t| Instant::now() < t).unwrap_or(false) {
                self.render_volume_hud(r, pill, &pal);
            } else if self.brightness_hud_until.map(|t| Instant::now() < t).unwrap_or(false) {
                self.render_brightness_hud(r, pill, &pal);
            } else if let Some((ref lbl, on, until)) = self.lock_hud {
                if Instant::now() < until {
                    self.render_lock_hud(r, pill, lbl, on, &pal);
                } else {
                    self.render_collapsed(r, pill, &pal);
                }
            } else if track_peeking {
                self.render_track_peek(r, pill, &pal);
            } else {
                self.render_collapsed(r, pill, &pal);
            }
            if col_alpha < 0.99 {
                r.pop_opacity_layer();
            }
        }

        if exp_alpha > 0.02 && pill.h > 135.0 {
            if exp_alpha < 0.99 {
                r.push_opacity_layer(exp_alpha, cw, ch);
            }
            // Asymmetric Content Scale-In + `#3` optional micro-parallax shift following cursor
            let scale_in = 0.94 + 0.06 * exp_alpha;
            let (par_dx, par_dy) = if self.config.motion.parallax_enabled
                && self.effective_motion_enabled()
                && pill.contains(self.mouse_x, self.mouse_y)
            {
                let nx = ((self.mouse_x - (pill.x + pill.w * 0.5)) / (pill.w * 0.5)).clamp(-1.0, 1.0);
                let ny = ((self.mouse_y - (pill.y + pill.h * 0.5)) / (pill.h * 0.5)).clamp(-1.0, 1.0);
                let k = self.config.motion.parallax_strength * 4.5;
                (nx * k, ny * k * 0.7)
            } else {
                (0.0, 0.0)
            };
            if (scale_in - 1.0).abs() > 0.002
                || (eff_sx - 1.0).abs() > 0.002
                || (eff_sy - 1.0).abs() > 0.002
                || par_dx.abs() > 0.05
                || par_dy.abs() > 0.05
            {
                r.set_transform_scale_offset(
                    pill.x + pill.w * 0.5,
                    pill.y,
                    scale_in * eff_sx,
                    scale_in * eff_sy,
                    par_dx,
                    par_dy,
                );
            }
            self.render_expanded(r, pill, &pal);
            if exp_alpha < 0.99 {
                r.pop_opacity_layer();
            }
        }

        // `#4` & `#5` Render shockwave ripples & milestone particle bursts cleanly on top
        if self.motion_fx.is_active() {
            r.reset_transform();
            r.push_clip(pill.x - 24.0, pill.y, pill.w + 48.0, pill.h + 36.0);
            r.draw_motion_fx(&self.motion_fx);
            r.pop_clip();
        }

        r.reset_transform();

        if ghost_active {
            r.pop_opacity_layer();
        }

        r.end_frame_synced(vsync)
    }

    fn render_drop_zone(&self, r: &D2DRenderer, pill: RectF, pal: &Palette) {
        let s = self.s();
        let cy = pill.y + pill.h * 0.5;
        r.stroke_rounded_rect(pill.x + 12.0, pill.y + 10.0, pill.w - 24.0, pill.h - 20.0, 14.0, 1.3, pal.accent);
        r.fill_circle(pill.x + 42.0, cy, 18.0, pal.accent_soft);
        draw_icon(r, Icon::Tray, pill.x + 42.0, cy, 18.0, pal.accent);
        r.draw_text(
            s.drop_zone_title(),
            pill.x + 72.0,
            pill.y + 22.0,
            pill.w - 92.0,
            24.0,
            14.0,
            FontWeight::Bold,
            TextAlign::Left,
            false,
            pal.text_primary,
        );
        r.draw_text(
            s.drop_zone_sub(),
            pill.x + 72.0,
            pill.y + 48.0,
            pill.w - 92.0,
            20.0,
            11.5,
            FontWeight::Medium,
            TextAlign::Left,
            false,
            pal.text_secondary,
        );
    }

    fn render_split_companion_bubble(
        &mut self,
        r: &D2DRenderer,
        pill: RectF,
        split_t: f32,
        bg: Option<&ID2D1Bitmap1>,
        pal: &Palette,
    ) {
        let bw = 78.0 * split_t.min(1.0);
        let bh = pill.h;
        let bx = pill.x + pill.w + 8.0 * split_t;
        let by = pill.y;
        if bw < 24.0 {
            return;
        }
        r.push_opacity_layer(split_t.clamp(0.0, 1.0), WINDOW_CANVAS_W as f32, WINDOW_CANVAS_H as f32);
        r.draw_companion_bubble(
            pill.x + pill.w,
            bx,
            by,
            bw,
            bh,
            pal,
            WINDOW_CANVAS_W as f32,
            WINDOW_CANVAS_H as f32,
            bg,
        );
        let cy = by + bh * 0.5;
        let (prog, lbl, col) = if self.quick_timer_running && self.quick_timer_total > 0 {
            let p = 1.0 - (self.quick_timer_rem as f32 / self.quick_timer_total as f32);
            let m = self.quick_timer_rem / 60;
            let sec = self.quick_timer_rem % 60;
            (p, format!("{m:02}:{sec:02}"), pal.accent)
        } else {
            (self.pomodoro.progress(), self.pomodoro.formatted(), pal.warning)
        };
        if bw >= 56.0 {
            r.draw_progress_ring(bx + 15.0, cy, 6.5, 2.0, prog, pal.surface_hover, col);
            r.draw_text(&lbl, bx + 25.0, by, bw - 31.0, bh, 10.8, FontWeight::Bold, TextAlign::Left, false, col);
            self.hit_zones.push(HitZone {
                rect: RectF::new(bx, by, bw, bh),
                action: HitAction::SelectTab(NotchTab::Today),
            });
        }
        r.pop_opacity_layer();
    }

    fn render_volume_hud(&self, r: &D2DRenderer, pill: RectF, pal: &Palette) {
        let cy = pill.y + pill.h * 0.5;
        let icon = if self.muted || self.volume <= 0.005 { Icon::VolumeMuted } else { Icon::Volume };
        draw_icon(r, icon, pill.x + 24.0, cy, 15.0, if self.muted { pal.danger } else { pal.text_primary });
        let bx = pill.x + 42.0;
        let bw = pill.w - 94.0;
        let vis_vol = self.volume_bar.value.clamp(0.0, 1.0);
        r.fill_rounded_rect(bx, cy - 3.5, bw, 7.0, 3.5, pal.surface_hover);
        r.fill_rounded_rect(bx, cy - 3.5, bw * vis_vol, 7.0, 3.5, if self.muted { pal.text_muted } else { pal.accent });
        let pct = format!("{}%", (self.volume * 100.0).round() as u32);
        r.draw_text(&pct, pill.x + pill.w - 46.0, pill.y, 34.0, pill.h, 11.5, FontWeight::SemiBold, TextAlign::Right, false, pal.text_primary);
    }

    fn render_brightness_hud(&self, r: &D2DRenderer, pill: RectF, pal: &Palette) {
        let cy = pill.y + pill.h * 0.5;
        draw_icon(r, Icon::Sun, pill.x + 24.0, cy, 15.0, pal.warning);
        let bx = pill.x + 42.0;
        let bw = pill.w - 94.0;
        let frac = (self.brightness as f32 / 100.0).clamp(0.0, 1.0);
        r.fill_rounded_rect(bx, cy - 3.5, bw, 7.0, 3.5, pal.surface_hover);
        r.fill_rounded_rect(bx, cy - 3.5, bw * frac, 7.0, 3.5, pal.warning);
        let pct = format!("{}%", self.brightness);
        r.draw_text(&pct, pill.x + pill.w - 46.0, pill.y, 34.0, pill.h, 11.5, FontWeight::SemiBold, TextAlign::Right, false, pal.text_primary);
    }

    fn render_lock_hud(&self, r: &D2DRenderer, pill: RectF, label: &str, on: bool, pal: &Palette) {
        let s = self.s();
        let cy = pill.y + pill.h * 0.5;
        let dot_col = if on { pal.success } else { pal.text_muted };
        r.fill_circle(pill.x + 22.0, cy, 5.0, dot_col);
        r.draw_text(label, pill.x + 36.0, pill.y, 130.0, pill.h, 12.0, FontWeight::Bold, TextAlign::Left, false, pal.text_primary);
        let badge = if on { s.on_word() } else { s.off_word() };
        r.draw_text(badge, pill.x + pill.w - 78.0, pill.y, 62.0, pill.h, 11.5, FontWeight::Bold, TextAlign::Right, false, dot_col);
    }

    fn render_track_peek(&self, r: &D2DRenderer, pill: RectF, pal: &Palette) {
        let art_sz = 28.0;
        let art_x = pill.x + 12.0;
        let art_y = pill.y + (pill.h - art_sz) * 0.5;
        if let Some(ref bmp) = self.cached_art_bmp {
            r.draw_bitmap_rounded(bmp, art_x, art_y, art_sz, art_sz, 7.0);
        } else {
            r.fill_rounded_rect(art_x, art_y, art_sz, art_sz, 7.0, pal.accent_soft);
            draw_icon(r, Icon::Music, art_x + art_sz * 0.5, art_y + art_sz * 0.5, 13.0, pal.accent);
        }
        let tx = art_x + art_sz + 10.0;
        let tw = pill.w - art_sz - 64.0;
        r.draw_text(&self.media_snap.title, tx, art_y - 1.0, tw, 16.0, 11.5, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
        r.draw_text(&self.media_snap.artist, tx, art_y + 14.0, tw, 14.0, 10.0, FontWeight::Regular, TextAlign::Left, false, pal.text_secondary);

        let eq_col = self.album_accent.unwrap_or(pal.accent);
        let t = self.started_at.elapsed().as_secs_f32();
        let cy = pill.y + pill.h * 0.5;
        let eq_x = pill.x + pill.w - 34.0;
        for i in 0..4 {
            let phase = t * (6.2 + i as f32 * 1.45) + i as f32 * 1.1;
            let bh = 5.0 + ((phase.sin() * 0.5 + 0.5) * 12.0);
            r.fill_rounded_rect(eq_x + (i as f32) * 4.5, cy - bh * 0.5, 2.6, bh, 1.3, eq_col);
        }
    }

    fn render_collapsed(&mut self, r: &D2DRenderer, pill: RectF, pal: &Palette) {
        let s = self.s();
        let now = LocalDateTime::now();
        let t = self.started_at.elapsed().as_secs_f32();
        let cy = pill.y + pill.h * 0.5;

        let mut right_offset = 14.0;
        if self.sys_metrics.cam_active {
            r.fill_circle(pill.x + pill.w - right_offset, cy, 3.5, rgba(48, 209, 88, 1.0));
            right_offset += 11.0;
        }
        if self.sys_metrics.mic_active {
            r.fill_circle(pill.x + pill.w - right_offset, cy, 3.5, rgba(255, 159, 10, 1.0));
            right_offset += 11.0;
        }
        if self.keep_awake {
            r.fill_circle(pill.x + pill.w - right_offset, cy, 3.2, pal.warning);
            right_offset += 10.0;
        }
        if self.privacy_masked {
            r.fill_circle(pill.x + pill.w - right_offset, cy, 3.4, pal.danger);
            right_offset += 10.0;
        }

        if self.media_snap.has_session && self.media_snap.is_playing {
            let sz_k = (pill.h / 36.0).clamp(0.78, 1.24);
            let art_sz = (20.0 * sz_k).clamp(16.0, 24.0);
            let art_x = pill.x + 11.0 * sz_k;
            let art_y = pill.y + (pill.h - art_sz) * 0.5;
            if let Some(ref bmp) = self.cached_art_bmp {
                r.draw_bitmap_rounded(bmp, art_x, art_y, art_sz, art_sz, art_sz * 0.25);
            } else {
                r.fill_rounded_rect(art_x, art_y, art_sz, art_sz, art_sz * 0.25, pal.accent_soft);
                draw_icon(r, Icon::Music, art_x + art_sz * 0.5, art_y + art_sz * 0.5, art_sz * 0.55, pal.accent);
            }

            let eq_col = self.album_accent.unwrap_or(pal.accent);
            let extra_r = right_offset - 14.0;
            let mascot_reserve = if self.config.idle_eyes { 28.0 * sz_k } else { 0.0 };
            let text_font = (11.6 * sz_k).clamp(10.2, 13.0);
            let live_lyric = if self.privacy_masked && self.config.privacy.boss_mask_lyrics {
                None
            } else {
                self.active_collapsed_lyric()
                    .map(|(txt, prog)| (txt.to_string(), prog))
            };
            if let Some((ref lyric, prog)) = live_lyric {
                r.fill_circle(art_x + art_sz + 7.0, cy, 2.2 * sz_k, eq_col);
                let unsung = windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F {
                    a: 0.36,
                    ..pal.text_primary
                };
                let tx = art_x + art_sz + 14.0;
                let tw = (pill.x + pill.w - 86.0 * sz_k - extra_r - mascot_reserve - tx).max(40.0);
                r.draw_karaoke_text(
                    lyric,
                    tx,
                    pill.y,
                    tw,
                    pill.h,
                    text_font,
                    FontWeight::SemiBold,
                    TextAlign::Left,
                    false,
                    prog,
                    pal.text_primary,
                    eq_col,
                    unsung,
                );
            } else {
                let tx = art_x + art_sz + 8.0;
                let tw = (pill.x + pill.w - 84.0 * sz_k - extra_r - mascot_reserve - tx).max(40.0);
                r.draw_text(
                    &self.media_snap.title,
                    tx,
                    pill.y,
                    tw,
                    pill.h,
                    text_font,
                    FontWeight::Medium,
                    TextAlign::Left,
                    false,
                    pal.text_primary,
                );
            }

            if self.config.idle_eyes {
                let mcx = pill.x + pill.w - 88.0 * sz_k - extra_r;
                self.mascot.render_integrated(
                    r,
                    mcx,
                    cy,
                    (7.2 * sz_k).clamp(5.8, 9.0),
                    t,
                    pal,
                    self.config.bot_color,
                    self.config.bot_eye_style,
                    Some(eq_col),
                );
                if self.config.open_mode == OpenMode::Click {
                    self.hit_zones.push(HitZone {
                        rect: RectF::new(mcx - 16.0, pill.y + 2.0, 32.0, pill.h - 4.0),
                        action: HitAction::PetMascot,
                    });
                }
            }

            let eq_x = pill.x + pill.w - 66.0 * sz_k - extra_r;
            let live_sum: f32 = self.spectrum_bands.iter().sum();
            let viz_mode = self.config.media.viz_collapsed;
            match viz_mode {
                crate::theme::VisualizerMode::Off => {}
                crate::theme::VisualizerMode::SoundJelly => {
                    let mini: [f32; 6] = std::array::from_fn(|i| {
                        if live_sum > 0.05 {
                            (self.spectrum_bands[i * 2] + self.spectrum_bands[i * 2 + 1]) * 0.5
                        } else {
                            (t * (5.4 + i as f32 * 1.1) + i as f32).sin() * 0.35 + 0.55
                        }
                    });
                    r.draw_sound_jelly_viz(eq_x - 2.0, cy - 8.0 * sz_k, 19.0 * sz_k, 16.0 * sz_k, &mini, eq_col);
                }
                crate::theme::VisualizerMode::MirroredWave => {
                    let mini: [f32; 5] = std::array::from_fn(|i| {
                        if live_sum > 0.05 {
                            self.spectrum_bands[(i * 2).min(NUM_BANDS - 1)]
                        } else {
                            (t * (6.0 + i as f32 * 1.3) + i as f32).sin() * 0.38 + 0.52
                        }
                    });
                    r.draw_mirrored_wave_viz(eq_x - 1.0, cy - 8.0 * sz_k, 18.0 * sz_k, 16.0 * sz_k, &mini, eq_col);
                }
                _ => {
                    for i in 0..4 {
                        let level = if live_sum > 0.05 {
                            (self.spectrum_bands[i * 3] + self.spectrum_bands[i * 3 + 1] + self.spectrum_bands[i * 3 + 2]) / 3.0
                        } else {
                            let phase = t * (6.2 + i as f32 * 1.45) + i as f32 * 1.1;
                            phase.sin() * 0.5 + 0.5
                        };
                        let bh = (3.2 + level.clamp(0.0, 1.0) * 11.5) * sz_k;
                        r.fill_rounded_rect(eq_x + (i as f32) * 4.3 * sz_k, cy - bh * 0.5, 2.4 * sz_k, bh, 1.2, eq_col);
                    }
                }
            }

            r.draw_styled_clock(
                &now.hhmm(),
                pill.x + pill.w - 50.0 * sz_k - extra_r,
                pill.y,
                38.0 * sz_k,
                pill.h,
                (12.2 * sz_k).clamp(10.6, 13.6),
                t,
                pal.text_primary,
                pal.text_secondary,
                eq_col,
            );
        } else {
            let sz_k = (pill.h / 36.0).clamp(0.76, 1.24);
            let fsz = (11.3 * sz_k).clamp(10.0, 12.6);
            let left_activity: Option<(String, windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F)> =
                if self.quick_timer_running {
                    let m = self.quick_timer_rem / 60;
                    let sec = self.quick_timer_rem % 60;
                    Some((format!("{m:02}:{sec:02}"), pal.accent))
                } else if self.pomodoro.running {
                    Some((format!("{} {}", s.pomo_focus(), self.pomodoro.formatted()), pal.warning))
                } else if self.sys_metrics.net_down_bps >= 200 * 1024 {
                    Some((format!("↓ {}", format_net_speed(self.sys_metrics.net_down_bps)), pal.success))
                } else {
                    None
                };
            let extra_r = right_offset - 14.0;

            if self.config.idle_eyes {
                if let Some((ref left_label, left_col)) = left_activity {
                    if self.quick_timer_running && self.quick_timer_total > 0 {
                        let prog = 1.0 - (self.quick_timer_rem as f32 / self.quick_timer_total as f32);
                        r.draw_progress_ring(pill.x + 19.0 * sz_k, cy, 6.8 * sz_k, 2.0, prog, pal.surface_hover, pal.accent);
                        r.draw_text(left_label, pill.x + 31.0 * sz_k, pill.y, 68.0 * sz_k, pill.h, fsz, FontWeight::SemiBold, TextAlign::Left, false, left_col);
                    } else {
                        r.draw_text(left_label, pill.x + 14.0 * sz_k, pill.y, 82.0 * sz_k, pill.h, fsz, FontWeight::SemiBold, TextAlign::Left, false, left_col);
                    }
                    let eye_cx = pill.x + pill.w * 0.5 + 14.0 * sz_k - extra_r * 0.35;
                    self.mascot.render_integrated(
                        r,
                        eye_cx,
                        cy,
                        (9.2 * sz_k).clamp(7.4, 11.4),
                        t,
                        pal,
                        self.config.bot_color,
                        self.config.bot_eye_style,
                        None,
                    );
                    if self.config.open_mode == OpenMode::Click {
                        self.hit_zones.push(HitZone {
                            rect: RectF::new(eye_cx - 24.0, pill.y + 2.0, 48.0, pill.h - 4.0),
                            action: HitAction::PetMascot,
                        });
                    }
                } else {
                    // Tight, sculpted Living Notch: zero empty voids — eyes balanced on left, subtle hairline, geometric clock on right!
                    let eye_cx = pill.x + 32.0 * sz_k;
                    self.mascot.render_integrated(
                        r,
                        eye_cx,
                        cy,
                        (9.4 * sz_k).clamp(7.6, 11.8),
                        t,
                        pal,
                        self.config.bot_color,
                        self.config.bot_eye_style,
                        None,
                    );
                    let div_x = r.snap(pill.x + 60.0 * sz_k);
                    r.draw_line(
                        div_x,
                        cy - 6.0 * sz_k,
                        div_x,
                        cy + 6.0 * sz_k,
                        1.0,
                        rgba(255, 255, 255, if pal.is_light { 0.16 } else { 0.10 }),
                    );
                    if self.config.open_mode == OpenMode::Click {
                        self.hit_zones.push(HitZone {
                            rect: RectF::new(pill.x + 6.0, pill.y + 2.0, 54.0 * sz_k, pill.h - 4.0),
                            action: HitAction::PetMascot,
                        });
                    }
                }
            } else if let Some((ref left_label, left_col)) = left_activity {
                r.fill_circle(pill.x + 16.0, cy, 3.2, left_col);
                r.draw_text(left_label, pill.x + 25.0, pill.y, 102.0, pill.h, fsz, FontWeight::SemiBold, TextAlign::Left, false, left_col);
            } else {
                r.fill_circle(pill.x + 15.0, cy, 3.2, pal.accent);
                r.draw_text("Xure", pill.x + 23.0, pill.y, 44.0, pill.h, fsz, FontWeight::SemiBold, TextAlign::Left, false, pal.text_secondary);
            }

            let (bot_tint, _, _) = self.config.bot_color.colors(pal.accent);
            let right_slot = self.config.tools.collapsed_right;
            let right_txt = match right_slot {
                crate::theme::CollapsedSlot::Weather if self.weather.temp_c.is_finite() => {
                    format!("{}°", self.weather.temp_c.round() as i32)
                }
                crate::theme::CollapsedSlot::Battery => format!("{}%", self.battery.percent),
                crate::theme::CollapsedSlot::CpuRam => format!("{}%", self.sys_metrics.cpu_pct),
                crate::theme::CollapsedSlot::Prayer => {
                    let (_, ptime, _) = self.prayer_times.next_prayer(now, s.id);
                    ptime
                }
                crate::theme::CollapsedSlot::Empty => String::new(),
                _ => now.hhmm(),
            };
            if matches!(right_slot, crate::theme::CollapsedSlot::Clock | crate::theme::CollapsedSlot::Mascot) {
                r.draw_styled_clock(
                    &now.hhmm(),
                    pill.x + pill.w - 54.0 * sz_k - extra_r,
                    pill.y,
                    41.0 * sz_k,
                    pill.h,
                    (13.2 * sz_k).clamp(11.4, 14.6),
                    t,
                    pal.text_primary,
                    pal.text_secondary,
                    bot_tint,
                );
            } else if !right_txt.is_empty() {
                let col = match right_slot {
                    crate::theme::CollapsedSlot::Battery if self.battery.charging => pal.success,
                    crate::theme::CollapsedSlot::Prayer => pal.prayer,
                    _ => pal.text_primary,
                };
                r.draw_text(
                    &right_txt,
                    pill.x + pill.w - 54.0 * sz_k - extra_r,
                    pill.y,
                    41.0 * sz_k,
                    pill.h,
                    (12.2 * sz_k).clamp(10.6, 13.8),
                    FontWeight::SemiBold,
                    TextAlign::Right,
                    false,
                    col,
                );
            }
        }
    }

    fn render_toast(&mut self, r: &D2DRenderer, pill: RectF, toast: &ToastBanner, pal: &Palette) {
        let s = self.s();
        let cy = pill.y + pill.h * 0.5;
        r.fill_circle(pill.x + 24.0, cy, 11.0, pal.accent_soft);
        draw_icon(r, Icon::Sparkles, pill.x + 24.0, cy, 12.0, pal.accent);

        let right_reserve = if toast.can_pin_snip {
            218.0
        } else if toast.copy_text.is_some() {
            136.0
        } else {
            54.0
        };
        r.draw_text(&toast.title, pill.x + 44.0, pill.y + 12.0, pill.w - right_reserve, 20.0, 12.5, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
        r.draw_text(&toast.body, pill.x + 44.0, pill.y + 34.0, pill.w - right_reserve, 28.0, 11.5, FontWeight::Regular, TextAlign::Left, false, pal.text_secondary);

        let mut bx_right = pill.x + pill.w - 36.0;
        let close = RectF::new(bx_right, pill.y + 23.0, 24.0, 28.0);
        draw_icon(r, Icon::Close, close.x + 12.0, close.y + 14.0, 10.0, pal.text_muted);
        self.hit_zones.push(HitZone { rect: close, action: HitAction::ToastDismiss });

        if toast.copy_text.is_some() {
            bx_right -= 60.0;
            let btn = RectF::new(bx_right, pill.y + 23.0, 54.0, 28.0);
            self.draw_btn(r, btn, s.copy(), true, pal);
            self.hit_zones.push(HitZone { rect: btn, action: HitAction::ToastCopy });
        }
        if toast.can_pin_snip {
            bx_right -= 84.0;
            let pbtn = RectF::new(bx_right, pill.y + 23.0, 78.0, 28.0);
            self.draw_btn(r, pbtn, s.pin_snip_btn(), true, pal);
            self.hit_zones.push(HitZone { rect: pbtn, action: HitAction::PinLastSnip });
        }
        // `#23` Inline Approve / Deny controls when an AI coding agent awaits approval
        if self.config.live.ai_agent_enabled
            && self.agent_bridge.current.state == crate::system::agent_bridge::AgentState::ApprovalNeeded
            && toast.copy_text.is_none()
            && !toast.can_pin_snip
        {
            let deny_r = RectF::new(pill.x + pill.w - 94.0, pill.y + 23.0, 52.0, 28.0);
            let ok_r = RectF::new(deny_r.x - 66.0, pill.y + 23.0, 60.0, 28.0);
            self.draw_btn(r, ok_r, if s.id { "Izinkan" } else { "Allow" }, true, pal);
            self.draw_btn(r, deny_r, if s.id { "Tolak" } else { "Deny" }, false, pal);
            self.hit_zones.push(HitZone { rect: ok_r, action: HitAction::AgentDecision(true) });
            self.hit_zones.push(HitZone { rect: deny_r, action: HitAction::AgentDecision(false) });
        }
    }

    fn render_expanded(&mut self, r: &D2DRenderer, pill: RectF, pal: &Palette) {
        let s = self.s();
        let pad = 16.0;
        let top_y = pill.y + 10.0;

        let mut tx = pill.x + pad;
        if self.config.idle_eyes {
            let mascot_rect = RectF::new(pill.x + 13.0, top_y, 38.0, 28.0);
            if mascot_rect.contains(self.mouse_x, self.mouse_y) {
                r.fill_rounded_rect(mascot_rect.x, mascot_rect.y, mascot_rect.w, mascot_rect.h, 14.0, pal.surface_hover);
            }
            let accent_ov = if self.media_snap.has_session && self.media_snap.is_playing {
                self.album_accent
            } else {
                None
            };
            self.mascot.render_integrated(
                r,
                mascot_rect.x + mascot_rect.w * 0.5,
                mascot_rect.y + mascot_rect.h * 0.5,
                8.4,
                self.started_at.elapsed().as_secs_f32(),
                pal,
                self.config.bot_color,
                self.config.bot_eye_style,
                accent_ov,
            );
            self.hit_zones.push(HitZone {
                rect: mascot_rect,
                action: HitAction::PetMascot,
            });
            tx = pill.x + 56.0;
        }

        let compact_header = pill.w < 610.0;
        let tab_pad_w = if compact_header { 25.0 } else { 34.0 };
        let tab_min_w = if compact_header { 56.0 } else { 66.0 };
        let mut tab_rects: Vec<(NotchTab, RectF)> = Vec::with_capacity(5);
        for (i, tab) in NotchTab::PRIMARY.iter().enumerate() {
            if !self.config.tools.visible_tabs.get(i).copied().unwrap_or(true) {
                continue;
            }
            let label = tab.label(s);
            let tw = (label.len() as f32 * 6.5 + tab_pad_w).max(tab_min_w);
            let rect = RectF::new(tx, top_y, tw, 28.0);
            tab_rects.push((*tab, rect));
            if self.active_tab == *tab {
                let rel_x = rect.x - pill.x;
                if !self.tab_pill_init {
                    self.tab_pill_x.value = rel_x;
                    self.tab_pill_x.target = rel_x;
                    self.tab_pill_w.value = tw;
                    self.tab_pill_w.target = tw;
                    self.tab_pill_init = true;
                } else {
                    self.tab_pill_x.set_target(rel_x);
                    self.tab_pill_w.set_target(tw);
                }
            }
            tx += tw + if compact_header { 3.0 } else { 5.0 };
        }

        if tab_rects.iter().any(|(t, _)| *t == self.active_tab) && self.tab_pill_init {
            r.fill_rounded_rect(
                pill.x + self.tab_pill_x.value,
                top_y,
                self.tab_pill_w.value,
                28.0,
                14.0,
                pal.surface_active,
            );
        }

        for (tab, rect) in tab_rects {
            let label = tab.label(s);
            let active = self.active_tab == tab;
            let hovered = rect.contains(self.mouse_x, self.mouse_y);
            if !active && hovered {
                r.fill_rounded_rect(rect.x, rect.y, rect.w, rect.h, 14.0, pal.surface_hover);
            }
            let ic_col = if active { if pal.is_light { pal.accent } else { pal.text_primary } } else { pal.text_secondary };
            // `#11` Dock-style fisheye magnification on tab icon following cursor distance
            let mut ic_sz = 12.5f32;
            if self.config.motion.dock_magnify_enabled && self.effective_motion_enabled() {
                let dist = ((self.mouse_x - (rect.x + 13.0)).powi(2) + (self.mouse_y - (rect.y + 14.0)).powi(2)).sqrt();
                let rad = self.config.motion.dock_magnify_radius.max(24.0);
                if dist < rad {
                    let k = 1.0 - (dist / rad);
                    ic_sz *= 1.0 + (self.config.motion.dock_magnify_scale - 1.0) * (k * k);
                }
            }
            draw_icon(r, tab.icon(), rect.x + 13.0, rect.y + 14.0, ic_sz, ic_col);
            r.draw_text(
                label,
                rect.x + 22.0,
                rect.y,
                rect.w - 26.0,
                rect.h,
                11.3,
                if active { FontWeight::SemiBold } else { FontWeight::Medium },
                TextAlign::Left,
                false,
                if active { pal.text_primary } else { pal.text_secondary },
            );
            self.hit_zones.push(HitZone { rect, action: HitAction::SelectTab(tab) });
        }

        let now = LocalDateTime::now();
        if !compact_header {
            let (bot_tint, _, _) = self.config.bot_color.colors(pal.accent);
            r.draw_styled_clock(
                &now.hhmm(),
                pill.x + pill.w - 188.0,
                top_y,
                46.0,
                28.0,
                13.0,
                self.started_at.elapsed().as_secs_f32(),
                pal.text_primary,
                pal.text_secondary,
                bot_tint,
            );
        }

        let cam_rect = RectF::new(pill.x + pill.w - 135.0, top_y + 1.0, 26.0, 26.0);
        let cc_rect = RectF::new(pill.x + pill.w - 104.0, top_y + 1.0, 26.0, 26.0);
        let pin_rect = RectF::new(pill.x + pill.w - 73.0, top_y + 1.0, 26.0, 26.0);
        let set_rect = RectF::new(pill.x + pill.w - 42.0, top_y + 1.0, 26.0, 26.0);

        self.draw_icon_btn(r, cam_rect, Icon::Camera, self.camera.is_open(), pal);
        self.draw_icon_btn(r, cc_rect, Icon::Sliders, self.active_tab == NotchTab::Control, pal);
        self.draw_icon_btn(r, pin_rect, if self.pinned { Icon::PinFilled } else { Icon::Pin }, self.pinned, pal);
        self.draw_icon_btn(r, set_rect, Icon::Settings, false, pal);

        self.hit_zones.push(HitZone { rect: cam_rect, action: HitAction::ToggleCameraMirror });
        self.hit_zones.push(HitZone { rect: cc_rect, action: HitAction::ToggleControlCenter });
        self.hit_zones.push(HitZone { rect: pin_rect, action: HitAction::TogglePin });
        self.hit_zones.push(HitZone { rect: set_rect, action: HitAction::OpenSettingsWindow });

        r.draw_line(pill.x + pad, r.snap(pill.y + 45.5), pill.x + pill.w - pad, r.snap(pill.y + 45.5), 1.0, pal.border);

        // Directional slide + crossfade spring transition when switching tabs!
        let slide_dx = self.tab_slide_x.value;
        let tfade = self.tab_fade.value.clamp(0.0, 1.0);
        let body = RectF::new(pill.x + pad + slide_dx, pill.y + 54.0, pill.w - pad * 2.0, pill.h - 68.0);
        let clip_pushed = slide_dx.abs() > 0.3;
        if clip_pushed {
            r.push_clip(pill.x + 6.0, pill.y + 47.0, pill.w - 12.0, pill.h - 52.0);
        }
        if tfade < 0.99 {
            r.push_opacity_layer(tfade, WINDOW_CANVAS_W as f32, WINDOW_CANVAS_H as f32);
        }

        if self.camera.is_open() {
            self.render_camera_mirror(r, body, pal);
        } else if let Some((qr, txt)) = self.active_qr.clone() {
            self.render_qr_overlay(r, body, &qr, &txt, pal);
        } else {
            match self.active_tab {
                NotchTab::Media => self.render_tab_media(r, body, pal),
                NotchTab::Widgets => self.render_tab_widgets(r, body, pal),
                NotchTab::Today => self.render_tab_today(r, body, pal),
                NotchTab::Shelf => self.render_tab_shelf(r, body, pal),
                NotchTab::Quick => self.render_tab_quick(r, body, pal),
                NotchTab::Control => self.render_tab_control(r, body, pal),
            }
        }

        if tfade < 0.99 {
            r.pop_opacity_layer();
        }
        if clip_pushed {
            r.pop_clip();
        }
    }

    fn render_tab_media(&mut self, r: &D2DRenderer, body: RectF, pal: &Palette) {
        let s = self.s();
        let reveal = self.config.iridescent_rim;
        let left_w = 304.0;
        let left = RectF::new(body.x, body.y, left_w, body.h);
        let right = RectF::new(body.x + left_w + 14.0, body.y, body.w - left_w - 14.0, body.h);
        let accent = self.album_accent.unwrap_or(pal.accent);

        r.draw_card_surface(left.x, left.y, left.w, left.h, 16.0, pal, self.mouse_x, self.mouse_y, reveal);

        let art_x = left.x + 14.0;
        let art_y = left.y + 14.0;
        let art_sz = 84.0;
        let art_rect = RectF::new(art_x, art_y, art_sz, art_sz);
        let pos_ms = self.media_snap.live_position_ms();
        let dur_ms = self.media_snap.duration_ms.max(1);
        let prog = if self.media_snap.duration_ms > 0 {
            (pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let bass_energy = (self.spectrum_bands[0] + self.spectrum_bands[1]) * 0.5;
        let skin = self.config.media.player_skin;

        // `#14` Optional Radial Halo visualizer wrapping circular/square album artwork!
        if self.config.media.viz_expanded == crate::theme::VisualizerMode::RadialHalo
            && self.media_snap.has_session
            && self.media_snap.is_playing
        {
            r.draw_radial_halo_viz(
                art_x + art_sz * 0.5,
                art_y + art_sz * 0.5,
                art_sz * 0.46,
                11.0,
                &self.spectrum_bands,
                accent,
            );
        }

        match skin {
            crate::theme::PlayerSkin::Vinyl => {
                r.draw_vinyl_disc(
                    self.cached_art_bmp.as_ref(),
                    art_x + art_sz * 0.5,
                    art_y + art_sz * 0.5,
                    art_sz * 0.48,
                    self.vinyl_angle,
                    accent,
                );
            }
            crate::theme::PlayerSkin::Cassette => {
                let shake = if self.config.media.cassette_bass_shake && self.media_snap.is_playing {
                    bass_energy
                } else {
                    0.0
                };
                r.draw_cassette_deck(
                    art_x - 2.0,
                    art_y + 12.0,
                    art_sz + 4.0,
                    60.0,
                    self.vinyl_angle,
                    prog,
                    shake,
                    accent,
                    pal.is_light,
                );
            }
            crate::theme::PlayerSkin::HoloCd => {
                r.draw_holo_cd(
                    self.cached_art_bmp.as_ref(),
                    art_x + art_sz * 0.5,
                    art_y + art_sz * 0.5,
                    art_sz * 0.48,
                    self.vinyl_angle,
                    accent,
                );
            }
            crate::theme::PlayerSkin::Cover => {
                if let Some(ref bmp) = self.cached_art_bmp {
                    r.draw_bitmap_rounded(bmp, art_x, art_y, art_sz, art_sz, 13.0);
                    r.stroke_rounded_rect(art_x, art_y, art_sz, art_sz, 13.0, 1.0, pal.border);
                } else {
                    r.fill_rounded_rect(art_x, art_y, art_sz, art_sz, 13.0, pal.accent_soft);
                    draw_icon(r, Icon::Music, art_x + art_sz * 0.5, art_y + art_sz * 0.5, 30.0, pal.accent);
                }
            }
        }
        self.hit_zones.push(HitZone { rect: art_rect, action: HitAction::ToggleVinyl });

        let title = if self.media_snap.has_session && !self.media_snap.title.is_empty() {
            self.media_snap.title.as_str()
        } else {
            s.nothing_playing()
        };
        let artist = if self.media_snap.has_session && !self.media_snap.artist.is_empty() {
            self.media_snap.artist.as_str()
        } else {
            s.play_hint()
        };

        let tx = art_x + art_sz + 14.0;
        let tw = left.w - art_sz - 40.0;
        r.draw_text(title, tx, art_y + 2.0, tw, 24.0, 14.2, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
        r.draw_text(artist, tx, art_y + 27.0, tw, 20.0, 11.8, FontWeight::Regular, TextAlign::Left, false, pal.text_secondary);

        let lyr_btn = RectF::new(tx, art_y + 56.0, 52.0, 23.0);
        let vin_btn = RectF::new(tx + 56.0, art_y + 56.0, 58.0, 23.0);
        let flt_btn = RectF::new(tx + 118.0, art_y + 56.0, 56.0, 23.0);
        self.draw_btn(r, lyr_btn, if self.show_lyrics { s.lyrics_btn() } else { s.glance_btn() }, self.show_lyrics, pal);
        self.draw_btn(r, vin_btn, skin.label(s.id), skin != crate::theme::PlayerSkin::Cover, pal);
        self.draw_btn(r, flt_btn, if s.id { "Layar" } else { "Float" }, self.floating_lyrics, pal);
        self.hit_zones.push(HitZone { rect: lyr_btn, action: HitAction::ToggleLyrics });
        self.hit_zones.push(HitZone { rect: vin_btn, action: HitAction::ToggleVinyl });
        self.hit_zones.push(HitZone { rect: flt_btn, action: HitAction::ToggleFloatingLyrics });

        // Timeline scrubber (`#15`: Line or Waveform with hover timestamp tooltip)
        let bar_y = left.y + 108.0;
        let bar_rect = RectF::new(left.x + 16.0, bar_y, left.w - 32.0, 22.0);
        let hov_info = if self.config.media.scrubber_hover_tip && bar_rect.contains(self.mouse_x, self.mouse_y) && self.media_snap.duration_ms > 0 {
            let frac = ((self.mouse_x - bar_rect.x) / bar_rect.w).clamp(0.0, 1.0);
            Some((self.mouse_x, fmt_mmss((dur_ms as f32 * frac) as i64)))
        } else {
            None
        };
        if self.config.media.scrubber_mode == crate::theme::ScrubberMode::Waveform {
            r.draw_waveform_scrubber(
                bar_rect.x,
                bar_rect.y,
                bar_rect.w,
                bar_rect.h,
                prog,
                &self.media_snap.track_key,
                bass_energy,
                self.started_at.elapsed().as_secs_f32(),
                self.config.media.scrubber_animated_peaks && self.media_snap.is_playing,
                accent,
                pal.surface_hover,
                hov_info.as_ref().map(|(hx, _)| *hx),
                hov_info.as_ref().map(|(_, lbl)| lbl.as_str()),
                pal,
            );
        } else {
            r.fill_rounded_rect(bar_rect.x, bar_y + 8.0, bar_rect.w, 5.0, 2.5, pal.surface_hover);
            r.fill_rounded_rect(bar_rect.x, bar_y + 8.0, bar_rect.w * prog, 5.0, 2.5, accent);
            r.fill_circle(bar_rect.x + bar_rect.w * prog, bar_y + 10.5, 5.5, pal.text_primary);
        }
        self.hit_zones.push(HitZone { rect: bar_rect, action: HitAction::MediaSeek(0.0) });

        r.draw_text(&fmt_mmss(pos_ms), left.x + 16.0, bar_y + 22.0, 56.0, 16.0, 10.5, FontWeight::Medium, TextAlign::Left, false, pal.text_muted);
        r.draw_text(&fmt_mmss(self.media_snap.duration_ms), left.x + left.w - 72.0, bar_y + 22.0, 56.0, 16.0, 10.5, FontWeight::Medium, TextAlign::Right, false, pal.text_muted);

        // Bespoke vector transport controls
        let cy = left.y + (left.h - 36.0).max(168.0);
        let cx = left.x + left.w * 0.5;
        let prev_r = RectF::new(cx - 82.0, cy - 18.0, 38.0, 36.0);
        let play_r = RectF::new(cx - 24.0, cy - 24.0, 48.0, 48.0);
        let next_r = RectF::new(cx + 44.0, cy - 18.0, 38.0, 36.0);

        self.draw_icon_btn(r, prev_r, Icon::Prev, false, pal);
        let play_bg = if play_r.contains(self.mouse_x, self.mouse_y) { pal.text_primary } else { accent };
        let play_fg = if play_r.contains(self.mouse_x, self.mouse_y) { pal.bg_bottom } else { rgba(255, 255, 255, 1.0) };
        r.fill_circle(cx, cy, 22.0, play_bg);
        draw_icon(r, if self.media_snap.is_playing { Icon::Pause } else { Icon::Play }, cx + if self.media_snap.is_playing { 0.0 } else { 1.5 }, cy, 16.5, play_fg);
        self.draw_icon_btn(r, next_r, Icon::Next, false, pal);

        self.hit_zones.push(HitZone { rect: prev_r, action: HitAction::MediaPrev });
        self.hit_zones.push(HitZone { rect: play_r, action: HitAction::MediaPlayPause });
        self.hit_zones.push(HitZone { rect: next_r, action: HitAction::MediaNext });

        // Right: Synced Lyrics (with Soft Alpha Fade & Click-to-Seek!) or Quick Glance
        r.draw_card_surface(right.x, right.y, right.w, right.h, 16.0, pal, self.mouse_x, self.mouse_y, reveal);

        if self.show_lyrics && !(self.privacy_masked && self.config.privacy.boss_mask_lyrics) {
            let eff_pos_ms = self.effective_lyrics_pos_ms();
            let lw = self.lyrics_track.window_karaoke(eff_pos_ms, self.media_snap.duration_ms);
            let (prev_ms, next_ms, next2_ms) = self.lyrics_track.window_seek_targets(eff_pos_ms);
            let is_synced = self.media_snap.has_session && self.lyrics_track.is_synced();
            let has_plain = self.media_snap.has_session && !self.lyrics_track.plain.is_empty();
            let cur_display = if lw.cur.is_empty() || lw.cur == "No track playing" {
                s.waiting_lyrics()
            } else if lw.cur == "No lyrics for this track" || lw.cur == "No synced lyrics found" {
                s.no_lyrics_found()
            } else if lw.cur == "Lyrics offline" {
                s.lyrics_offline()
            } else {
                lw.cur
            };
            if is_synced {
                let elapsed = self.started_at.elapsed().as_secs_f32();
                if let Some([c0, c1, _]) = self.album_mesh {
                    r.draw_ambient_glow(right.x + right.w * 0.35, right.y + 78.0, right.w * 0.48, 76.0, c0, 0.19);
                    r.draw_ambient_glow(
                        right.x + right.w * (0.68 + (elapsed * 0.6).sin() * 0.06),
                        right.y + 114.0,
                        right.w * 0.42,
                        68.0,
                        c1,
                        0.15,
                    );
                } else {
                    r.draw_ambient_glow(right.x + right.w * 0.44, right.y + 84.0, right.w * 0.50, 76.0, accent, 0.18);
                }

                draw_icon(r, Icon::Music, right.x + 20.0, right.y + 16.0, 9.5, accent);
                r.draw_text(
                    s.live_lyrics_badge(),
                    right.x + 29.0,
                    right.y + 9.0,
                    108.0,
                    14.0,
                    8.5,
                    FontWeight::Bold,
                    TextAlign::Left,
                    false,
                    accent,
                );

                let minus_b = RectF::new(right.x + right.w - 94.0, right.y + 7.0, 20.0, 18.0);
                let val_b = RectF::new(right.x + right.w - 72.0, right.y + 7.0, 40.0, 18.0);
                let plus_b = RectF::new(right.x + right.w - 30.0, right.y + 7.0, 20.0, 18.0);
                if self.lyrics_offset_ms == 0 {
                    if let Some(song_dur) = self.lyrics_track.song_duration_ms {
                        let diff = self.media_snap.duration_ms - song_dur;
                        if (3_500..=35_000).contains(&diff) {
                            let mv_secs = (diff as f32 / 1000.0).round() as i64;
                            let mv_b = RectF::new(minus_b.x - 58.0, right.y + 7.0, 54.0, 18.0);
                            self.draw_btn(r, mv_b, &format!("MV -{mv_secs}s"), true, pal);
                            self.hit_zones.push(HitZone {
                                rect: mv_b,
                                action: HitAction::LyricsOffsetAdjust(-(mv_secs * 1000)),
                            });
                        } else if (-25_000..=-1_800).contains(&diff) {
                            let add_secs = ((-diff) as f32 / 1000.0).round() as i64;
                            let sync_b = RectF::new(minus_b.x - 62.0, right.y + 7.0, 58.0, 18.0);
                            self.draw_btn(r, sync_b, &format!("Sync +{add_secs}s"), true, pal);
                            self.hit_zones.push(HitZone {
                                rect: sync_b,
                                action: HitAction::LyricsOffsetAdjust(add_secs * 1000),
                            });
                        }
                    }
                }
                let off_secs = self.lyrics_offset_ms as f32 / 1000.0;
                let off_lbl = if self.lyrics_offset_ms == 0 {
                    "0.0s".to_string()
                } else {
                    format!("{off_secs:+.1}s")
                };
                self.draw_btn(r, minus_b, "-", false, pal);
                self.draw_btn(r, val_b, &off_lbl, self.lyrics_offset_ms != 0, pal);
                self.draw_btn(r, plus_b, "+", false, pal);
                self.hit_zones.push(HitZone { rect: minus_b, action: HitAction::LyricsOffsetAdjust(-250) });
                self.hit_zones.push(HitZone { rect: val_b, action: HitAction::LyricsOffsetReset });
                self.hit_zones.push(HitZone { rect: plus_b, action: HitAction::LyricsOffsetAdjust(250) });

                // Soft Top/Bottom Vertical Alpha Dissolve Stage (zero harsh clipping!)
                let stage_top = right.y + 24.0;
                let stage_h = (right.h - 54.0).max(90.0);
                let sy = self.lyrics_scroll.value;
                r.push_clip(right.x + 6.0, stage_top, right.w - 12.0, stage_h);
                r.push_vertical_fade_layer(right.x + 6.0, stage_top, right.w - 12.0, stage_h, 18.0);

                if lw.in_intro {
                    let dot_y = right.y + 68.0 + sy;
                    for i in 0..3 {
                        let threshold = (i as f32 + 1.0) / 3.5;
                        let lit = ((lw.line_progress - (i as f32 * 0.28)) / 0.28).clamp(0.25, 1.0);
                        let col = if lw.line_progress >= threshold {
                            accent
                        } else {
                            windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: lit * 0.85, ..pal.text_primary }
                        };
                        r.fill_circle(right.x + 28.0 + i as f32 * 15.0, dot_y, 3.8, col);
                    }
                    let n1_rect = RectF::new(right.x + 18.0, right.y + 92.0 + sy, right.w - 32.0, 25.0);
                    if n1_rect.contains(self.mouse_x, self.mouse_y) && !lw.next.is_empty() {
                        r.fill_rounded_rect(n1_rect.x, n1_rect.y, n1_rect.w, n1_rect.h, 7.0, pal.surface_hover);
                    }
                    let next_col = windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: 0.58, ..pal.text_primary };
                    r.draw_text(lw.next, right.x + 22.0, n1_rect.y, right.w - 40.0, 25.0, 13.5, FontWeight::Medium, TextAlign::Left, false, next_col);
                    if let Some(tms) = next_ms {
                        self.hit_zones.push(HitZone { rect: n1_rect, action: HitAction::MediaSeekMs(tms) });
                    }
                    let next2_col = windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: 0.26, ..pal.text_primary };
                    r.draw_text(lw.next2, right.x + 22.0, right.y + 120.0 + sy, right.w - 40.0, 24.0, 12.0, FontWeight::Regular, TextAlign::Left, false, next2_col);
                } else {
                    // 1. Click-to-Seek Previous line
                    let prev_rect = RectF::new(right.x + 18.0, right.y + 26.0 + sy, right.w - 32.0, 24.0);
                    let prev_hov = prev_rect.contains(self.mouse_x, self.mouse_y) && !lw.prev.is_empty();
                    if prev_hov {
                        r.fill_rounded_rect(prev_rect.x, prev_rect.y, prev_rect.w, prev_rect.h, 7.0, pal.surface_hover);
                    }
                    let prev_col = windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F {
                        a: if prev_hov { 0.72 } else if self.config.media.depth_lyrics_enabled { 0.24 } else { 0.38 },
                        ..pal.text_primary
                    };
                    let prev_fs = if self.config.media.depth_lyrics_enabled { 11.2 } else { 12.2 };
                    r.draw_text(lw.prev, right.x + 24.0, prev_rect.y, right.w - 40.0, 24.0, prev_fs, FontWeight::Regular, TextAlign::Left, false, prev_col);
                    if let Some(tms) = prev_ms {
                        if !lw.prev.is_empty() {
                            self.hit_zones.push(HitZone { rect: prev_rect, action: HitAction::MediaSeekMs(tms) });
                        }
                    }

                    // 2. Active Karaoke Line (`#16` Kinetic word-pop scale + optional dual-language sub-line!)
                    let act_y = right.y + 51.0 + sy;
                    let has_tr = self.config.media.dual_lang_lyrics
                        && self.translated_lyrics.get(lw.active_idx).map(|s| !s.is_empty()).unwrap_or(false);
                    let act_h = if has_tr { 42.0 } else { 58.0 };
                    let cur_chars = cur_display.chars().count();
                    let base_font = if cur_chars > 46 {
                        13.6
                    } else if cur_chars > 32 {
                        14.8
                    } else {
                        16.4
                    };
                    let mid_vocal = (self.spectrum_bands[4] + self.spectrum_bands[5]) * 0.5;
                    let pop_mul = if self.config.media.word_pop_enabled && self.effective_motion_enabled() {
                        1.0 + (self.config.media.word_pop_scale - 1.0) * (0.45 + mid_vocal * 0.55)
                    } else {
                        1.0
                    };
                    let act_font = (base_font * pop_mul).min(19.0);
                    let bar_h = 16.0 + lw.line_progress * 18.0;
                    r.fill_rounded_rect(right.x + 14.0, act_y + (act_h - bar_h) * 0.5, 3.2, bar_h, 1.6, accent);
                    let unsung_col = windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: 0.30, ..pal.text_primary };
                    r.draw_karaoke_text(
                        cur_display,
                        right.x + 24.0,
                        act_y,
                        right.w - 38.0,
                        act_h,
                        act_font,
                        FontWeight::Bold,
                        TextAlign::Left,
                        true,
                        lw.line_progress,
                        pal.text_primary,
                        accent,
                        unsung_col,
                    );
                    if has_tr {
                        if let Some(tr_line) = self.translated_lyrics.get(lw.active_idx) {
                            r.draw_text(
                                tr_line,
                                right.x + 24.0,
                                act_y + 39.0,
                                right.w - 40.0,
                                18.0,
                                10.6,
                                FontWeight::Medium,
                                TextAlign::Left,
                                false,
                                D2D1_COLOR_F { a: 0.86, ..accent },
                            );
                        }
                    }

                    // 3. Click-to-Seek Next line
                    let next_rect = RectF::new(right.x + 18.0, right.y + 112.0 + sy, right.w - 32.0, 24.0);
                    let next_hov = next_rect.contains(self.mouse_x, self.mouse_y) && !lw.next.is_empty();
                    if next_hov {
                        r.fill_rounded_rect(next_rect.x, next_rect.y, next_rect.w, next_rect.h, 7.0, pal.surface_hover);
                    }
                    let next_col = windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F {
                        a: if next_hov { 0.85 } else { 0.50 },
                        ..pal.text_primary
                    };
                    r.draw_text(lw.next, right.x + 24.0, next_rect.y, right.w - 40.0, 24.0, 13.0, FontWeight::Medium, TextAlign::Left, false, next_col);
                    if let Some(tms) = next_ms {
                        if !lw.next.is_empty() {
                            self.hit_zones.push(HitZone { rect: next_rect, action: HitAction::MediaSeekMs(tms) });
                        }
                    }

                    // 4. Click-to-Seek Next+2 line
                    let next2_rect = RectF::new(right.x + 18.0, right.y + 137.0 + sy, right.w - 32.0, 22.0);
                    let next2_hov = next2_rect.contains(self.mouse_x, self.mouse_y) && !lw.next2.is_empty();
                    if next2_hov {
                        r.fill_rounded_rect(next2_rect.x, next2_rect.y, next2_rect.w, next2_rect.h, 7.0, pal.surface_hover);
                    }
                    let next2_col = windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F {
                        a: if next2_hov { 0.65 } else { 0.22 },
                        ..pal.text_primary
                    };
                    r.draw_text(lw.next2, right.x + 24.0, next2_rect.y, right.w - 40.0, 22.0, 11.5, FontWeight::Regular, TextAlign::Left, false, next2_col);
                    if let Some(tms) = next2_ms {
                        if !lw.next2.is_empty() {
                            self.hit_zones.push(HitZone { rect: next2_rect, action: HitAction::MediaSeekMs(tms) });
                        }
                    }
                }

                r.pop_opacity_layer();
                r.pop_clip();
            } else if has_plain {
                draw_icon(r, Icon::Music, right.x + 20.0, right.y + 16.0, 9.5, pal.text_muted);
                r.draw_text(
                    s.plain_lyrics_badge(),
                    right.x + 29.0,
                    right.y + 9.0,
                    155.0,
                    14.0,
                    8.5,
                    FontWeight::SemiBold,
                    TextAlign::Left,
                    false,
                    pal.text_muted,
                );
                let up_b = RectF::new(right.x + right.w - 56.0, right.y + 7.0, 22.0, 18.0);
                let dn_b = RectF::new(right.x + right.w - 30.0, right.y + 7.0, 22.0, 18.0);
                self.draw_btn(r, up_b, "▲", false, pal);
                self.draw_btn(r, dn_b, "▼", false, pal);
                self.hit_zones.push(HitZone { rect: up_b, action: HitAction::PlainLyricsScroll(-2) });
                self.hit_zones.push(HitZone { rect: dn_b, action: HitAction::PlainLyricsScroll(2) });

                let start = self
                    .plain_lyrics_scroll
                    .min(self.lyrics_track.plain.len().saturating_sub(1));
                for (i, line) in self.lyrics_track.plain.iter().skip(start).take(5).enumerate() {
                    let ly = right.y + 32.0 + i as f32 * 25.0;
                    let col = if i == 0 { pal.text_primary } else { pal.text_secondary };
                    r.draw_text(
                        line,
                        right.x + 18.0,
                        ly,
                        right.w - 36.0,
                        24.0,
                        if i == 0 { 13.0 } else { 12.0 },
                        if i == 0 { FontWeight::SemiBold } else { FontWeight::Regular },
                        TextAlign::Left,
                        false,
                        col,
                    );
                }
            } else {
                let icx = right.x + right.w * 0.5;
                let icy = right.y + right.h * 0.5 - 24.0;
                r.fill_circle(icx, icy, 22.0, pal.surface_hover);
                draw_icon(r, Icon::Music, icx, icy, 19.0, pal.text_muted);
                r.draw_text(
                    cur_display,
                    right.x + 26.0,
                    icy + 32.0,
                    right.w - 52.0,
                    48.0,
                    12.5,
                    FontWeight::Medium,
                    TextAlign::Center,
                    true,
                    pal.text_secondary,
                );
            }
        } else {
            let now = LocalDateTime::now();
            let (pname, ptime, prem) = self.prayer_times.next_prayer(now, s.id);
            let cond = s.weather_condition(&self.weather.symbol_code);
            r.draw_text(
                &format!("{}  ·  {:.0}°C  ({})", self.weather.city, self.weather.temp_c, cond),
                right.x + 18.0, right.y + 22.0, right.w - 36.0, 26.0, 14.5, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary,
            );
            r.draw_text(
                &format!("{}: {pname} {ptime} ({} {})", s.prayer_title(), s.next_in(), format_countdown_localized(prem, s.id)),
                right.x + 18.0, right.y + 62.0, right.w - 36.0, 22.0, 12.5, FontWeight::Medium, TextAlign::Left, false, pal.prayer,
            );
            r.draw_text(
                &format!("↓ {}  ·  ↑ {}", format_net_speed(self.sys_metrics.net_down_bps), format_net_speed(self.sys_metrics.net_up_bps)),
                right.x + 18.0, right.y + 98.0, right.w - 36.0, 22.0, 12.5, FontWeight::Medium, TextAlign::Left, false, pal.water,
            );
            r.draw_text(
                &format!("CPU {}%  ·  RAM {}%  ·  {} {}%", self.sys_metrics.cpu_pct, self.sys_metrics.ram_pct, s.battery_title(), self.battery.percent),
                right.x + 18.0, right.y + 134.0, right.w - 36.0, 22.0, 12.0, FontWeight::Regular, TextAlign::Left, false, pal.text_secondary,
            );
        }

        if self.media_snap.has_session && self.media_snap.is_playing {
            let sp_w = right.w - 32.0;
            let sp_x = right.x + 16.0;
            let sp_h = 28.0;
            let base_y = right.y + right.h - 10.0;
            let t = self.started_at.elapsed().as_secs_f32();
            let live_sum: f32 = self.spectrum_bands.iter().sum();
            let display_bands: [f32; NUM_BANDS] = std::array::from_fn(|i| {
                if live_sum > 0.04 {
                    self.spectrum_bands[i]
                } else {
                    0.12 + 0.14 * (t * 4.5 + i as f32 * 0.6).sin().abs()
                }
            });
            match self.config.media.viz_expanded {
                crate::theme::VisualizerMode::Off | crate::theme::VisualizerMode::RadialHalo => {}
                crate::theme::VisualizerMode::SoundJelly => {
                    r.draw_sound_jelly_viz(sp_x, base_y - sp_h, sp_w, sp_h, &display_bands, accent);
                }
                crate::theme::VisualizerMode::MirroredWave => {
                    r.draw_mirrored_wave_viz(sp_x, base_y - sp_h, sp_w, sp_h, &display_bands, accent);
                }
                crate::theme::VisualizerMode::AnalogVu => {
                    r.draw_analog_vu_viz(sp_x, base_y - 30.0, sp_w, 30.0, &display_bands, accent, pal.is_light);
                }
                crate::theme::VisualizerMode::Bars => {
                    let bar_step = sp_w / (NUM_BANDS as f32);
                    let bar_w = (bar_step * 0.56).clamp(5.0, 14.0);
                    for i in 0..NUM_BANDS {
                        let lv = display_bands[i];
                        let bh = 3.0 + lv.clamp(0.0, 1.0) * 24.0;
                        let bx = sp_x + i as f32 * bar_step + (bar_step - bar_w) * 0.5;
                        let col = windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F {
                            a: 0.45 + lv * 0.52,
                            ..accent
                        };
                        r.fill_rounded_rect(bx, base_y - bh, bar_w, bh, bar_w * 0.5, col);
                    }
                }
            }
        }
    }

    fn render_tab_widgets(&mut self, r: &D2DRenderer, body: RectF, pal: &Palette) {
        let s = self.s();
        let reveal = self.config.iridescent_rim;
        let page = self.config.widget_page % 3;
        let wx_off = self.widget_slide_x.value;
        let card_h = body.h - 30.0;
        let half_w = (body.w - 12.0) * 0.5;
        let half_h = (card_h - 10.0) * 0.5;

        let c00 = RectF::new(body.x + wx_off, body.y, half_w, half_h);
        let c10 = RectF::new(body.x + wx_off + half_w + 12.0, body.y, half_w, half_h);
        let c01 = RectF::new(body.x + wx_off, body.y + half_h + 10.0, half_w, half_h);
        let c11 = RectF::new(body.x + wx_off + half_w + 12.0, body.y + half_h + 10.0, half_w, half_h);
        let now = LocalDateTime::now();
        let t = self.started_at.elapsed().as_secs_f32();

        match page {
            0 => {
                // 1. Weather (Smooth Catmull-Rom Bezier Curve + Micro Weather Atmosphere Particles!)
                r.draw_card_surface(c00.x, c00.y, c00.w, c00.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                self.hit_zones.push(HitZone { rect: c00, action: HitAction::ToggleWeatherHourly });

                // Atmospheric micro-particles inside Weather card
                let wcode = self.weather.symbol_code.as_str();
                r.push_clip(c00.x + 2.0, c00.y + 2.0, c00.w - 4.0, c00.h - 4.0);
                if wcode.contains("rain") || wcode.contains("thunder") {
                    for i in 0..8 {
                        let ph = (t * 1.4 + i as f32 * 0.37) % 1.0;
                        let rx = c00.x + 24.0 + (i as f32 * 36.0) % (c00.w - 36.0) - ph * 10.0;
                        let ry = c00.y + ph * c00.h;
                        r.draw_line(rx, ry, rx - 3.5, ry + 9.0, 1.1, rgba(110, 200, 255, 0.26));
                    }
                } else if wcode.contains("snow") {
                    for i in 0..7 {
                        let ph = (t * 0.55 + i as f32 * 0.29) % 1.0;
                        let sx = c00.x + 20.0 + (i as f32 * 41.0) % (c00.w - 30.0) + (t + i as f32).sin() * 5.0;
                        let sy = c00.y + ph * c00.h;
                        r.fill_circle(sx, sy, 1.8, rgba(255, 255, 255, 0.32));
                    }
                } else if wcode.contains("clear") || wcode.contains("fair") {
                    r.draw_ambient_glow(c00.x + c00.w - 34.0, c00.y + 20.0, 68.0, 52.0, pal.warning, 0.14);
                }
                r.pop_clip();

                if self.weather_show_hourly && self.weather.hourly.len() >= 2 {
                    r.draw_text(&format!("{} · {}", self.weather.city, s.hourly_title()), c00.x + 14.0, c00.y + 8.0, c00.w - 28.0, 16.0, 11.0, FontWeight::SemiBold, TextAlign::Left, false, pal.warning);
                    let pts = &self.weather.hourly;
                    let n = pts.len().min(6);
                    let min_t = pts[..n].iter().map(|p| p.temp_c).fold(f32::INFINITY, f32::min);
                    let max_t = pts[..n].iter().map(|p| p.temp_c).fold(f32::NEG_INFINITY, f32::max);
                    let span = (max_t - min_t).max(2.0);
                    let step_x = (c00.w - 44.0) / ((n - 1).max(1) as f32);
                    let gx0 = c00.x + 22.0;
                    let gy_bot = c00.y + c00.h - 24.0;
                    let gh = 26.0;
                    let mut spline_pts: Vec<(f32, f32)> = Vec::with_capacity(n);
                    for (i, pt_h) in pts.iter().take(n).enumerate() {
                        let cx = gx0 + i as f32 * step_x;
                        let cy = gy_bot - ((pt_h.temp_c - min_t) / span) * gh;
                        spline_pts.push((cx, cy));
                    }
                    r.draw_smooth_area_curve(&spline_pts, gy_bot + 5.0, 2.2, pal.warning, 0.28);
                    for (i, &(cx, cy)) in spline_pts.iter().enumerate() {
                        r.fill_circle(cx, cy, 3.2, pal.text_primary);
                        r.draw_text(&format!("{:.0}°", pts[i].temp_c), cx - 18.0, cy - 16.0, 36.0, 14.0, 9.5, FontWeight::Bold, TextAlign::Center, false, pal.text_primary);
                        r.draw_text(&pts[i].hour[..2.min(pts[i].hour.len())], cx - 16.0, c00.y + c00.h - 17.0, 32.0, 14.0, 9.0, FontWeight::Medium, TextAlign::Center, false, pal.text_muted);
                    }
                } else {
                    draw_icon(r, Icon::Sun, c00.x + 22.0, c00.y + 22.0, 15.0, pal.warning);
                    r.draw_text(&self.weather.city, c00.x + 36.0, c00.y + 12.0, 150.0, 20.0, 13.5, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
                    r.draw_text(s.weather_condition(&self.weather.symbol_code), c00.x + 16.0, c00.y + 40.0, 160.0, 20.0, 12.5, FontWeight::Medium, TextAlign::Left, false, pal.text_secondary);
                    r.draw_text(&format!("{:.0}° / {:.0}°  ·  {}%", self.weather.high_c, self.weather.low_c, self.weather.humidity), c00.x + 16.0, c00.y + 64.0, 180.0, 18.0, 11.0, FontWeight::Regular, TextAlign::Left, false, pal.text_muted);
                    r.draw_text(&format!("{:.0}°", self.weather.temp_c), c00.x + c00.w - 92.0, c00.y + 18.0, 78.0, 54.0, 34.0, FontWeight::Bold, TextAlign::Right, false, pal.text_primary);
                }

                // 2. Prayer Times
                r.draw_card_surface(c10.x, c10.y, c10.w, c10.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                let (pname, ptime, prem) = self.prayer_times.next_prayer(now, s.id);
                draw_icon(r, Icon::Moon, c10.x + 22.0, c10.y + 22.0, 14.0, pal.prayer);
                r.draw_text(&format!("{pname}  {ptime}"), c10.x + 36.0, c10.y + 10.0, 150.0, 24.0, 14.5, FontWeight::Bold, TextAlign::Left, false, pal.text_primary);
                r.draw_text(&format!("{} {}", s.next_in(), format_countdown_localized(prem, s.id)), c10.x + c10.w - 110.0, c10.y + 12.0, 96.0, 20.0, 11.5, FontWeight::SemiBold, TextAlign::Right, false, pal.prayer);
                let entries = if s.id { self.prayer_times.entries() } else { self.prayer_times.entries_en() };
                let step = (c10.w - 20.0) / 5.0;
                for (i, (n, m)) in entries.iter().enumerate() {
                    let ex = c10.x + 10.0 + i as f32 * step;
                    let is_next = *n == pname;
                    if is_next {
                        r.fill_rounded_rect(ex + 2.0, c10.y + 44.0, step - 4.0, 38.0, 8.0, pal.surface_active);
                    }
                    let short_n: String = n.chars().take(3).collect();
                    r.draw_text(&short_n, ex, c10.y + 47.0, step, 14.0, 9.5, FontWeight::Medium, TextAlign::Center, false, if is_next { pal.accent } else { pal.text_muted });
                    r.draw_text(&format_mins(*m), ex, c10.y + 62.0, step, 16.0, 10.5, FontWeight::SemiBold, TextAlign::Center, false, if is_next { pal.text_primary } else { pal.text_secondary });
                }

                // 3. System Monitor (CPU + RAM + Smooth Bezier Network Sparkline!)
                r.draw_card_surface(c01.x, c01.y, c01.w, c01.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                r.draw_text(s.system_perf(), c01.x + 14.0, c01.y + 8.0, 120.0, 16.0, 11.5, FontWeight::SemiBold, TextAlign::Left, false, pal.accent);
                r.draw_text(
                    &format!("↓ {}  ↑ {}", format_net_speed(self.sys_metrics.net_down_bps), format_net_speed(self.sys_metrics.net_up_bps)),
                    c01.x + 122.0, c01.y + 8.0, c01.w - 134.0, 16.0, 10.0, FontWeight::SemiBold, TextAlign::Right, false, pal.success,
                );
                r.draw_text(&format!("CPU {}%", self.sys_metrics.cpu_pct), c01.x + 14.0, c01.y + 28.0, 80.0, 15.0, 10.5, FontWeight::Medium, TextAlign::Left, false, pal.text_primary);
                r.fill_rounded_rect(c01.x + 92.0, c01.y + 32.0, c01.w - 106.0, 6.0, 3.0, pal.surface_hover);
                r.fill_rounded_rect(c01.x + 92.0, c01.y + 32.0, (c01.w - 106.0) * (self.sys_metrics.cpu_pct as f32 / 100.0), 6.0, 3.0, pal.accent);

                r.draw_text(
                    &format!("RAM {:.1}/{:.0}G", self.sys_metrics.ram_used_gb, self.sys_metrics.ram_total_gb),
                    c01.x + 14.0, c01.y + 46.0, 84.0, 15.0, 10.5, FontWeight::Medium, TextAlign::Left, false, pal.text_secondary,
                );
                r.fill_rounded_rect(c01.x + 92.0, c01.y + 50.0, c01.w - 106.0, 6.0, 3.0, pal.surface_hover);
                r.fill_rounded_rect(c01.x + 92.0, c01.y + 50.0, (c01.w - 106.0) * (self.sys_metrics.ram_pct as f32 / 100.0), 6.0, 3.0, pal.success);

                let sx0 = c01.x + 14.0;
                let sw_net = c01.w - 28.0;
                let sbase = c01.y + c01.h - 9.0;
                let sh_max = 18.0;
                let hist = &self.sys_metrics.net_history;
                let mut net_pts: Vec<(f32, f32)> = Vec::with_capacity(NET_HISTORY_LEN);
                for (i, &val) in hist.iter().enumerate() {
                    let x = sx0 + (i as f32 / (NET_HISTORY_LEN - 1) as f32) * sw_net;
                    let y = sbase - val * sh_max;
                    net_pts.push((x, y));
                }
                r.draw_smooth_area_curve(&net_pts, sbase + 1.0, 1.8, pal.water, 0.24);

                // 4. Battery
                r.draw_card_surface(c11.x, c11.y, c11.w, c11.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                let bp = (self.battery.percent as f32 / 100.0).clamp(0.0, 1.0);
                let bcol = if self.battery.percent <= 20 && !self.battery.charging { pal.danger } else { pal.success };
                r.draw_progress_ring(c11.x + 42.0, c11.y + c11.h * 0.5, 24.0, 5.0, bp, pal.surface_hover, bcol);
                r.draw_text(&format!("{}%", self.battery.percent), c11.x + 18.0, c11.y + c11.h * 0.5 - 10.0, 48.0, 20.0, 11.0, FontWeight::Bold, TextAlign::Center, false, pal.text_primary);
                let st_lbl = if !self.battery.has_battery {
                    s.ac_desktop()
                } else if self.battery.charging {
                    s.charging()
                } else {
                    s.on_battery()
                };
                r.draw_text(s.battery_title(), c11.x + 78.0, c11.y + 14.0, 180.0, 18.0, 11.5, FontWeight::Medium, TextAlign::Left, false, pal.text_secondary);
                r.draw_text(st_lbl, c11.x + 78.0, c11.y + 34.0, 190.0, 22.0, 13.5, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
                let rem_str = match self.battery.remaining_minutes {
                    Some(m) => format!("~{} {}", format_countdown_localized(m as i32, s.id), s.remaining()),
                    None => s.power_healthy().to_string(),
                };
                r.draw_text(&rem_str, c11.x + 78.0, c11.y + 58.0, 190.0, 18.0, 11.0, FontWeight::Regular, TextAlign::Left, false, pal.text_muted);
            }
            1 => {
                // 5. Focus Today + 1-Click Quick Timers
                r.draw_card_surface(c00.x, c00.y, c00.w, c00.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                r.draw_text(s.focus_today(), c00.x + 14.0, c00.y + 10.0, 120.0, 18.0, 11.5, FontWeight::Medium, TextAlign::Left, false, pal.warning);
                let fh = self.data.focus_minutes_today / 60;
                let fm = self.data.focus_minutes_today % 60;
                let hu = if s.id { 'j' } else { 'h' };
                r.draw_text(&format!("{fh}{hu} {fm}m"), c00.x + 14.0, c00.y + 30.0, 120.0, 28.0, 22.0, FontWeight::Bold, TextAlign::Left, false, pal.text_primary);
                r.draw_text(&format!("{} {}", self.data.focus_sessions_today, s.sessions_done()), c00.x + 14.0, c00.y + 62.0, 130.0, 18.0, 10.5, FontWeight::Regular, TextAlign::Left, false, pal.text_secondary);

                let qx = c00.x + c00.w - 134.0;
                r.draw_text(s.quick_timer(), qx, c00.y + 10.0, 120.0, 16.0, 10.5, FontWeight::SemiBold, TextAlign::Left, false, pal.accent);
                if self.quick_timer_running {
                    let qm = self.quick_timer_rem / 60;
                    let qs = self.quick_timer_rem % 60;
                    r.draw_text(&format!("{qm:02}:{qs:02}"), qx, c00.y + 30.0, 82.0, 26.0, 18.0, FontWeight::Bold, TextAlign::Left, false, pal.accent);
                    let cancel_b = RectF::new(qx + 86.0, c00.y + 32.0, 34.0, 24.0);
                    self.draw_icon_btn(r, cancel_b, Icon::Close, false, pal);
                    self.hit_zones.push(HitZone { rect: cancel_b, action: HitAction::CancelQuickTimer });
                } else {
                    let presets: [(u32, &str); 4] = [(3, "3m"), (5, "5m"), (15, "15m"), (20, "20m")];
                    for (idx, (mins, lbl)) in presets.iter().enumerate() {
                        let col = (idx % 2) as f32;
                        let row = (idx / 2) as f32;
                        let b = RectF::new(qx + col * 62.0, c00.y + 30.0 + row * 28.0, 56.0, 23.0);
                        self.draw_btn(r, b, lbl, false, pal);
                        self.hit_zones.push(HitZone { rect: b, action: HitAction::StartQuickTimer(*mins) });
                    }
                }

                // 6. This Week Strip
                r.draw_card_surface(c10.x, c10.y, c10.w, c10.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                r.draw_text(s.this_week(), c10.x + 16.0, c10.y + 10.0, 150.0, 18.0, 12.0, FontWeight::Medium, TextAlign::Left, false, pal.accent);
                let strip = week_strip(now, s.id);
                let sw = (c10.w - 24.0) / 7.0;
                for (i, (lbl, day, is_today)) in strip.iter().enumerate() {
                    let sx = c10.x + 12.0 + i as f32 * sw;
                    if *is_today {
                        r.fill_rounded_rect(sx + 3.0, c10.y + 32.0, sw - 6.0, 44.0, 10.0, pal.surface_active);
                    }
                    r.draw_text(&lbl.to_string(), sx, c10.y + 35.0, sw, 15.0, 10.0, FontWeight::Medium, TextAlign::Center, false, pal.text_muted);
                    r.draw_text(&day.to_string(), sx, c10.y + 52.0, sw, 20.0, 13.0, FontWeight::Bold, TextAlign::Center, false, if *is_today { pal.accent } else { pal.text_primary });
                }

                // 7. Countdown
                r.draw_card_surface(c01.x, c01.y, c01.w, c01.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                let d_left = days_until(now, self.data.countdown.year, self.data.countdown.month, self.data.countdown.day);
                r.draw_text(s.countdown_title(), c01.x + 16.0, c01.y + 12.0, 160.0, 18.0, 12.0, FontWeight::Medium, TextAlign::Left, false, pal.danger);
                r.draw_text(&format!("{}", d_left.max(0)), c01.x + 16.0, c01.y + 32.0, 90.0, 42.0, 30.0, FontWeight::Bold, TextAlign::Left, false, pal.text_primary);
                r.draw_text(s.days_to(), c01.x + 104.0, c01.y + 36.0, 160.0, 18.0, 11.5, FontWeight::Regular, TextAlign::Left, false, pal.text_muted);
                r.draw_text(&self.data.countdown.title, c01.x + 104.0, c01.y + 54.0, 180.0, 22.0, 13.5, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);

                // 8. World Clock
                r.draw_card_surface(c11.x, c11.y, c11.w, c11.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                r.draw_text(s.world_clock(), c11.x + 16.0, c11.y + 10.0, 150.0, 18.0, 12.0, FontWeight::Medium, TextAlign::Left, false, pal.accent);
                let utc = LocalDateTime::utc_now();
                for (i, wc) in self.data.world_clocks.iter().take(3).enumerate() {
                    let wy = c11.y + 29.0 + i as f32 * 19.0;
                    let sign = if wc.tz_offset_hours >= 0.0 { "+" } else { "" };
                    r.draw_text(&format!("{} (UTC{}{:.0})", wc.name, sign, wc.tz_offset_hours), c11.x + 16.0, wy, 180.0, 18.0, 11.5, FontWeight::Medium, TextAlign::Left, false, pal.text_secondary);
                    r.draw_text(&world_clock_hhmm(utc, wc.tz_offset_hours), c11.x + c11.w - 78.0, wy, 62.0, 18.0, 12.5, FontWeight::Bold, TextAlign::Right, false, pal.text_primary);
                }
            }
            _ => {
                let full_top = RectF::new(c00.x, c00.y, body.w, c00.h);
                r.draw_card_surface(full_top.x, full_top.y, full_top.w, full_top.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                r.draw_text(s.exchange_rates(), full_top.x + 16.0, full_top.y + 10.0, 200.0, 18.0, 12.0, FontWeight::SemiBold, TextAlign::Left, false, pal.success);
                let conv_btn = RectF::new(full_top.x + full_top.w - 110.0, full_top.y + 8.0, 96.0, 22.0);
                self.draw_btn(r, conv_btn, s.quick_fx_mode(), false, pal);
                self.hit_zones.push(HitZone { rect: conv_btn, action: HitAction::QuickSetMode(QuickMode::Currency) });

                let pairs = [("USD", "IDR"), ("EUR", "IDR"), ("SGD", "IDR"), ("JPY", "IDR")];
                let pw = (full_top.w - 32.0) / 4.0;
                for (i, (a, b)) in pairs.iter().enumerate() {
                    let px = full_top.x + 16.0 + i as f32 * pw;
                    let val = self.rates.convert(1.0, a, b).unwrap_or(0.0);
                    r.draw_text(&format!("1 {a} → {b}"), px, full_top.y + 36.0, pw - 8.0, 16.0, 11.0, FontWeight::Medium, TextAlign::Left, false, pal.text_muted);
                    r.draw_text(
                        &format!("{}{}", currency_symbol(b), format_currency(val, b)),
                        px, full_top.y + 54.0, pw - 8.0, 24.0, 15.0, FontWeight::Bold, TextAlign::Left, false, pal.text_primary,
                    );
                }

                r.draw_card_surface(c01.x, c01.y, c01.w, c01.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                let mp = moon_phase(now.year, now.month, now.day);
                let moon_dark = if pal.is_light { rgba(32, 40, 58, 0.88) } else { rgba(16, 20, 30, 0.96) };
                r.draw_moon_phase(
                    c01.x + 42.0,
                    c01.y + c01.h * 0.5,
                    20.0,
                    mp.phase_fraction as f32,
                    mp.illumination_pct as u8,
                    pal.warning,
                    moon_dark,
                    pal.border,
                );
                r.draw_text(s.moon_title(), c01.x + 76.0, c01.y + 12.0, 140.0, 16.0, 11.0, FontWeight::Medium, TextAlign::Left, false, pal.text_secondary);
                r.draw_text(s.moon_phase_name(mp.phase_idx), c01.x + 76.0, c01.y + 30.0, 190.0, 22.0, 14.0, FontWeight::Bold, TextAlign::Left, false, pal.text_primary);
                r.draw_text(
                    &format!("{}% {} · {} {} {}", mp.illumination_pct, s.illuminated(), s.full_moon_in(), mp.days_to_full_moon, s.days_short()),
                    c01.x + 76.0, c01.y + 56.0, 200.0, 18.0, 11.0, FontWeight::Regular, TextAlign::Left, false, pal.text_muted,
                );

                r.draw_card_surface(c11.x, c11.y, c11.w, c11.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
                draw_icon(r, Icon::Bluetooth, c11.x + 22.0, c11.y + 20.0, 13.0, pal.accent);
                r.draw_text(s.bt_devices_title(), c11.x + 34.0, c11.y + 11.0, 150.0, 18.0, 11.5, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
                let ctrl_b = RectF::new(c11.x + c11.w - 94.0, c11.y + 9.0, 82.0, 22.0);
                self.draw_btn(r, ctrl_b, s.open_control(), false, pal);
                self.hit_zones.push(HitZone { rect: ctrl_b, action: HitAction::ToggleControlCenter });

                if self.bt_batteries.is_empty() {
                    r.draw_text(
                        s.bt_none_connected(),
                        c11.x + 14.0, c11.y + 42.0, c11.w - 28.0, 36.0, 11.0, FontWeight::Regular, TextAlign::Left, true, pal.text_muted,
                    );
                } else {
                    for (i, (name, pct)) in self.bt_batteries.iter().take(2).enumerate() {
                        let by = c11.y + 38.0 + i as f32 * 22.0;
                        r.draw_text(name, c11.x + 14.0, by, c11.w - 80.0, 18.0, 11.0, FontWeight::Medium, TextAlign::Left, false, pal.text_primary);
                        let pcol = if *pct <= 20 { pal.danger } else { pal.success };
                        r.draw_text(&format!("{pct}%"), c11.x + c11.w - 58.0, by, 44.0, 18.0, 11.5, FontWeight::Bold, TextAlign::Right, false, pcol);
                    }
                }
            }
        }

        let py = body.y + card_h + 7.0;
        let mut px = body.x + (body.w - 336.0) * 0.5;
        for idx in 0..3 {
            let rect = RectF::new(px, py, 106.0, 23.0);
            self.draw_btn(r, rect, s.widget_page_label(idx), page == idx, pal);
            self.hit_zones.push(HitZone { rect, action: HitAction::WidgetPage(idx) });
            px += 115.0;
        }
    }

    fn render_tab_today(&mut self, r: &D2DRenderer, body: RectF, pal: &Palette) {
        let s = self.s();
        let reveal = self.config.iridescent_rim;
        let caret = self.caret_str();
        let w1 = 222.0;
        let w2 = 202.0;
        let w3 = body.w - w1 - w2 - 20.0;
        let r1 = RectF::new(body.x, body.y, w1, body.h);
        let r2 = RectF::new(body.x + w1 + 10.0, body.y, w2, body.h);
        let r3 = RectF::new(r2.x + w2 + 10.0, body.y, w3, body.h);

        // 1. Todo List + Hydration Water Tracker Pill (`💧 3/8`)
        r.draw_card_surface(r1.x, r1.y, r1.w, r1.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
        let done_cnt = self.data.todos.iter().filter(|t| t.done).count();
        r.draw_text(&format!("{} ({done_cnt}/{})", s.tasks_title(), self.data.todos.len()), r1.x + 12.0, r1.y + 10.0, 128.0, 18.0, 11.8, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);

        let water_b = RectF::new(r1.x + r1.w - 64.0, r1.y + 7.0, 54.0, 22.0);
        let whov = water_b.contains(self.mouse_x, self.mouse_y);
        r.fill_rounded_rect(water_b.x, water_b.y, water_b.w, water_b.h, 8.0, if whov { pal.surface_hover } else { pal.input_bg });
        draw_icon(r, Icon::WaterDrop, water_b.x + 12.0, water_b.y + 11.0, 10.5, pal.water);
        r.draw_text(&format!("{}/8", self.data.water_glasses_today), water_b.x + 21.0, water_b.y, 30.0, water_b.h, 10.2, FontWeight::Bold, TextAlign::Center, false, pal.water);
        self.hit_zones.push(HitZone { rect: water_b, action: HitAction::AddWaterGlass });

        let inp = RectF::new(r1.x + 10.0, r1.y + 34.0, r1.w - 20.0, 28.0);
        let focused = self.active_input == ActiveInput::TodoTitle;
        r.fill_rounded_rect(inp.x, inp.y, inp.w, inp.h, 9.0, pal.input_bg);
        if focused {
            r.stroke_rounded_rect(inp.x, inp.y, inp.w, inp.h, 9.0, 1.2, pal.accent);
        }
        let ph_owned: String = if self.todo_input.is_empty() {
            if focused {
                format!("{caret} {}", s.type_task_hint())
            } else {
                s.add_task_placeholder().into()
            }
        } else if focused {
            format!("{}{caret}", self.todo_input)
        } else {
            self.todo_input.clone()
        };
        r.draw_text(&ph_owned, inp.x + 10.0, inp.y, inp.w - 20.0, inp.h, 11.0, FontWeight::Regular, TextAlign::Left, false, if self.todo_input.is_empty() { pal.text_muted } else { pal.text_primary });
        self.hit_zones.push(HitZone { rect: inp, action: HitAction::TodoFocusInput });

        let mut ty = r1.y + 70.0;
        for item in self.data.todos.iter().take(5).cloned().collect::<Vec<_>>() {
            let row = RectF::new(r1.x + 10.0, ty, r1.w - 40.0, 26.0);
            let del = RectF::new(r1.x + r1.w - 28.0, ty + 2.0, 20.0, 22.0);
            if item.done {
                r.fill_circle(row.x + 9.0, row.y + 13.0, 6.5, pal.success);
            } else {
                r.stroke_circle(row.x + 9.0, row.y + 13.0, 6.0, 1.4, pal.text_muted);
            }
            let todo_display = if self.privacy_masked && self.config.privacy.boss_mask_todo {
                "••••••••••••"
            } else {
                &item.title
            };
            r.draw_text(todo_display, row.x + 22.0, row.y, row.w - 22.0, row.h, 11.5, FontWeight::Medium, TextAlign::Left, false, if item.done { pal.text_muted } else { pal.text_primary });
            draw_icon(r, Icon::Close, del.x + 10.0, del.y + 11.0, 8.5, pal.text_muted);
            self.hit_zones.push(HitZone { rect: row, action: HitAction::TodoToggle(item.id) });
            self.hit_zones.push(HitZone { rect: del, action: HitAction::TodoDelete(item.id) });
            ty += 29.0;
        }

        // 2. Interactive Calendar with Event/Task Dots & Click-to-Schedule!
        r.draw_card_surface(r2.x, r2.y, r2.w, r2.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
        let prev_m = RectF::new(r2.x + 8.0, r2.y + 8.0, 24.0, 24.0);
        let next_m = RectF::new(r2.x + r2.w - 32.0, r2.y + 8.0, 24.0, 24.0);
        self.draw_icon_btn(r, prev_m, Icon::ChevronLeft, false, pal);
        self.draw_icon_btn(r, next_m, Icon::ChevronRight, false, pal);
        self.hit_zones.push(HitZone { rect: prev_m, action: HitAction::CalendarPrevMonth });
        self.hit_zones.push(HitZone { rect: next_m, action: HitAction::CalendarNextMonth });

        let mtitle = format!("{} {}", month_full(self.cal_month, s.id), self.cal_year);
        r.draw_text(&mtitle, r2.x + 34.0, r2.y + 8.0, r2.w - 68.0, 24.0, 11.5, FontWeight::SemiBold, TextAlign::Center, false, pal.text_primary);

        let cols = if s.id { ['M', 'S', 'S', 'R', 'K', 'J', 'S'] } else { ['S', 'M', 'T', 'W', 'T', 'F', 'S'] };
        let cell_w = (r2.w - 16.0) / 7.0;
        for (i, c) in cols.iter().enumerate() {
            r.draw_text(&c.to_string(), r2.x + 8.0 + i as f32 * cell_w, r2.y + 38.0, cell_w, 16.0, 9.5, FontWeight::SemiBold, TextAlign::Center, false, pal.text_muted);
        }
        let now = LocalDateTime::now();
        let first_wd = weekday_of_date(self.cal_year, self.cal_month, 1) as usize;
        let total_days = days_in_month(self.cal_year, self.cal_month);
        for d in 1..=total_days {
            let slot = first_wd + (d as usize - 1);
            let row = slot / 7;
            let col = slot % 7;
            let cx = r2.x + 8.0 + col as f32 * cell_w;
            let cy = r2.y + 56.0 + row as f32 * 25.0;
            let cell_rect = RectF::new(cx, cy, cell_w, 24.0);
            let is_today = self.cal_year == now.year && self.cal_month == now.month && d == now.day;
            let is_sel = self.selected_cal_day == Some(d);
            let tag_prefix = format!("[{:02}/{:02}]", d, self.cal_month);
            let has_event = (self.data.countdown.year == self.cal_year
                && self.data.countdown.month == self.cal_month
                && self.data.countdown.day == d)
                || self.data.todos.iter().any(|t| !t.done && t.title.starts_with(&tag_prefix));

            if is_today {
                r.fill_circle(cx + cell_w * 0.5, cy + 12.0, 10.5, pal.accent);
            } else if is_sel {
                r.stroke_circle(cx + cell_w * 0.5, cy + 12.0, 10.0, 1.3, pal.accent);
            } else if cell_rect.contains(self.mouse_x, self.mouse_y) {
                r.fill_circle(cx + cell_w * 0.5, cy + 12.0, 9.5, pal.surface_hover);
            }
            r.draw_text(
                &d.to_string(),
                cx, cy, cell_w, 24.0, 10.5,
                if is_today || is_sel { FontWeight::Bold } else { FontWeight::Regular },
                TextAlign::Center, false,
                if is_today { rgba(255, 255, 255, 1.0) } else if col == 0 { pal.danger } else { pal.text_secondary },
            );
            if has_event {
                let dot_c = if is_today { rgba(255, 255, 255, 0.95) } else { pal.warning };
                r.fill_circle(cx + cell_w * 0.5, cy + 21.0, 1.9, dot_c);
            }
            self.hit_zones.push(HitZone { rect: cell_rect, action: HitAction::CalendarSelectDay(d) });
        }

        // 3. Pomodoro
        r.draw_card_surface(r3.x, r3.y, r3.w, r3.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
        let pmodes = [
            (PomodoroPhase::Focus, s.pomo_focus()),
            (PomodoroPhase::ShortBreak, s.pomo_short()),
            (PomodoroPhase::LongBreak, s.pomo_long()),
        ];
        let mw = (r3.w - 24.0) / 3.0;
        for (i, (ph, lbl)) in pmodes.iter().enumerate() {
            let b = RectF::new(r3.x + 10.0 + i as f32 * (mw + 2.0), r3.y + 12.0, mw, 22.0);
            self.draw_btn(r, b, lbl, self.pomodoro.phase == *ph, pal);
            self.hit_zones.push(HitZone { rect: b, action: HitAction::PomodoroMode(*ph) });
        }

        let ring_cx = r3.x + r3.w * 0.5;
        let ring_cy = r3.y + 88.0;
        let amb = self.ambient.current();
        if amb != AmbientSound::Off {
            let t = self.started_at.elapsed().as_secs_f32();
            let wave_col = windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: 0.35, ..pal.accent };
            let steps = 18;
            let wx0 = r3.x + 14.0;
            let ww = r3.w - 28.0;
            let mut wpts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let f0 = i as f32 / steps as f32;
                let y0 = ring_cy + 46.0 + (f0 * 8.0 + t * 3.2).sin() * 4.5;
                wpts.push((wx0 + f0 * ww, y0));
            }
            r.draw_smooth_area_curve(&wpts, ring_cy + 56.0, 1.8, wave_col, 0.0);
        }
        r.draw_progress_ring(ring_cx, ring_cy, 38.0, 5.5, self.pomodoro.progress(), pal.surface_hover, pal.warning);
        r.draw_text(&self.pomodoro.formatted(), ring_cx - 40.0, ring_cy - 13.0, 80.0, 26.0, 18.5, FontWeight::Bold, TextAlign::Center, false, pal.text_primary);

        let amb_b = RectF::new(r3.x + 12.0, r3.y + r3.h - 70.0, r3.w - 24.0, 23.0);
        self.draw_btn(r, amb_b, s.ambient_label(amb), amb != AmbientSound::Off, pal);
        self.hit_zones.push(HitZone { rect: amb_b, action: HitAction::CycleAmbientSound });

        let start_b = RectF::new(r3.x + 12.0, r3.y + r3.h - 40.0, r3.w - 64.0, 28.0);
        let reset_b = RectF::new(r3.x + r3.w - 44.0, r3.y + r3.h - 40.0, 32.0, 28.0);
        self.draw_btn(r, start_b, if self.pomodoro.running { s.pause() } else { s.start() }, true, pal);
        self.draw_icon_btn(r, reset_b, Icon::Refresh, false, pal);
        self.hit_zones.push(HitZone { rect: start_b, action: HitAction::PomodoroStartPause });
        self.hit_zones.push(HitZone { rect: reset_b, action: HitAction::PomodoroReset });
    }

    fn render_tab_shelf(&mut self, r: &D2DRenderer, body: RectF, pal: &Palette) {
        let s = self.s();
        let reveal = self.config.iridescent_rim;
        let caret = self.caret_str();
        let half = (body.w - 12.0) * 0.5;
        let left = RectF::new(body.x, body.y, half, body.h);
        let right_top = RectF::new(body.x + half + 12.0, body.y, half, body.h * 0.58 - 5.0);
        let right_bot = RectF::new(body.x + half + 12.0, body.y + body.h * 0.58 + 5.0, half, body.h * 0.42 - 5.0);

        // File Shelf + 1-Click Batch ZIP Bundler!
        r.draw_card_surface(left.x, left.y, left.w, left.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
        r.draw_text(s.shelf_title(), left.x + 14.0, left.y + 10.0, 150.0, 18.0, 12.0, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
        if !self.data.shelf_files.is_empty() {
            let zip_b = RectF::new(left.x + left.w - 118.0, left.y + 8.0, 54.0, 22.0);
            self.draw_compact_tile(r, zip_b, Icon::Archive, s.zip_btn(), true, pal);
            self.hit_zones.push(HitZone { rect: zip_b, action: HitAction::ShelfZipAll });
        }
        let clr = RectF::new(left.x + left.w - 58.0, left.y + 8.0, 46.0, 22.0);
        self.draw_btn(r, clr, s.clear(), false, pal);
        self.hit_zones.push(HitZone { rect: clr, action: HitAction::ShelfClear });

        if self.data.shelf_files.is_empty() {
            r.stroke_rounded_rect(left.x + 14.0, left.y + 40.0, left.w - 28.0, left.h - 54.0, 12.0, 1.0, pal.border);
            draw_icon(r, Icon::Tray, left.x + left.w * 0.5, left.y + 84.0, 24.0, pal.text_muted);
            r.draw_text(s.shelf_empty(), left.x + 22.0, left.y + 106.0, left.w - 44.0, 48.0, 11.5, FontWeight::Medium, TextAlign::Center, true, pal.text_muted);
        } else {
            let mut sy = left.y + 38.0;
            for (i, f) in self.data.shelf_files.iter().take(5).enumerate() {
                let low = f.name.to_ascii_lowercase();
                let is_img = low.ends_with(".png") || low.ends_with(".jpg") || low.ends_with(".jpeg") || low.ends_with(".bmp") || low.ends_with(".webp");
                let conv_w = if is_img { 36.0 } else { 0.0 };
                let row = RectF::new(left.x + 12.0, sy, left.w - 114.0 - conv_w, 32.0);
                let drag_b = RectF::new(left.x + left.w - 98.0 - conv_w, sy + 3.0, 42.0, 24.0);
                let rev_b = RectF::new(left.x + left.w - 52.0, sy + 3.0, 24.0, 24.0);
                let del_b = RectF::new(left.x + left.w - 26.0, sy + 3.0, 18.0, 24.0);
                r.fill_rounded_rect(left.x + 10.0, sy, left.w - 20.0, 30.0, 9.0, pal.input_bg);
                r.draw_text(&f.name, row.x + 8.0, sy + 2.0, row.w - 10.0, 16.0, 11.5, FontWeight::Medium, TextAlign::Left, false, pal.text_primary);
                r.draw_text(&fmt_bytes(f.size_bytes), row.x + 8.0, sy + 16.0, row.w - 10.0, 14.0, 9.5, FontWeight::Regular, TextAlign::Left, false, pal.text_muted);
                self.draw_btn(r, drag_b, s.drag_out(), true, pal);
                if is_img {
                    let conv_b = RectF::new(left.x + left.w - 90.0, sy + 3.0, 34.0, 24.0);
                    let lbl = if low.ends_with(".jpg") || low.ends_with(".jpeg") { "PNG" } else { "JPG" };
                    self.draw_btn(r, conv_b, lbl, false, pal);
                    self.hit_zones.push(HitZone { rect: conv_b, action: HitAction::ShelfConvertImage(i) });
                }
                self.draw_icon_btn(r, rev_b, Icon::Folder, false, pal);
                draw_icon(r, Icon::Close, del_b.x + 9.0, del_b.y + 12.0, 8.5, pal.text_muted);
                self.hit_zones.push(HitZone { rect: row, action: HitAction::ShelfOpen(i) });
                self.hit_zones.push(HitZone { rect: drag_b, action: HitAction::ShelfDragStart(i) });
                if self.config.tools.shelf_quick_hash {
                    let hash_b = RectF::new(row.x + row.w - 22.0, sy + 3.0, 20.0, 24.0);
                    self.draw_btn(r, hash_b, "#", false, pal);
                    self.hit_zones.push(HitZone { rect: hash_b, action: HitAction::ShelfHashFile(i) });
                }
                self.hit_zones.push(HitZone { rect: rev_b, action: HitAction::ShelfReveal(i) });
                self.hit_zones.push(HitZone { rect: del_b, action: HitAction::ShelfRemove(i) });
                sy += 35.0;
            }
        }

        // Rich Clipboard History (Supports Text, Color Swatches `#HEX`/`rgb()`, and Image Thumbnails!)
        r.draw_card_surface(right_top.x, right_top.y, right_top.w, right_top.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
        r.draw_text(s.clipboard_title(), right_top.x + 14.0, right_top.y + 8.0, 180.0, 18.0, 12.0, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
        let cclr = RectF::new(right_top.x + right_top.w - 58.0, right_top.y + 6.0, 46.0, 22.0);
        self.draw_btn(r, cclr, s.clear(), false, pal);
        self.hit_zones.push(HitZone { rect: cclr, action: HitAction::ClipClear });

        if self.clipboard_history.is_empty() {
            r.draw_text(s.clipboard_empty(), right_top.x + 16.0, right_top.y + 42.0, right_top.w - 32.0, 48.0, 11.5, FontWeight::Regular, TextAlign::Center, true, pal.text_muted);
        } else {
            let mut cy = right_top.y + 34.0;
            for (i, entry) in self.clipboard_history.iter().take(3).enumerate() {
                let row = RectF::new(right_top.x + 10.0, cy, right_top.w - 68.0, 26.0);
                let qr_b = RectF::new(right_top.x + right_top.w - 56.0, cy + 1.0, 22.0, 24.0);
                let pin_b = RectF::new(right_top.x + right_top.w - 32.0, cy + 1.0, 24.0, 24.0);
                let hov = row.contains(self.mouse_x, self.mouse_y);
                r.fill_rounded_rect(row.x, row.y, right_top.w - 20.0, 26.0, 8.0, if hov { pal.surface_hover } else { pal.input_bg });

                let mut text_x = row.x + 10.0;
                if let Some(ref img) = entry.image_bgra {
                    let key = Arc::as_ptr(img) as usize;
                    if !self.clip_thumb_cache.contains_key(&key) {
                        if self.clip_thumb_cache.len() > 16 {
                            self.clip_thumb_cache.clear();
                        }
                        if let Some(bmp) = r.create_bitmap_from_pbgra(img.0, img.1, &img.2) {
                            self.clip_thumb_cache.insert(key, bmp);
                        }
                    }
                    if let Some(bmp) = self.clip_thumb_cache.get(&key) {
                        r.draw_bitmap_rounded(bmp, row.x + 5.0, cy + 3.0, 30.0, 20.0, 4.0);
                        text_x = row.x + 41.0;
                    }
                } else if let Some((cr, cg, cb)) = entry.hex_color {
                    r.fill_circle(row.x + 15.0, cy + 13.0, 6.5, rgba(cr, cg, cb, 1.0));
                    r.stroke_circle(row.x + 15.0, cy + 13.0, 6.5, 1.0, pal.border);
                    text_x = row.x + 27.0;
                }

                let preview = if self.privacy_masked && self.config.privacy.boss_mask_clipboard {
                    "••••••••••••".to_string()
                } else {
                    entry.text.replace(['\r', '\n'], " ")
                };
                r.draw_text(&preview, text_x, cy, (row.x + row.w - text_x - 4.0).max(24.0), 26.0, 11.0, FontWeight::Regular, TextAlign::Left, false, pal.text_primary);
                if entry.image_bgra.is_none() {
                    draw_icon(r, Icon::QrCode, qr_b.x + 11.0, qr_b.y + 12.0, 11.0, pal.text_secondary);
                    self.hit_zones.push(HitZone { rect: qr_b, action: HitAction::ShowQrText(entry.text.clone()) });
                }
                draw_icon(r, if entry.pinned { Icon::PinFilled } else { Icon::Pin }, pin_b.x + 12.0, pin_b.y + 12.0, 11.0, if entry.pinned { pal.warning } else { pal.text_muted });
                self.hit_zones.push(HitZone { rect: row, action: HitAction::ClipCopy(i) });
                self.hit_zones.push(HitZone { rect: pin_b, action: HitAction::ClipPin(i) });
                cy += 30.0;
            }
        }

        // Quick Note Scratchpad
        let focused = self.active_input == ActiveInput::QuickNote;
        r.draw_card_surface(right_bot.x, right_bot.y, right_bot.w, right_bot.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
        if focused {
            r.stroke_rounded_rect(right_bot.x, right_bot.y, right_bot.w, right_bot.h, 14.0, 1.2, pal.accent);
        }
        r.draw_text(s.notes_title(), right_bot.x + 14.0, right_bot.y + 8.0, 110.0, 16.0, 11.0, FontWeight::SemiBold, TextAlign::Left, false, pal.accent);
        if !self.data.quick_note.is_empty() {
            let n_qr = RectF::new(right_bot.x + right_bot.w - 130.0, right_bot.y + 5.0, 24.0, 20.0);
            let n_copy = RectF::new(right_bot.x + right_bot.w - 102.0, right_bot.y + 5.0, 44.0, 20.0);
            let n_clr = RectF::new(right_bot.x + right_bot.w - 54.0, right_bot.y + 5.0, 44.0, 20.0);
            self.draw_icon_btn(r, n_qr, Icon::QrCode, false, pal);
            self.draw_btn(r, n_copy, s.copy(), false, pal);
            self.draw_btn(r, n_clr, s.clear(), false, pal);
            self.hit_zones.push(HitZone { rect: n_qr, action: HitAction::ShowQrText(self.data.quick_note.clone()) });
            self.hit_zones.push(HitZone { rect: n_copy, action: HitAction::NoteCopy });
            self.hit_zones.push(HitZone { rect: n_clr, action: HitAction::NoteClear });
        }
        let note_txt: String = if self.privacy_masked && self.config.privacy.boss_mask_notes {
            s.privacy_masked_label().to_string()
        } else if self.data.quick_note.is_empty() {
            if focused { format!("{caret} {}", s.note_placeholder()) } else { s.note_placeholder().into() }
        } else if focused {
            format!("{}{caret}", self.data.quick_note)
        } else {
            self.data.quick_note.clone()
        };
        r.draw_text(&note_txt, right_bot.x + 14.0, right_bot.y + 27.0, right_bot.w - 28.0, right_bot.h - 34.0, 11.5, FontWeight::Regular, TextAlign::Left, true, if self.data.quick_note.is_empty() { pal.text_muted } else { pal.text_primary });
        self.hit_zones.push(HitZone { rect: RectF::new(right_bot.x, right_bot.y + 24.0, right_bot.w, right_bot.h - 24.0), action: HitAction::NoteFocusInput });
    }

    fn render_tab_quick(&mut self, r: &D2DRenderer, body: RectF, pal: &Palette) {
        let s = self.s();
        let reveal = self.config.iridescent_rim;
        let caret = self.caret_str();
        let modes = [
            (QuickMode::Search, s.quick_search_mode(), 112.0),
            (QuickMode::Translate, s.quick_translate_mode(), 92.0),
            (QuickMode::Currency, s.quick_fx_mode(), 82.0),
        ];
        let mut mx = body.x;
        for (m, lbl, mw) in modes {
            let b = RectF::new(mx, body.y, mw, 26.0);
            self.draw_btn(r, b, lbl, self.quick_mode == m, pal);
            self.hit_zones.push(HitZone { rect: b, action: HitAction::QuickSetMode(m) });
            mx += mw + 6.0;
        }

        if self.quick_mode == QuickMode::Translate {
            let lang_b = RectF::new(body.x + body.w - 196.0, body.y, 126.0, 26.0);
            let copy_b = RectF::new(body.x + body.w - 64.0, body.y, 64.0, 26.0);
            self.draw_btn(r, lang_b, &format!("→ {}", self.config.translate_target_lang), true, pal);
            self.draw_btn(r, copy_b, s.copy(), false, pal);
            self.hit_zones.push(HitZone { rect: lang_b, action: HitAction::QuickCycleTranslateLang });
            self.hit_zones.push(HitZone { rect: copy_b, action: HitAction::QuickCopyOutput });
        } else if self.quick_mode == QuickMode::Search {
            let clr_b = RectF::new(body.x + body.w - 134.0, body.y, 64.0, 26.0);
            let copy_b = RectF::new(body.x + body.w - 64.0, body.y, 64.0, 26.0);
            self.draw_btn(r, clr_b, s.clear(), false, pal);
            self.draw_btn(r, copy_b, s.copy(), false, pal);
            self.hit_zones.push(HitZone { rect: clr_b, action: HitAction::QuickClear });
            self.hit_zones.push(HitZone { rect: copy_b, action: HitAction::QuickCopyOutput });
        }

        if self.quick_mode == QuickMode::Currency {
            let card = RectF::new(body.x, body.y + 34.0, body.w, body.h - 34.0);
            r.draw_card_surface(card.x, card.y, card.w, card.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);
            let amt = self.currency_input.trim().replace(',', "").parse::<f64>().unwrap_or(0.0);
            let converted = self.rates.convert(amt, &self.config.currency_from, &self.config.currency_to).unwrap_or(0.0);
            let unit = self.rates.convert(1.0, &self.config.currency_from, &self.config.currency_to).unwrap_or(0.0);

            let inp = RectF::new(card.x + 16.0, card.y + 16.0, 168.0, 36.0);
            let focused = self.active_input == ActiveInput::QuickPrompt;
            r.fill_rounded_rect(inp.x, inp.y, inp.w, inp.h, 10.0, pal.input_bg);
            if focused {
                r.stroke_rounded_rect(inp.x, inp.y, inp.w, inp.h, 10.0, 1.3, pal.accent);
            }
            let disp = if self.currency_input.is_empty() {
                if focused { caret.to_string() } else { "0".to_string() }
            } else if focused {
                format!("{}{caret}", self.currency_input)
            } else {
                self.currency_input.clone()
            };
            r.draw_text(
                &disp,
                inp.x + 12.0, inp.y, inp.w - 36.0, inp.h, 16.0, FontWeight::Bold, TextAlign::Left, false,
                if self.currency_input.is_empty() { pal.text_muted } else { pal.text_primary },
            );
            self.hit_zones.push(HitZone { rect: inp, action: HitAction::QuickFocusInput });
            if !self.currency_input.is_empty() {
                let clr_b = RectF::new(inp.x + inp.w - 26.0, inp.y + 6.0, 22.0, 24.0);
                draw_icon(r, Icon::Close, clr_b.x + 11.0, clr_b.y + 12.0, 8.5, pal.text_muted);
                self.hit_zones.push(HitZone { rect: clr_b, action: HitAction::CurrencyClearInput });
            }

            let from_b = RectF::new(inp.x + 178.0, card.y + 16.0, 68.0, 36.0);
            let swap_b = RectF::new(from_b.x + 74.0, card.y + 16.0, 40.0, 36.0);
            let to_b = RectF::new(swap_b.x + 46.0, card.y + 16.0, 68.0, 36.0);
            let copy_b = RectF::new(card.x + card.w - 86.0, card.y + 16.0, 70.0, 36.0);
            self.draw_btn(r, from_b, &self.config.currency_from, true, pal);
            self.draw_btn(r, swap_b, "⇄", false, pal);
            self.draw_btn(r, to_b, &self.config.currency_to, true, pal);
            self.draw_btn(r, copy_b, s.copy(), false, pal);
            self.hit_zones.push(HitZone { rect: from_b, action: HitAction::CurrencyCycleFrom });
            self.hit_zones.push(HitZone { rect: swap_b, action: HitAction::CurrencySwap });
            self.hit_zones.push(HitZone { rect: to_b, action: HitAction::CurrencyCycleTo });
            self.hit_zones.push(HitZone { rect: copy_b, action: HitAction::CurrencyCopyResult });

            let sym = currency_symbol(&self.config.currency_to);
            let formatted_val = format_currency(converted, &self.config.currency_to);
            let hero_text = if sym.is_empty() {
                format!("{formatted_val} {}", self.config.currency_to)
            } else {
                format!("{sym}{formatted_val}")
            };
            r.draw_text(
                &hero_text,
                card.x + 16.0, card.y + 66.0, card.w - 224.0, 48.0, 28.0, FontWeight::Bold, TextAlign::Left, false, pal.success,
            );
            let rate_pill = RectF::new(card.x + card.w - 208.0, card.y + 76.0, 192.0, 28.0);
            r.fill_rounded_rect(rate_pill.x, rate_pill.y, rate_pill.w, rate_pill.h, 9.0, pal.input_bg);
            r.stroke_rounded_rect(rate_pill.x, rate_pill.y, rate_pill.w, rate_pill.h, 9.0, 1.0, pal.border);
            r.draw_text(
                &format!("1 {} = {} {}", self.config.currency_from, format_currency(unit, &self.config.currency_to), self.config.currency_to),
                rate_pill.x + 8.0, rate_pill.y, rate_pill.w - 16.0, rate_pill.h, 11.0, FontWeight::SemiBold, TextAlign::Center, false, pal.text_secondary,
            );

            r.draw_line(card.x + 16.0, r.snap(card.y + 124.0), card.x + card.w - 16.0, r.snap(card.y + 124.0), 1.0, pal.border);
            let presets: [(f64, &str); 6] = [
                (1.0, "1"),
                (10.0, "10"),
                (50.0, "50"),
                (100.0, "100"),
                (500.0, "500"),
                (1000.0, "1K"),
            ];
            let mut px = card.x + 16.0;
            for (val, lbl) in presets {
                let b = RectF::new(px, card.y + 135.0, 50.0, 26.0);
                let active = (amt - val).abs() < 1e-6;
                self.draw_btn(r, b, lbl, active, pal);
                self.hit_zones.push(HitZone { rect: b, action: HitAction::CurrencySetPreset(val) });
                px += 56.0;
            }
            r.draw_text(
                s.fx_hint(),
                px + 8.0, card.y + 135.0, card.x + card.w - px - 22.0, 26.0, 10.5, FontWeight::Regular, TextAlign::Right, false, pal.text_muted,
            );
            return;
        }

        let inp = RectF::new(body.x, body.y + 34.0, body.w - 78.0, 34.0);
        let send_b = RectF::new(body.x + body.w - 70.0, body.y + 34.0, 70.0, 34.0);
        let focused = self.active_input == ActiveInput::QuickPrompt;
        r.fill_rounded_rect(inp.x, inp.y, inp.w, inp.h, 11.0, pal.input_bg);
        if focused {
            r.stroke_rounded_rect(inp.x, inp.y, inp.w, inp.h, 11.0, 1.3, pal.accent);
        }
        let ph_text: String = if self.quick_input.is_empty() {
            let base = if self.quick_mode == QuickMode::Translate { s.translate_placeholder() } else { s.spotlight_hint() };
            if focused { format!("{caret} {base}") } else { base.into() }
        } else if focused {
            format!("{}{caret}", self.quick_input)
        } else {
            self.quick_input.clone()
        };
        r.draw_text(&ph_text, inp.x + 12.0, inp.y, inp.w - 24.0, inp.h, 12.0, FontWeight::Regular, TextAlign::Left, false, if self.quick_input.is_empty() { pal.text_muted } else { pal.text_primary });
        self.draw_btn(r, send_b, if self.quick_loading { "..." } else { s.quick_run() }, true, pal);
        self.hit_zones.push(HitZone { rect: inp, action: HitAction::QuickFocusInput });
        self.hit_zones.push(HitZone { rect: send_b, action: HitAction::QuickSubmit });

        let out_box = RectF::new(body.x, body.y + 76.0, body.w, body.h - 76.0);
        r.draw_card_surface(out_box.x, out_box.y, out_box.w, out_box.h, 14.0, pal, self.mouse_x, self.mouse_y, reveal);

        if self.quick_mode == QuickMode::Search && !self.spotlight_results.is_empty() {
            let mut ry = out_box.y + 10.0;
            for (idx, item) in self.spotlight_results.iter().take(4).enumerate() {
                let row = RectF::new(out_box.x + 10.0, ry, out_box.w - 20.0, 30.0);
                let hov = row.contains(self.mouse_x, self.mouse_y);
                r.fill_rounded_rect(row.x, row.y, row.w, row.h, 9.0, if hov || idx == 0 { pal.surface_active } else { pal.input_bg });
                draw_icon(r, if item.is_command { Icon::Sliders } else { Icon::Sparkles }, row.x + 16.0, row.y + 15.0, 12.0, pal.accent);
                r.draw_text(&item.name, row.x + 30.0, row.y, row.w - 94.0, row.h, 12.0, FontWeight::Medium, TextAlign::Left, false, pal.text_primary);
                r.draw_text("Enter ↵", row.x + row.w - 60.0, row.y, 50.0, row.h, 10.0, FontWeight::SemiBold, TextAlign::Right, false, pal.text_muted);
                self.hit_zones.push(HitZone { rect: row, action: HitAction::SpotlightRun(idx) });
                ry += 34.0;
            }
            return;
        }

        if !self.quick_output.is_empty() {
            r.draw_text(&self.quick_output, out_box.x + 14.0, out_box.y + 12.0, out_box.w - 28.0, out_box.h - 24.0, 13.0, FontWeight::Medium, TextAlign::Left, true, pal.text_primary);
            return;
        }

        if self.quick_mode == QuickMode::Translate {
            r.draw_text(s.translate_ready_hint(), out_box.x + 14.0, out_box.y + 14.0, out_box.w - 28.0, 48.0, 12.0, FontWeight::Regular, TextAlign::Left, true, pal.text_secondary);
            return;
        }

        r.draw_text(s.quick_ready_hint(), out_box.x + 14.0, out_box.y + 10.0, out_box.w - 28.0, 40.0, 11.3, FontWeight::Regular, TextAlign::Left, true, pal.text_secondary);
        let examples = ["125 * 4 =", "100 usd ke idr", "> awake", "> ocr"];
        let mut ex = out_box.x + 14.0;
        let ey = out_box.y + out_box.h - 32.0;
        for q in examples {
            let ew = (q.len() as f32 * 7.0 + 20.0).max(70.0);
            let b = RectF::new(ex, ey, ew, 23.0);
            self.draw_btn(r, b, q, false, pal);
            self.hit_zones.push(HitZone { rect: b, action: HitAction::QuickExample(q.to_string()) });
            ex += ew + 7.0;
        }
    }

    fn run_spotlight_entry(&mut self, entry: &LaunchEntry) {
        let s = self.s();
        if entry.is_command {
            match entry.target.as_str() {
                ">awake" => {
                    self.keep_awake = !self.keep_awake;
                    set_keep_awake(self.keep_awake);
                    self.show_toast(s.keep_awake(), if self.keep_awake { s.toast_awake_on() } else { s.toast_awake_off() }, None, 3);
                }
                ">liquid" => { self.config.theme = crate::theme::ThemeMode::FrostedGlass; self.config.save(); }
                ">obsidian" => { self.config.theme = crate::theme::ThemeMode::OledBlack; self.config.save(); }
                ">light" => { self.config.theme = crate::theme::ThemeMode::LightGlass; self.config.save(); }
                ">nord" => { self.config.theme = crate::theme::ThemeMode::MidnightNord; self.config.save(); }
                ">mocha" => { self.config.theme = crate::theme::ThemeMode::CatppuccinMocha; self.config.save(); }
                ">titanium" => { self.config.theme = crate::theme::ThemeMode::WarmTitanium; self.config.save(); }
                ">neon" => { self.config.theme = crate::theme::ThemeMode::CyberNeon; self.config.save(); }
                ">island" => { self.config.notch_style = crate::theme::NotchStyle::FloatingIsland; self.config.save(); self.sync_targets(); }
                ">notch" => { self.config.notch_style = crate::theme::NotchStyle::Notch; self.config.save(); self.sync_targets(); }
                ">cyber" => { self.config.notch_style = crate::theme::NotchStyle::CyberHud; self.config.save(); self.sync_targets(); }
                ">edge" => { self.config.notch_style = crate::theme::NotchStyle::MinimalEdge; self.config.save(); self.sync_targets(); }
                ">stealth" => { self.config.notch_style = crate::theme::NotchStyle::StealthHairline; self.config.save(); self.sync_targets(); }
                ">dotmatrix" => { self.config.notch_style = crate::theme::NotchStyle::DotMatrix; self.config.save(); self.sync_targets(); }
                ">cassette" => { self.config.notch_style = crate::theme::NotchStyle::CassetteFrame; self.config.save(); self.sync_targets(); }
                ">crt" => { self.config.theme = crate::theme::ThemeMode::CrtPhosphor; self.config.save(); }
                ">paper" => { self.config.theme = crate::theme::ThemeMode::MattePaper; self.config.save(); }
                ">nothing" => { self.config.theme = crate::theme::ThemeMode::NothingMono; self.config.save(); }
                ">ocr" => { self.set_expanded(false); self.pending_launch_ocr = true; }
                ">snip" => { self.set_expanded(false); self.pending_launch_snip = true; }
                ">color" => { self.set_expanded(false); self.pending_launch_color = true; }
                ">mirror" => { self.camera.open(); self.sync_targets(); }
                ">prompter" => {
                    self.teleprompter_open = !self.teleprompter_open;
                    self.teleprompter_scroll = 0.0;
                    self.teleprompter_playing = true;
                }
                ">eyebreak" => { self.trigger_eye_break_now(); }
                ">win" => {
                    self.quick_input = ">win ".into();
                    self.evaluate_live_math_or_currency();
                    return;
                }
                cmd if cmd.starts_with(">focus:") => {
                    if let Ok(raw_h) = cmd.trim_start_matches(">focus:").parse::<isize>() {
                        crate::system::window_switcher::focus_window(raw_h);
                        self.set_expanded(false);
                    }
                }
                ">privacy" => { self.toggle_privacy_mask(); }
                cmd if cmd.starts_with(">profile ") => {
                    let pname = cmd.trim_start_matches(">profile ").trim();
                    if self.config.apply_preset(pname) {
                        self.config.save();
                        self.sync_targets();
                        self.show_toast(
                            if s.id { "Profil Aktif" } else { "Profile Applied" },
                            pname.to_string(),
                            None,
                            3,
                        );
                    }
                }
                ">settings" => { self.pending_open_settings = true; }
                ">lock" => { self.set_expanded(false); lock_workstation(); }
                ">sleep" => { self.set_expanded(false); sleep_workstation(); }
                _ => {}
            }
        } else {
            open_path_in_shell(&entry.target);
            self.set_expanded(false);
        }
        self.quick_input.clear();
        self.spotlight_results.clear();
        self.sync_targets();
    }

    fn render_qr_overlay(&mut self, r: &D2DRenderer, body: RectF, qr: &QrMatrix, text: &str, pal: &Palette) {
        let s = self.s();
        r.fill_rounded_rect(body.x, body.y, body.w, body.h, 16.0, pal.surface);
        let box_sz = (body.h - 28.0).min(184.0);
        let qx = body.x + 28.0;
        let qy = body.y + (body.h - box_sz) * 0.5;
        r.fill_rounded_rect(qx, qy, box_sz, box_sz, 12.0, rgba(255, 255, 255, 0.99));
        let quiet = 12.0;
        let cell = (box_sz - quiet * 2.0) / qr.size as f32;
        let dark = rgba(12, 16, 24, 1.0);
        for y in 0..qr.size {
            for x in 0..qr.size {
                if qr.get(x, y) {
                    r.fill_rounded_rect(
                        qx + quiet + x as f32 * cell,
                        qy + quiet + y as f32 * cell,
                        cell + 0.35,
                        cell + 0.35,
                        0.0,
                        dark,
                    );
                }
            }
        }
        let info_x = qx + box_sz + 24.0;
        let info_w = body.x + body.w - info_x - 24.0;
        r.draw_text(s.qr_title(), info_x, qy + 12.0, info_w, 24.0, 15.0, FontWeight::Bold, TextAlign::Left, false, pal.text_primary);
        let preview = text.replace(['\r', '\n'], " ");
        r.draw_text(&preview, info_x, qy + 44.0, info_w, 84.0, 12.0, FontWeight::Regular, TextAlign::Left, true, pal.text_secondary);
        let close_b = RectF::new(info_x, qy + box_sz - 34.0, 96.0, 28.0);
        self.draw_btn(r, close_b, if s.id { "Tutup" } else { "Close" }, true, pal);
        self.hit_zones.push(HitZone { rect: close_b, action: HitAction::CloseQr });
    }

    fn render_camera_mirror(&mut self, r: &D2DRenderer, body: RectF, pal: &Palette) {
        let s = self.s();
        if let Some((w, h, px)) = self.camera.take_latest_frame() {
            self.mirror_bmp = r.create_bitmap_from_pbgra(w, h, &px);
        }
        r.fill_rounded_rect(body.x, body.y, body.w, body.h, 16.0, pal.surface);
        let mh = body.h - 24.0;
        let mw = (mh * (16.0 / 9.0)).min(body.w - 24.0);
        let mx = body.x + (body.w - mw) * 0.5;
        let my = body.y + 12.0;
        if let Some(ref bmp) = self.mirror_bmp {
            r.draw_bitmap_rounded(bmp, mx, my, mw, mh, 14.0);
            r.stroke_rounded_rect(mx, my, mw, mh, 14.0, 1.2, pal.rim_top);
        } else {
            r.fill_rounded_rect(mx, my, mw, mh, 14.0, pal.input_bg);
            let msg = self.camera.last_error().unwrap_or_else(|| {
                if s.id { "Membuka kamera cermin..." } else { "Opening camera mirror..." }.into()
            });
            draw_icon(r, Icon::Camera, mx + mw * 0.5, my + mh * 0.5 - 16.0, 26.0, pal.text_muted);
            r.draw_text(&msg, mx + 20.0, my + mh * 0.5 + 10.0, mw - 40.0, 30.0, 12.0, FontWeight::Medium, TextAlign::Center, true, pal.text_secondary);
        }
        let close_b = RectF::new(body.x + body.w - 92.0, body.y + 14.0, 78.0, 26.0);
        self.draw_btn(r, close_b, s.mirror_btn(), true, pal);
        self.hit_zones.push(HitZone { rect: close_b, action: HitAction::ToggleCameraMirror });
    }

    fn render_tab_control(&mut self, r: &D2DRenderer, body: RectF, pal: &Palette) {
        let s = self.s();
        let reveal = self.config.iridescent_rim;
        let left_w = 308.0;
        let left = RectF::new(body.x, body.y, left_w, body.h);
        let right = RectF::new(body.x + left_w + 12.0, body.y, body.w - left_w - 12.0, body.h);

        // Left: Tactile Sliders + Audio Output Device Switcher + Per-App Mixer / Hardware Tiles
        r.draw_card_surface(left.x, left.y, left.w, left.h, 16.0, pal, self.mouse_x, self.mouse_y, reveal);

        let v_bar = RectF::new(left.x + 14.0, left.y + 12.0, left.w - 64.0, 26.0);
        r.fill_rounded_rect(v_bar.x, v_bar.y, v_bar.w, v_bar.h, 13.0, pal.input_bg);
        let v_fill = (v_bar.w * self.volume_bar.value.clamp(0.0, 1.0)).max(26.0);
        r.fill_rounded_rect(v_bar.x, v_bar.y, v_fill, v_bar.h, 13.0, if self.muted { pal.surface_hover } else { pal.accent });
        let v_ic_col = if self.muted { pal.text_secondary } else { rgba(255, 255, 255, 0.96) };
        let v_lbl_col = if !self.muted && self.volume >= 0.30 { rgba(255, 255, 255, 0.98) } else { pal.text_primary };
        let v_pct_col = if !self.muted && self.volume >= 0.85 { rgba(255, 255, 255, 0.98) } else { pal.text_primary };
        draw_icon(r, if self.muted { Icon::VolumeMuted } else { Icon::Volume }, v_bar.x + 14.0, v_bar.y + 13.0, 12.5, v_ic_col);
        r.draw_text(s.volume(), v_bar.x + 29.0, v_bar.y, v_bar.w - 76.0, v_bar.h, 11.2, FontWeight::SemiBold, TextAlign::Left, false, v_lbl_col);
        r.draw_text(&format!("{}%", (self.volume * 100.0).round() as u32), v_bar.x + v_bar.w - 46.0, v_bar.y, 36.0, v_bar.h, 11.2, FontWeight::SemiBold, TextAlign::Right, false, v_pct_col);
        self.hit_zones.push(HitZone { rect: v_bar, action: HitAction::VolumeSlider });

        let mute_b = RectF::new(left.x + left.w - 44.0, left.y + 12.0, 30.0, 26.0);
        self.draw_icon_btn(r, mute_b, if self.muted { Icon::VolumeMuted } else { Icon::Volume }, self.muted, pal);
        self.hit_zones.push(HitZone { rect: mute_b, action: HitAction::ToggleMute });

        // 1-Click Audio Output Switcher + App Volume Mixer toggle strip!
        let cur_out = self
            .audio_outputs
            .iter()
            .find(|d| d.is_default)
            .or_else(|| self.audio_outputs.first())
            .map(|d| d.name.as_str())
            .unwrap_or(s.audio_output_lbl());
        let out_b = RectF::new(left.x + 14.0, left.y + 44.0, left.w - 94.0, 24.0);
        let mix_b = RectF::new(left.x + left.w - 74.0, left.y + 44.0, 60.0, 24.0);
        self.draw_compact_tile(r, out_b, Icon::Volume, cur_out, false, pal);
        self.draw_btn(r, mix_b, "Mixer", self.show_app_mixer, pal);
        self.hit_zones.push(HitZone { rect: out_b, action: HitAction::CycleAudioOutput });
        self.hit_zones.push(HitZone { rect: mix_b, action: HitAction::ToggleAppMixer });

        // Brightness Slider + Extra Screen Dimmer toggle button
        let b_bar = RectF::new(left.x + 14.0, left.y + 74.0, left.w - 64.0, 26.0);
        r.fill_rounded_rect(b_bar.x, b_bar.y, b_bar.w, b_bar.h, 13.0, pal.input_bg);
        let b_frac = self.brightness as f32 / 100.0;
        let b_fill = (b_bar.w * b_frac).max(26.0);
        r.fill_rounded_rect(b_bar.x, b_bar.y, b_fill, b_bar.h, 13.0, rgba(245, 178, 28, 0.88));
        let b_lbl_col = if b_frac >= 0.32 { rgba(255, 255, 255, 0.98) } else { pal.text_primary };
        let b_pct_col = if b_frac >= 0.85 { rgba(255, 255, 255, 0.98) } else { pal.text_primary };
        draw_icon(r, Icon::Sun, b_bar.x + 14.0, b_bar.y + 13.0, 12.5, rgba(255, 255, 255, 0.98));
        r.draw_text(s.brightness(), b_bar.x + 29.0, b_bar.y, b_bar.w - 78.0, b_bar.h, 11.2, FontWeight::SemiBold, TextAlign::Left, false, b_lbl_col);
        r.draw_text(&format!("{}%", self.brightness), b_bar.x + b_bar.w - 48.0, b_bar.y, 38.0, b_bar.h, 11.2, FontWeight::SemiBold, TextAlign::Right, false, b_pct_col);
        self.hit_zones.push(HitZone { rect: b_bar, action: HitAction::BrightnessSlider });

        let dim_b = RectF::new(left.x + left.w - 44.0, left.y + 74.0, 30.0, 26.0);
        self.draw_icon_btn(r, dim_b, Icon::Moon, self.extra_dimmer, pal);
        self.hit_zones.push(HitZone { rect: dim_b, action: HitAction::ToggleExtraDimmer });

        if self.show_app_mixer {
            // Live Per-App Volume Mixer Drawer!
            r.draw_text(s.app_mixer_lbl(), left.x + 16.0, left.y + 106.0, left.w - 32.0, 16.0, 10.5, FontWeight::Bold, TextAlign::Left, false, pal.accent);
            if self.app_sessions.is_empty() {
                let empty_msg = if s.id { "Belum ada aplikasi audio aktif" } else { "No active per-app audio sessions" };
                r.draw_text(empty_msg, left.x + 16.0, left.y + 138.0, left.w - 32.0, 36.0, 11.2, FontWeight::Regular, TextAlign::Center, true, pal.text_muted);
            } else {
                let mut ay = left.y + 126.0;
                for sess in self.app_sessions.iter().take(3) {
                    r.draw_text(&sess.name, left.x + 16.0, ay, 84.0, 24.0, 11.0, FontWeight::Medium, TextAlign::Left, false, pal.text_primary);
                    let sx = left.x + 104.0;
                    let sw = left.w - 156.0;
                    r.fill_rounded_rect(sx, ay + 8.0, sw, 8.0, 4.0, pal.input_bg);
                    let fill_w = (sw * sess.volume.clamp(0.0, 1.0)).max(6.0);
                    r.fill_rounded_rect(sx, ay + 8.0, fill_w, 8.0, 4.0, if sess.muted { pal.text_muted } else { pal.accent });
                    r.draw_text(&format!("{}%", (sess.volume * 100.0).round() as u32), sx + sw + 6.0, ay, 34.0, 24.0, 10.2, FontWeight::SemiBold, TextAlign::Right, false, pal.text_secondary);
                    self.hit_zones.push(HitZone {
                        rect: RectF::new(sx, ay + 2.0, sw, 20.0),
                        action: HitAction::AppSessionVolume {
                            pid: sess.pid,
                            rect_x: sx,
                            rect_w: sw,
                        },
                    });
                    ay += 32.0;
                }
            }
        } else {
            // 4 Clean Hardware / Mode Tiles + Power Plan Bar
            let tw = (left.w - 36.0) * 0.5;
            let t_wifi = RectF::new(left.x + 14.0, left.y + 108.0, tw, 44.0);
            let t_bt = RectF::new(left.x + 22.0 + tw, left.y + 108.0, tw, 44.0);
            let t_awake = RectF::new(left.x + 14.0, left.y + 158.0, tw, 44.0);
            let t_theme = RectF::new(left.x + 22.0 + tw, left.y + 158.0, tw, 44.0);

            let bt_lbl = if let Some((name, pct)) = self.bt_batteries.first() {
                let short: String = name.chars().take(10).collect();
                format!("{short} {pct}%")
            } else {
                s.bluetooth().to_string()
            };
            self.draw_tile(r, t_wifi, Icon::Wifi, s.wifi(), self.radios.wifi_on, pal);
            self.draw_tile(r, t_bt, Icon::Bluetooth, &bt_lbl, self.radios.bt_on || !self.bt_batteries.is_empty(), pal);
            self.draw_tile(r, t_awake, Icon::Coffee, s.keep_awake(), self.keep_awake, pal);
            self.draw_tile(r, t_theme, Icon::Palette, self.config.theme.label(s), false, pal);

            self.hit_zones.push(HitZone { rect: t_wifi, action: HitAction::ToggleWifi });
            self.hit_zones.push(HitZone { rect: t_bt, action: HitAction::ToggleBluetooth });
            self.hit_zones.push(HitZone { rect: t_awake, action: HitAction::ToggleKeepAwake });
            self.hit_zones.push(HitZone { rect: t_theme, action: HitAction::CycleTheme });

            let pwr_b = RectF::new(left.x + 14.0, left.y + 208.0, left.w - 28.0, 24.0);
            let pwr_lbl = format!("{}: {}", s.power_plan_lbl(), self.power_plan.label(s.id));
            self.draw_compact_tile(r, pwr_b, Icon::Bolt, &pwr_lbl, self.power_plan == PowerPlanMode::Performance, pal);
            self.hit_zones.push(HitZone { rect: pwr_b, action: HitAction::CyclePowerPlan });
        }

        // Right: 3 Smart Utilities + Recent Color Palette Swatches + Mirror / Lock PC / Sleep
        r.draw_card_surface(right.x, right.y, right.w, right.h, 16.0, pal, self.mouse_x, self.mouse_y, reveal);

        let b_ocr = RectF::new(right.x + 14.0, right.y + 12.0, right.w - 28.0, 38.0);
        let b_snip = RectF::new(right.x + 14.0, right.y + 55.0, right.w - 28.0, 38.0);
        let b_col = RectF::new(right.x + 14.0, right.y + 98.0, right.w - 28.0, 38.0);

        self.draw_tool_row(r, b_ocr, Icon::ScanText, s.tool_ocr(), "Ctrl+Alt+O", true, pal);
        self.draw_tool_row(r, b_snip, Icon::Scissors, s.tool_snip(), "Ctrl+Alt+S", false, pal);
        self.draw_tool_row(r, b_col, Icon::Eyedropper, s.tool_color(), "Ctrl+Alt+C", false, pal);

        // Recent Picked Color Swatches strip (1-click copy!)
        if !self.data.recent_colors.is_empty() {
            let sy = right.y + 145.0;
            for (idx, hex) in self.data.recent_colors.iter().take(8).cloned().enumerate() {
                if let Some((cr, cg, cb)) = parse_color_preview(&hex) {
                    let cx = right.x + 24.0 + idx as f32 * 24.0;
                    let sw_r = RectF::new(cx - 9.0, sy, 18.0, 18.0);
                    r.fill_circle(cx, sy + 9.0, 7.8, rgba(cr, cg, cb, 1.0));
                    let hov = sw_r.contains(self.mouse_x, self.mouse_y);
                    r.stroke_circle(cx, sy + 9.0, if hov { 9.2 } else { 7.8 }, 1.1, if hov { pal.text_primary } else { pal.border });
                    self.hit_zones.push(HitZone { rect: sw_r, action: HitAction::CopyHexSwatch(hex) });
                }
            }
        }

        let bot_y = right.y + right.h - 46.0;
        let inner_w = right.w - 28.0;
        let gap = 6.0;
        let w_mirror = (inner_w - gap * 2.0) * 0.34;
        let w_lock = (inner_w - gap * 2.0) * 0.36;
        let w_sleep = inner_w - gap * 2.0 - w_mirror - w_lock;
        let b_mirror = RectF::new(right.x + 14.0, bot_y, w_mirror, 36.0);
        let b_lock = RectF::new(b_mirror.x + w_mirror + gap, bot_y, w_lock, 36.0);
        let b_sleep = RectF::new(b_lock.x + w_lock + gap, bot_y, w_sleep, 36.0);

        self.draw_compact_tile(r, b_mirror, Icon::Camera, s.mirror_btn(), self.camera.is_open(), pal);
        self.draw_compact_tile(r, b_lock, Icon::Lock, s.lock_pc(), false, pal);
        self.draw_compact_tile(r, b_sleep, Icon::Moon, s.sleep_pc(), false, pal);

        self.hit_zones.push(HitZone { rect: b_ocr, action: HitAction::LaunchOcr });
        self.hit_zones.push(HitZone { rect: b_snip, action: HitAction::LaunchSnip });
        self.hit_zones.push(HitZone { rect: b_col, action: HitAction::LaunchColorPicker });
        self.hit_zones.push(HitZone { rect: b_mirror, action: HitAction::ToggleCameraMirror });
        self.hit_zones.push(HitZone { rect: b_lock, action: HitAction::ActionLock });
        self.hit_zones.push(HitZone { rect: b_sleep, action: HitAction::ActionSleep });
    }

    fn draw_compact_tile(&self, r: &D2DRenderer, rect: RectF, icon: Icon, label: &str, active: bool, pal: &Palette) {
        let hovered = rect.contains(self.mouse_x, self.mouse_y);
        let bg = if active {
            pal.surface_active
        } else if hovered {
            pal.surface_hover
        } else {
            pal.input_bg
        };
        r.fill_rounded_rect(rect.x, rect.y, rect.w, rect.h, 11.0, bg);
        if active {
            r.stroke_rounded_rect(rect.x, rect.y, rect.w, rect.h, 11.0, 1.0, pal.accent);
        }
        let ic_col = if active { pal.accent } else { pal.text_primary };
        draw_icon(r, icon, rect.x + 15.0, rect.y + rect.h * 0.5, 13.0, ic_col);
        r.draw_text(label, rect.x + 26.0, rect.y, rect.w - 30.0, rect.h, 10.5, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
    }

    fn draw_tile(&self, r: &D2DRenderer, rect: RectF, icon: Icon, label: &str, active: bool, pal: &Palette) {
        let hovered = rect.contains(self.mouse_x, self.mouse_y);
        let bg = if active {
            pal.surface_active
        } else if hovered {
            pal.surface_hover
        } else {
            pal.input_bg
        };
        r.fill_rounded_rect(rect.x, rect.y, rect.w, rect.h, 12.0, bg);
        let badge_col = if active { pal.accent } else { pal.surface_hover };
        r.fill_circle(rect.x + 22.0, rect.y + rect.h * 0.5, 13.0, badge_col);
        draw_icon(r, icon, rect.x + 22.0, rect.y + rect.h * 0.5, 13.0, if active { rgba(255, 255, 255, 1.0) } else { pal.text_primary });
        r.draw_text(label, rect.x + 42.0, rect.y, rect.w - 48.0, rect.h, 11.5, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
    }

    fn draw_tool_row(&self, r: &D2DRenderer, rect: RectF, icon: Icon, label: &str, shortcut: &str, primary: bool, pal: &Palette) {
        let hovered = rect.contains(self.mouse_x, self.mouse_y);
        let bg = if primary {
            if hovered { pal.accent } else { pal.surface_active }
        } else if hovered {
            pal.surface_hover
        } else {
            pal.input_bg
        };
        r.fill_rounded_rect(rect.x, rect.y, rect.w, rect.h, 11.0, bg);
        draw_icon(r, icon, rect.x + 20.0, rect.y + rect.h * 0.5, 14.0, if primary { pal.accent } else { pal.text_primary });
        r.draw_text(label, rect.x + 36.0, rect.y, rect.w - 116.0, rect.h, 12.0, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
        r.draw_text(shortcut, rect.x + rect.w - 78.0, rect.y, 68.0, rect.h, 10.0, FontWeight::Medium, TextAlign::Right, false, pal.text_muted);
    }

    fn draw_icon_btn(&self, r: &D2DRenderer, rect: RectF, icon: Icon, active: bool, pal: &Palette) {
        let hovered = rect.contains(self.mouse_x, self.mouse_y);
        let bg = if active {
            pal.surface_active
        } else if hovered {
            pal.surface_hover
        } else {
            pal.surface
        };
        r.fill_rounded_rect(rect.x, rect.y, rect.w, rect.h, 9.0, bg);
        draw_icon(
            r,
            icon,
            rect.x + rect.w * 0.5,
            rect.y + rect.h * 0.5,
            13.0,
            if active { pal.accent } else { pal.text_primary },
        );
    }

    fn draw_btn(&self, r: &D2DRenderer, rect: RectF, label: &str, active: bool, pal: &Palette) {
        let hovered = rect.contains(self.mouse_x, self.mouse_y);
        let bg = if active {
            pal.surface_active
        } else if hovered {
            pal.surface_hover
        } else {
            pal.surface
        };
        r.fill_rounded_rect(rect.x, rect.y, rect.w, rect.h, 9.0, bg);
        if active {
            r.stroke_rounded_rect(rect.x, rect.y, rect.w, rect.h, 9.0, 1.0, pal.accent);
        }
        r.draw_text(
            label,
            rect.x + 6.0,
            rect.y,
            rect.w - 12.0,
            rect.h,
            11.0,
            if active { FontWeight::SemiBold } else { FontWeight::Medium },
            TextAlign::Center,
            false,
            if active { pal.text_primary } else { pal.text_secondary },
        );
    }
}

fn fmt_mmss(ms: i64) -> String {
    let total = (ms.max(0) / 1000) as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}

fn fmt_bytes(b: u64) -> String {
    if b >= 1_048_576 {
        format!("{:.1} MB", b as f64 / 1_048_576.0)
    } else if b >= 1024 {
        format!("{:.0} KB", b as f64 / 1024.0)
    } else {
        format!("{b} B")
    }
}
