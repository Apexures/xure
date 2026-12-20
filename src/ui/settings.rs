use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;

use crate::config::{
    data_dir, preset_cities, set_autostart, Language, NotchPosition, NotchSize, OpenMode,
    BUILTIN_PROFILES,
};
use crate::i18n::Strings;
use crate::icons::{draw_icon, Icon};
use crate::physics::SpringPreset;
use crate::render::{D2DRenderer, FontWeight, TextAlign};
use crate::services::astro::LocalDateTime;
use crate::system::clipboard::open_path_in_shell;
use crate::theme::{
    rgba, AccentColor, BackdropMode, BongoStyle, BotColor, BotEyeStyle, CollapsedSlot, EffectTier,
    HarmonyMode, MascotHat, MechProfile, NotchStyle, OsdMode, OsdPosition, Palette,
    ParticleDensity, PlayerSkin, ScrubberMode, ThemeMode, VisualizerMode,
};
use crate::ui::notch::NotchApp;
use crate::ui::RectF;

pub const SETTINGS_W: i32 = 780;
pub const SETTINGS_H: i32 = 650;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    Appearance,
    Motion,
    Media,
    Mascot,
    Live,
    Tools,
    Profiles,
    Shortcuts,
}

impl SettingsSection {
    pub const ALL: [SettingsSection; 8] = [
        SettingsSection::Appearance,
        SettingsSection::Motion,
        SettingsSection::Media,
        SettingsSection::Mascot,
        SettingsSection::Live,
        SettingsSection::Tools,
        SettingsSection::Profiles,
        SettingsSection::Shortcuts,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Appearance => "appearance",
            Self::Motion => "motion",
            Self::Media => "media",
            Self::Mascot => "mascot",
            Self::Live => "live",
            Self::Tools => "tools",
            Self::Profiles => "profiles",
            Self::Shortcuts => "shortcuts",
        }
    }

    pub fn label(self, s: Strings) -> &'static str {
        match self {
            Self::Appearance => s.sec_appearance(),
            Self::Motion => s.sec_motion(),
            Self::Media => s.sec_media(),
            Self::Mascot => s.sec_mascot(),
            Self::Live => s.sec_live(),
            Self::Tools => s.sec_tools(),
            Self::Profiles => s.sec_profiles(),
            Self::Shortcuts => s.sec_shortcuts(),
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Appearance => Icon::Palette,
            Self::Motion => Icon::Sparkles,
            Self::Media => Icon::Music,
            Self::Mascot => Icon::Bolt,
            Self::Live => Icon::Widgets,
            Self::Tools => Icon::Sliders,
            Self::Profiles => Icon::Globe,
            Self::Shortcuts => Icon::Lock,
        }
    }

    pub fn badge_color(self) -> windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F {
        match self {
            Self::Appearance => rgba(88, 86, 214, 1.0),
            Self::Motion => rgba(255, 102, 168, 1.0),
            Self::Media => rgba(64, 156, 255, 1.0),
            Self::Mascot => rgba(52, 209, 132, 1.0),
            Self::Live => rgba(175, 82, 222, 1.0),
            Self::Tools => rgba(48, 200, 200, 1.0),
            Self::Profiles => rgba(255, 159, 10, 1.0),
            Self::Shortcuts => rgba(110, 130, 165, 1.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderKey {
    GlassOpacity,
    GlassMinOpacity,
    RefractionStrength,
    ChromaticDispersion,
    AudioRimIntensity,
    CircadianStrength,
    WeatherDensity,
    AmbilightHeight,
    AmbilightOpacity,
    GooeyStrength,
    GooeySpread,
    SquashIntensity,
    SpecularStrength,
    ParallaxStrength,
    RippleOpacity,
    RippleRadius,
    DockScale,
    DockRadius,
    VizSensitivity,
    VizSmoothing,
    WordPopScale,
    GlobalLyricsOffset,
    AmbientMaster,
    AmbientChannel(usize),
    BongoWpm,
    SleepHour,
    AgentTimeout,
    UsbHudDuration,
    TeleprompterFont,
    TeleprompterSpeed,
    TeleprompterOpacity,
    EyeBreakInterval,
    EyeBreakDuration,
    NotifDuration,
    WinSwitcherMax,
    DownloadsMinKb,
    MechVolume,
    MechPitchVar,
    ShakeSensitivity,
    OsdLinger,
    OsdFont,
}

#[derive(Debug, Clone)]
enum SettingAction {
    CloseWindow,
    QuitApp,
    FocusSearch,
    ClearSearch,
    SelectSection(SettingsSection),
    ResetSection,
    ResetAll,
    ExportJson,
    ImportJson,
    OpenDataDir,
    TestFx,
    TestPrivacy,
    // Appearance
    SetNotchStyle(NotchStyle),
    SetTheme(ThemeMode),
    SetBackdropMode(BackdropMode),
    SetRefractionFps(u32),
    ToggleAudioRim,
    ToggleAudioRimMic,
    ToggleCircadian,
    ToggleWeatherFx,
    PreviewWeather(&'static str),
    ToggleAmbilight,
    ToggleAmbilightMusicOnly,
    SetAccent(AccentColor),
    SetNotchSize(NotchSize),
    SetLanguage(Language),
    ToggleIridescentRim,
    // Motion
    ToggleReduceMotion,
    SetSpringPreset(SpringPreset),
    ToggleSplitIsland,
    ToggleAdaptiveMorph,
    ToggleGooey,
    ToggleDragToMove,
    ToggleLockPosition,
    ToggleDockMagnify,
    ToggleSquash,
    ToggleSpecular,
    ToggleParallax,
    ToggleRippleClick,
    ToggleRippleBass,
    ToggleParticles,
    ToggleParticlePomodoro,
    ToggleParticleTodo,
    ToggleParticleWater,
    ToggleParticleCharger,
    SetParticleDensity(ParticleDensity),
    // Media
    SetPlayerSkin(PlayerSkin),
    ToggleCassetteShake,
    SetVizCollapsed(VisualizerMode),
    SetVizExpanded(VisualizerMode),
    SetScrubberMode(ScrubberMode),
    ToggleScrubberHoverTip,
    ToggleScrubberAnimated,
    ToggleAutoLyrics,
    ToggleWordPop,
    ToggleDepthLyrics,
    ToggleDualLang,
    SetDualLangTarget(&'static str),
    ToggleAmbientPauseMedia,
    // Mascot
    SetBotColor(BotColor),
    SetBotEyeStyle(BotEyeStyle),
    ToggleIdleEyes,
    ToggleBotAccessories,
    ToggleBongo,
    SetBongoStyle(BongoStyle),
    ToggleXpSystem,
    SetMascotHat(MascotHat),
    ResetMascotXp,
    ToggleDragFeed,
    TogglePeekABoo,
    ToggleAppMood,
    // Live & OS (Phase 3)
    ToggleAiAgent,
    ToggleAiAutoExpand,
    ToggleAiChime,
    SimulateAiApproval,
    ToggleUsbHud,
    ToggleTeleprompterOpen,
    ToggleTeleprompterAutoCam,
    ToggleTeleprompterMirror,
    OpenTeleprompterFile,
    ToggleEyeBreak,
    ToggleEyeBreak478,
    ToggleEyeBreakSkipFs,
    ToggleEyeBreakChime,
    TestEyeBreakNow,
    ToggleNotifMirror,
    ToggleNotifHideBody,
    TestNotifSample,
    ToggleDownloads,
    ToggleMechSound,
    SetMechProfile(MechProfile),
    ToggleMechKeyUp,
    TestMechClick,
    ToggleShelfQuickHash,
    ToggleShakeSummon,
    ToggleKeystrokeOsd,
    SetOsdMode(OsdMode),
    SetOsdPos(OsdPosition),
    ToggleLoupeWcag,
    SetLoupeHarmony(HarmonyMode),
    // Tools & Layout
    SetOpenMode(OpenMode),
    SetNotchPosition(NotchPosition),
    ToggleAutoHideStrip,
    ToggleVisibleTab(usize),
    SetCollapsedRight(CollapsedSlot),
    // Profiles & Location
    ApplyPreset(String),
    SaveCustomSlot(String),
    DeleteCustomProfile(String),
    SelectCityIndex(usize),
    CycleCity,
    CyclePrayerMethod,
    TogglePrayerSound,
    // Shortcuts, Perf & Privacy
    ToggleThrottleBattery,
    ToggleThrottleFullscreen,
    ToggleBossKeyEnabled,
    ToggleBossMaskLyrics,
    ToggleBossMaskTodo,
    ToggleBossMaskClipboard,
    ToggleBossMaskNotes,
    ToggleFullscreenHide,
    ToggleFollowMonitor,
    ToggleAutostart,
    DragSlider(SliderKey, f32, f32),
}

struct SettingHit {
    rect: RectF,
    action: SettingAction,
    scrollable: bool,
}

pub struct SettingsView {
    pub section: SettingsSection,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub scroll_y: f32,
    pub max_scroll: f32,
    pub search_query: String,
    pub search_focused: bool,
    active_slider: Option<(SliderKey, f32, f32)>,
    dirty_save: bool,
    status_msg: Option<(String, Instant)>,
    content_clip: RectF,
    hits: Vec<SettingHit>,
    pub close_requested: bool,
    pub quit_requested: bool,
}

impl SettingsView {
    pub fn new() -> Self {
        Self {
            section: SettingsSection::Appearance,
            mouse_x: -1.0,
            mouse_y: -1.0,
            scroll_y: 0.0,
            max_scroll: 0.0,
            search_query: String::new(),
            search_focused: false,
            active_slider: None,
            dirty_save: false,
            status_msg: None,
            content_clip: RectF::new(0.0, 0.0, SETTINGS_W as f32, SETTINGS_H as f32),
            hits: Vec::with_capacity(96),
            close_requested: false,
            quit_requested: false,
        }
    }

    fn set_status(&mut self, msg: impl Into<String>) {
        self.status_msg = Some((msg.into(), Instant::now() + Duration::from_secs(3)));
    }

    pub fn focus_search(&mut self) {
        self.search_focused = true;
    }

    pub fn clear_search_or_blur(&mut self) -> bool {
        if !self.search_query.is_empty() {
            self.search_query.clear();
            self.scroll_y = 0.0;
            true
        } else if self.search_focused {
            self.search_focused = false;
            true
        } else {
            false
        }
    }

    pub fn handle_char(&mut self, ch: char) -> bool {
        if !self.search_focused {
            return false;
        }
        if ch == '\x08' {
            self.search_query.pop();
            self.scroll_y = 0.0;
            return true;
        }
        if ch == '\r' || ch == '\n' {
            self.search_focused = false;
            return true;
        }
        if !ch.is_control() && self.search_query.chars().count() < 42 {
            self.search_query.push(ch);
            self.scroll_y = 0.0;
            return true;
        }
        false
    }

    /// Returns true if the point is in the top draggable titlebar strip (outside interactive controls).
    pub fn is_titlebar_drag_zone(&self, x: f32, y: f32) -> bool {
        y <= 42.0 && !self.hits.iter().any(|h| !h.scrollable && h.rect.contains(x, y))
    }

    pub fn handle_wheel(&mut self, delta: i16) -> bool {
        if self.max_scroll <= 1.0 {
            return false;
        }
        let step = if delta > 0 { -48.0 } else { 48.0 };
        let next = (self.scroll_y + step).clamp(0.0, self.max_scroll);
        if (next - self.scroll_y).abs() > 0.5 {
            self.scroll_y = next;
            true
        } else {
            false
        }
    }

    pub fn handle_mouse_move(&mut self, x: f32, y: f32, app: &mut NotchApp) -> bool {
        self.mouse_x = x;
        self.mouse_y = y;
        if let Some((key, rx, rw)) = self.active_slider {
            let frac = ((x - rx) / rw.max(1.0)).clamp(0.0, 1.0);
            self.apply_slider_value(key, frac, app);
            self.dirty_save = true;
            return true;
        }
        false
    }

    pub fn handle_mouse_up(&mut self, app: &mut NotchApp) {
        self.active_slider = None;
        if self.dirty_save {
            self.dirty_save = false;
            app.config.clamp_all();
            app.config.save();
            app.sync_targets();
        }
    }

    fn apply_slider_value(&self, key: SliderKey, frac: f32, app: &mut NotchApp) {
        let f = frac.clamp(0.0, 1.0);
        match key {
            SliderKey::GlassOpacity => {
                app.config.appearance.glass_opacity = (0.25 + f * 0.75)
                    .max(app.config.appearance.glass_min_opacity);
            }
            SliderKey::GlassMinOpacity => {
                app.config.appearance.glass_min_opacity = 0.25 + f * 0.70;
                if app.config.appearance.glass_opacity < app.config.appearance.glass_min_opacity {
                    app.config.appearance.glass_opacity = app.config.appearance.glass_min_opacity;
                }
            }
            SliderKey::RefractionStrength => app.config.appearance.refraction_strength = f,
            SliderKey::ChromaticDispersion => app.config.appearance.chromatic_dispersion = f,
            SliderKey::AudioRimIntensity => app.config.appearance.audio_rim_intensity = 0.1 + f * 0.9,
            SliderKey::CircadianStrength => app.config.appearance.circadian_strength = f,
            SliderKey::WeatherDensity => app.config.appearance.weather_fx_density = 0.1 + f * 0.9,
            SliderKey::AmbilightHeight => app.config.appearance.ambilight_height = 10.0 + f * 54.0,
            SliderKey::AmbilightOpacity => app.config.appearance.ambilight_opacity = 0.08 + f * 0.72,
            SliderKey::GooeyStrength => app.config.motion.gooey_strength = f,
            SliderKey::GooeySpread => app.config.motion.gooey_spread = 6.0 + f * 16.0,
            SliderKey::SquashIntensity => app.config.motion.squash_intensity = f,
            SliderKey::SpecularStrength => app.config.motion.specular_strength = f,
            SliderKey::ParallaxStrength => app.config.motion.parallax_strength = f,
            SliderKey::RippleOpacity => app.config.motion.ripple_opacity = 0.10 + f * 0.90,
            SliderKey::RippleRadius => app.config.motion.ripple_radius_pct = 0.50 + f * 1.30,
            SliderKey::DockScale => app.config.motion.dock_magnify_scale = 1.0 + f * 0.35,
            SliderKey::DockRadius => app.config.motion.dock_magnify_radius = 36.0 + f * 74.0,
            SliderKey::VizSensitivity => app.config.media.viz_sensitivity = 0.40 + f * 2.10,
            SliderKey::VizSmoothing => app.config.media.viz_smoothing = 0.10 + f * 0.82,
            SliderKey::WordPopScale => app.config.media.word_pop_scale = 1.0 + f * 0.14,
            SliderKey::GlobalLyricsOffset => {
                app.config.media.global_lyrics_offset_ms = (-3000.0 + f * 6000.0).round() as i64;
            }
            SliderKey::AmbientMaster => {
                app.config.media.ambient_master = f;
                app.sync_ambient_mixer();
            }
            SliderKey::AmbientChannel(i) => {
                if i < 8 {
                    app.config.media.ambient_levels[i] = f;
                    app.sync_ambient_mixer();
                }
            }
            SliderKey::BongoWpm => app.config.mascot.wpm_sweat_threshold = (30.0 + f * 150.0).round() as u32,
            SliderKey::SleepHour => app.config.mascot.sleep_hour_start = (19.0 + f * 4.0).round() as u32,
            SliderKey::AgentTimeout => app.config.live.ai_agent_timeout_secs = (15.0 + f * 585.0).round() as u32,
            SliderKey::UsbHudDuration => app.config.live.usb_hud_duration_secs = (2.0 + f * 8.0).round() as u32,
            SliderKey::TeleprompterFont => app.config.live.teleprompter_font_size = 12.0 + f * 14.0,
            SliderKey::TeleprompterSpeed => app.config.live.teleprompter_scroll_speed = 6.0 + f * 84.0,
            SliderKey::TeleprompterOpacity => app.config.live.teleprompter_opacity = 0.35 + f * 0.63,
            SliderKey::EyeBreakInterval => app.config.live.eye_break_interval_min = (5.0 + f * 55.0).round() as u32,
            SliderKey::EyeBreakDuration => app.config.live.eye_break_duration_secs = (10.0 + f * 50.0).round() as u32,
            SliderKey::NotifDuration => app.config.live.notif_duration_secs = (2.0 + f * 8.0).round() as u32,
            SliderKey::WinSwitcherMax => app.config.live.win_switcher_max_items = (4.0 + f * 12.0).round() as usize,
            SliderKey::DownloadsMinKb => app.config.live.downloads_min_kb = (64.0 + f * 4032.0).round() as u64,
            SliderKey::MechVolume => app.config.tools.mech_volume = 0.05 + f * 0.95,
            SliderKey::MechPitchVar => app.config.tools.mech_pitch_var = f * 0.50,
            SliderKey::ShakeSensitivity => app.config.tools.shake_sensitivity = 0.20 + f * 0.80,
            SliderKey::OsdLinger => app.config.tools.keystroke_osd_linger_ms = (400.0 + f * 2100.0).round() as u32,
            SliderKey::OsdFont => app.config.tools.keystroke_osd_font = 11.0 + f * 11.0,
        }
    }

    fn slider_frac(key: SliderKey, app: &NotchApp) -> f32 {
        match key {
            SliderKey::GlassOpacity => ((app.config.appearance.glass_opacity - 0.25) / 0.75).clamp(0.0, 1.0),
            SliderKey::GlassMinOpacity => ((app.config.appearance.glass_min_opacity - 0.25) / 0.70).clamp(0.0, 1.0),
            SliderKey::RefractionStrength => app.config.appearance.refraction_strength.clamp(0.0, 1.0),
            SliderKey::ChromaticDispersion => app.config.appearance.chromatic_dispersion.clamp(0.0, 1.0),
            SliderKey::AudioRimIntensity => ((app.config.appearance.audio_rim_intensity - 0.1) / 0.9).clamp(0.0, 1.0),
            SliderKey::CircadianStrength => app.config.appearance.circadian_strength.clamp(0.0, 1.0),
            SliderKey::WeatherDensity => ((app.config.appearance.weather_fx_density - 0.1) / 0.9).clamp(0.0, 1.0),
            SliderKey::AmbilightHeight => ((app.config.appearance.ambilight_height - 10.0) / 54.0).clamp(0.0, 1.0),
            SliderKey::AmbilightOpacity => ((app.config.appearance.ambilight_opacity - 0.08) / 0.72).clamp(0.0, 1.0),
            SliderKey::GooeyStrength => app.config.motion.gooey_strength.clamp(0.0, 1.0),
            SliderKey::GooeySpread => ((app.config.motion.gooey_spread - 6.0) / 16.0).clamp(0.0, 1.0),
            SliderKey::SquashIntensity => app.config.motion.squash_intensity.clamp(0.0, 1.0),
            SliderKey::SpecularStrength => app.config.motion.specular_strength.clamp(0.0, 1.0),
            SliderKey::ParallaxStrength => app.config.motion.parallax_strength.clamp(0.0, 1.0),
            SliderKey::RippleOpacity => ((app.config.motion.ripple_opacity - 0.10) / 0.90).clamp(0.0, 1.0),
            SliderKey::RippleRadius => ((app.config.motion.ripple_radius_pct - 0.50) / 1.30).clamp(0.0, 1.0),
            SliderKey::DockScale => ((app.config.motion.dock_magnify_scale - 1.0) / 0.35).clamp(0.0, 1.0),
            SliderKey::DockRadius => ((app.config.motion.dock_magnify_radius - 36.0) / 74.0).clamp(0.0, 1.0),
            SliderKey::VizSensitivity => ((app.config.media.viz_sensitivity - 0.40) / 2.10).clamp(0.0, 1.0),
            SliderKey::VizSmoothing => ((app.config.media.viz_smoothing - 0.10) / 0.82).clamp(0.0, 1.0),
            SliderKey::WordPopScale => ((app.config.media.word_pop_scale - 1.0) / 0.14).clamp(0.0, 1.0),
            SliderKey::GlobalLyricsOffset => ((app.config.media.global_lyrics_offset_ms as f32 + 3000.0) / 6000.0).clamp(0.0, 1.0),
            SliderKey::AmbientMaster => app.config.media.ambient_master.clamp(0.0, 1.0),
            SliderKey::AmbientChannel(i) => app.config.media.ambient_levels.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0),
            SliderKey::BongoWpm => ((app.config.mascot.wpm_sweat_threshold as f32 - 30.0) / 150.0).clamp(0.0, 1.0),
            SliderKey::SleepHour => ((app.config.mascot.sleep_hour_start as f32 - 19.0) / 4.0).clamp(0.0, 1.0),
            SliderKey::AgentTimeout => ((app.config.live.ai_agent_timeout_secs as f32 - 15.0) / 585.0).clamp(0.0, 1.0),
            SliderKey::UsbHudDuration => ((app.config.live.usb_hud_duration_secs as f32 - 2.0) / 8.0).clamp(0.0, 1.0),
            SliderKey::TeleprompterFont => ((app.config.live.teleprompter_font_size - 12.0) / 14.0).clamp(0.0, 1.0),
            SliderKey::TeleprompterSpeed => ((app.config.live.teleprompter_scroll_speed - 6.0) / 84.0).clamp(0.0, 1.0),
            SliderKey::TeleprompterOpacity => ((app.config.live.teleprompter_opacity - 0.35) / 0.63).clamp(0.0, 1.0),
            SliderKey::EyeBreakInterval => ((app.config.live.eye_break_interval_min as f32 - 5.0) / 55.0).clamp(0.0, 1.0),
            SliderKey::EyeBreakDuration => ((app.config.live.eye_break_duration_secs as f32 - 10.0) / 50.0).clamp(0.0, 1.0),
            SliderKey::NotifDuration => ((app.config.live.notif_duration_secs as f32 - 2.0) / 8.0).clamp(0.0, 1.0),
            SliderKey::WinSwitcherMax => ((app.config.live.win_switcher_max_items as f32 - 4.0) / 12.0).clamp(0.0, 1.0),
            SliderKey::DownloadsMinKb => ((app.config.live.downloads_min_kb as f32 - 64.0) / 4032.0).clamp(0.0, 1.0),
            SliderKey::MechVolume => ((app.config.tools.mech_volume - 0.05) / 0.95).clamp(0.0, 1.0),
            SliderKey::MechPitchVar => (app.config.tools.mech_pitch_var / 0.50).clamp(0.0, 1.0),
            SliderKey::ShakeSensitivity => ((app.config.tools.shake_sensitivity - 0.20) / 0.80).clamp(0.0, 1.0),
            SliderKey::OsdLinger => ((app.config.tools.keystroke_osd_linger_ms as f32 - 400.0) / 2100.0).clamp(0.0, 1.0),
            SliderKey::OsdFont => ((app.config.tools.keystroke_osd_font - 11.0) / 11.0).clamp(0.0, 1.0),
        }
    }

    pub fn handle_click(&mut self, x: f32, y: f32, app: &mut NotchApp, _hwnd: HWND) -> bool {
        self.mouse_x = x;
        self.mouse_y = y;
        let in_clip = self.content_clip.contains(x, y);
        let Some(action) = self
            .hits
            .iter()
            .rev()
            .find(|h| (!h.scrollable || in_clip) && h.rect.contains(x, y))
            .map(|h| h.action.clone())
        else {
            self.search_focused = false;
            return false;
        };

        let is_id = app.config.language == Language::Id;
        match action {
            SettingAction::CloseWindow => {
                self.close_requested = true;
            }
            SettingAction::QuitApp => {
                self.quit_requested = true;
            }
            SettingAction::FocusSearch => {
                self.search_focused = true;
            }
            SettingAction::ClearSearch => {
                self.search_query.clear();
                self.scroll_y = 0.0;
            }
            SettingAction::SelectSection(sec) => {
                self.search_focused = false;
                self.search_query.clear();
                if self.section != sec {
                    self.section = sec;
                    self.scroll_y = 0.0;
                }
            }
            SettingAction::ResetSection => {
                app.config.reset_section(self.section.key());
                app.config.save();
                app.sync_targets();
                self.set_status(if is_id { "Bagian di-reset ke bawaan" } else { "Section reset to defaults" });
            }
            SettingAction::ResetAll => {
                app.config.reset_section("all");
                app.config.save();
                app.sync_targets();
                self.set_status(if is_id { "Semua pengaturan di-reset" } else { "All settings reset" });
            }
            SettingAction::ExportJson => match app.config.export_to_file() {
                Ok(_) => self.set_status(if is_id { "Diekspor: xure-config-export.json" } else { "Exported: xure-config-export.json" }),
                Err(e) => self.set_status(format!("Export err: {e}")),
            },
            SettingAction::ImportJson => match app.config.import_from_file() {
                Ok(_) => {
                    app.sync_targets();
                    self.set_status(if is_id { "Impor JSON berhasil!" } else { "JSON imported!" });
                }
                Err(_) => self.set_status(if is_id { "Taruh xure-config-export.json di folder data" } else { "Place xure-config-export.json in data dir" }),
            },
            SettingAction::OpenDataDir => {
                open_path_in_shell(&data_dir().to_string_lossy());
            }
            SettingAction::TestFx => {
                app.preview_fx_burst();
                self.set_status(if is_id { "Efek diuji pada Notch!" } else { "Preview fired on Notch!" });
            }
            SettingAction::TestPrivacy => {
                app.toggle_privacy_mask();
            }
            SettingAction::DragSlider(key, rx, rw) => {
                self.active_slider = Some((key, rx, rw));
                let frac = ((x - rx) / rw.max(1.0)).clamp(0.0, 1.0);
                self.apply_slider_value(key, frac, app);
                self.dirty_save = true;
            }
            SettingAction::SetNotchStyle(st) => {
                app.config.notch_style = st;
                app.config.save();
                app.flash_iridescent(1600);
                app.sync_targets();
            }
            SettingAction::SetTheme(mode) => {
                app.config.theme = mode;
                app.config.save();
            }
            SettingAction::SetBackdropMode(bm) => {
                app.config.appearance.backdrop_mode = bm;
                app.config.save();
            }
            SettingAction::SetRefractionFps(fps) => {
                app.config.appearance.refraction_fps = fps;
                app.config.save();
            }
            SettingAction::ToggleAudioRim => {
                app.config.appearance.audio_rim_enabled = !app.config.appearance.audio_rim_enabled;
                app.config.save();
            }
            SettingAction::ToggleAudioRimMic => {
                app.config.appearance.audio_rim_mic_glow = !app.config.appearance.audio_rim_mic_glow;
                app.config.save();
            }
            SettingAction::ToggleCircadian => {
                app.config.appearance.circadian_enabled = !app.config.appearance.circadian_enabled;
                app.config.save();
            }
            SettingAction::ToggleWeatherFx => {
                app.config.appearance.weather_fx_enabled = !app.config.appearance.weather_fx_enabled;
                app.config.save();
            }
            SettingAction::PreviewWeather(kind) => {
                app.trigger_weather_preview(kind);
                self.set_status(format!("{}: {kind}", if is_id { "Tes cuaca" } else { "Preview" }));
            }
            SettingAction::ToggleAmbilight => {
                app.config.appearance.ambilight_enabled = !app.config.appearance.ambilight_enabled;
                app.config.save();
            }
            SettingAction::ToggleAmbilightMusicOnly => {
                app.config.appearance.ambilight_music_only = !app.config.appearance.ambilight_music_only;
                app.config.save();
            }
            SettingAction::SetAccent(ac) => {
                app.config.accent = ac;
                app.config.save();
            }
            SettingAction::SetBotColor(bc) => {
                app.config.bot_color = bc;
                app.config.save();
            }
            SettingAction::SetBotEyeStyle(es) => {
                app.config.bot_eye_style = es;
                app.config.save();
            }
            SettingAction::SetNotchSize(sz) => {
                app.config.notch_size = sz;
                app.config.save();
                app.sync_targets();
            }
            SettingAction::SetNotchPosition(pos) => {
                app.config.notch_position = pos;
                app.config.save();
                app.pending_notch_relocate = true;
            }
            SettingAction::SetLanguage(lang) => {
                app.config.language = lang;
                app.config.save();
            }
            SettingAction::SetOpenMode(mode) => {
                app.config.open_mode = mode;
                app.config.save();
            }
            SettingAction::ToggleIridescentRim => {
                app.config.iridescent_rim = !app.config.iridescent_rim;
                if app.config.iridescent_rim {
                    app.flash_iridescent(1800);
                }
                app.config.save();
            }
            SettingAction::ToggleReduceMotion => {
                app.config.motion.reduce_motion = !app.config.motion.reduce_motion;
                app.config.save();
            }
            SettingAction::SetSpringPreset(p) => {
                app.config.motion.spring_preset = p;
                app.config.save();
                app.apply_spring_preset();
                app.preview_fx_burst();
            }
            SettingAction::ToggleSplitIsland => {
                app.config.split_island = !app.config.split_island;
                app.config.save();
                app.sync_targets();
            }
            SettingAction::ToggleAdaptiveMorph => {
                app.config.adaptive_morph = !app.config.adaptive_morph;
                app.config.save();
                app.sync_targets();
            }
            SettingAction::ToggleGooey => {
                app.config.motion.gooey_enabled = !app.config.motion.gooey_enabled;
                app.config.save();
            }
            SettingAction::ToggleDragToMove => {
                app.config.motion.drag_to_move = !app.config.motion.drag_to_move;
                app.config.save();
            }
            SettingAction::ToggleLockPosition => {
                app.config.motion.lock_position = !app.config.motion.lock_position;
                app.config.save();
            }
            SettingAction::ToggleDockMagnify => {
                app.config.motion.dock_magnify_enabled = !app.config.motion.dock_magnify_enabled;
                app.config.save();
            }
            SettingAction::ToggleSquash => {
                app.config.motion.squash_enabled = !app.config.motion.squash_enabled;
                app.config.save();
            }
            SettingAction::ToggleSpecular => {
                app.config.motion.specular_enabled = !app.config.motion.specular_enabled;
                app.config.save();
            }
            SettingAction::ToggleParallax => {
                app.config.motion.parallax_enabled = !app.config.motion.parallax_enabled;
                app.config.save();
            }
            SettingAction::ToggleRippleClick => {
                app.config.motion.ripple_on_click = !app.config.motion.ripple_on_click;
                app.config.save();
            }
            SettingAction::ToggleRippleBass => {
                app.config.motion.ripple_on_bass = !app.config.motion.ripple_on_bass;
                app.config.save();
            }
            SettingAction::ToggleParticles => {
                app.config.motion.particles_enabled = !app.config.motion.particles_enabled;
                app.config.save();
            }
            SettingAction::ToggleParticlePomodoro => {
                app.config.motion.particle_pomodoro = !app.config.motion.particle_pomodoro;
                app.config.save();
            }
            SettingAction::ToggleParticleTodo => {
                app.config.motion.particle_todo = !app.config.motion.particle_todo;
                app.config.save();
            }
            SettingAction::ToggleParticleWater => {
                app.config.motion.particle_water = !app.config.motion.particle_water;
                app.config.save();
            }
            SettingAction::ToggleParticleCharger => {
                app.config.motion.particle_charger = !app.config.motion.particle_charger;
                app.config.save();
            }
            SettingAction::SetParticleDensity(d) => {
                app.config.motion.particle_density = d;
                app.config.save();
                app.preview_fx_burst();
            }
            SettingAction::SetPlayerSkin(sk) => {
                app.config.media.player_skin = sk;
                app.config.vinyl_mode = sk == PlayerSkin::Vinyl;
                app.config.save();
            }
            SettingAction::ToggleCassetteShake => {
                app.config.media.cassette_bass_shake = !app.config.media.cassette_bass_shake;
                app.config.save();
            }
            SettingAction::SetVizCollapsed(v) => {
                app.config.media.viz_collapsed = v;
                app.config.save();
            }
            SettingAction::SetVizExpanded(v) => {
                app.config.media.viz_expanded = v;
                app.config.save();
            }
            SettingAction::SetScrubberMode(sm) => {
                app.config.media.scrubber_mode = sm;
                app.config.save();
            }
            SettingAction::ToggleScrubberHoverTip => {
                app.config.media.scrubber_hover_tip = !app.config.media.scrubber_hover_tip;
                app.config.save();
            }
            SettingAction::ToggleScrubberAnimated => {
                app.config.media.scrubber_animated_peaks = !app.config.media.scrubber_animated_peaks;
                app.config.save();
            }
            SettingAction::ToggleAutoLyrics => {
                app.config.auto_lyrics = !app.config.auto_lyrics;
                app.show_lyrics = app.config.auto_lyrics;
                if app.config.auto_lyrics
                    && app.media_snap.has_session
                    && app.last_lyrics_key != app.media_snap.track_key
                {
                    app.trigger_lyrics_fetch();
                }
                app.config.save();
                app.sync_targets();
            }
            SettingAction::ToggleWordPop => {
                app.config.media.word_pop_enabled = !app.config.media.word_pop_enabled;
                app.config.save();
            }
            SettingAction::ToggleDepthLyrics => {
                app.config.media.depth_lyrics_enabled = !app.config.media.depth_lyrics_enabled;
                app.config.save();
            }
            SettingAction::ToggleDualLang => {
                app.config.media.dual_lang_lyrics = !app.config.media.dual_lang_lyrics;
                app.config.save();
                if app.config.media.dual_lang_lyrics {
                    app.last_translated_key.clear();
                    app.trigger_lyrics_translation_if_needed();
                }
            }
            SettingAction::SetDualLangTarget(lang) => {
                app.config.media.dual_lang_target = lang.to_string();
                app.config.save();
                if app.config.media.dual_lang_lyrics {
                    app.last_translated_key.clear();
                    app.trigger_lyrics_translation_if_needed();
                }
            }
            SettingAction::ToggleAmbientPauseMedia => {
                app.config.media.ambient_pause_on_media = !app.config.media.ambient_pause_on_media;
                app.config.save();
                app.sync_ambient_mixer();
            }
            SettingAction::ToggleIdleEyes => {
                app.config.idle_eyes = !app.config.idle_eyes;
                app.config.save();
                app.sync_targets();
            }
            SettingAction::ToggleBotAccessories => {
                app.config.bot_accessories = !app.config.bot_accessories;
                app.config.save();
            }
            SettingAction::ToggleBongo => {
                app.config.mascot.bongo_enabled = !app.config.mascot.bongo_enabled;
                let need = app.config.mascot.bongo_enabled
                    || app.config.tools.mech_sound_enabled
                    || app.config.tools.keystroke_osd_enabled;
                app.input_hook.configure(
                    need,
                    app.config.tools.keystroke_osd_enabled,
                    app.config.tools.keystroke_osd_mode == OsdMode::ShortcutsOnly,
                );
                app.config.save();
            }
            SettingAction::SetBongoStyle(bs) => {
                app.config.mascot.bongo_style = bs;
                app.mascot.on_key_pulse(bs, false);
                app.config.save();
            }
            SettingAction::ToggleXpSystem => {
                app.config.mascot.xp_enabled = !app.config.mascot.xp_enabled;
                app.config.save();
            }
            SettingAction::SetMascotHat(h) => {
                app.config.mascot.hat_override = h;
                app.config.save();
            }
            SettingAction::ResetMascotXp => {
                app.data.mascot_xp = 0;
                app.data.mascot_level = 1;
                app.data.save();
                self.set_status(if is_id { "XP Maskot di-reset" } else { "Mascot XP reset" });
            }
            SettingAction::ToggleDragFeed => {
                app.config.mascot.drag_feed_enabled = !app.config.mascot.drag_feed_enabled;
                app.config.save();
            }
            SettingAction::TogglePeekABoo => {
                app.config.mascot.peek_a_boo_enabled = !app.config.mascot.peek_a_boo_enabled;
                app.config.save();
            }
            SettingAction::ToggleAppMood => {
                app.config.mascot.app_mood_enabled = !app.config.mascot.app_mood_enabled;
                app.config.save();
            }
            SettingAction::ToggleAiAgent => {
                app.config.live.ai_agent_enabled = !app.config.live.ai_agent_enabled;
                app.config.save();
            }
            SettingAction::ToggleAiAutoExpand => {
                app.config.live.ai_agent_auto_expand = !app.config.live.ai_agent_auto_expand;
                app.config.save();
            }
            SettingAction::ToggleAiChime => {
                app.config.live.ai_agent_chime = !app.config.live.ai_agent_chime;
                app.config.save();
            }
            SettingAction::SimulateAiApproval => {
                app.config.live.ai_agent_enabled = true;
                app.simulate_agent_approval();
                self.set_status(if is_id { "Simulasi AI approval aktif" } else { "Simulated AI approval" });
            }
            SettingAction::ToggleUsbHud => {
                app.config.live.usb_hud_enabled = !app.config.live.usb_hud_enabled;
                app.config.save();
            }
            SettingAction::ToggleTeleprompterOpen => {
                app.teleprompter_open = !app.teleprompter_open;
                app.teleprompter_scroll = 0.0;
                app.teleprompter_playing = true;
            }
            SettingAction::ToggleTeleprompterAutoCam => {
                app.config.live.teleprompter_auto_on_cam = !app.config.live.teleprompter_auto_on_cam;
                app.config.save();
            }
            SettingAction::ToggleTeleprompterMirror => {
                app.config.live.teleprompter_mirror = !app.config.live.teleprompter_mirror;
                app.config.save();
            }
            SettingAction::OpenTeleprompterFile => {
                let p = data_dir().join("teleprompter.txt");
                if !p.exists() {
                    let _ = std::fs::write(&p, "Tulis atau tempel skrip presentasi kamu di sini.\nXure Teleprompter akan menggulirkannya tepat di bawah webcam!");
                }
                open_path_in_shell(&p.to_string_lossy());
            }
            SettingAction::ToggleEyeBreak => {
                app.config.live.eye_break_enabled = !app.config.live.eye_break_enabled;
                app.eye_break_accum_secs = 0.0;
                app.config.save();
            }
            SettingAction::ToggleEyeBreak478 => {
                app.config.live.eye_break_478 = !app.config.live.eye_break_478;
                app.config.save();
            }
            SettingAction::ToggleEyeBreakSkipFs => {
                app.config.live.eye_break_skip_fullscreen = !app.config.live.eye_break_skip_fullscreen;
                app.config.save();
            }
            SettingAction::ToggleEyeBreakChime => {
                app.config.live.eye_break_chime = !app.config.live.eye_break_chime;
                app.config.save();
            }
            SettingAction::TestEyeBreakNow => {
                app.trigger_eye_break_now();
                self.set_status(if is_id { "Panduan napas dimulai!" } else { "Breathing guide started!" });
            }
            SettingAction::ToggleNotifMirror => {
                app.config.live.notif_mirror_enabled = !app.config.live.notif_mirror_enabled;
                app.config.save();
            }
            SettingAction::ToggleNotifHideBody => {
                app.config.live.notif_hide_body = !app.config.live.notif_hide_body;
                app.config.save();
            }
            SettingAction::TestNotifSample => {
                let n = app.notif_mirror.push_sample(is_id);
                let body = if app.config.live.notif_hide_body { "•••••••".into() } else { n.body };
                app.show_toast(format!("{} · {}", n.app, n.title), body, None, app.config.live.notif_duration_secs as u64);
            }
            SettingAction::ToggleDownloads => {
                app.config.live.downloads_enabled = !app.config.live.downloads_enabled;
                app.config.save();
            }
            SettingAction::ToggleMechSound => {
                app.config.tools.mech_sound_enabled = !app.config.tools.mech_sound_enabled;
                app.config.save();
            }
            SettingAction::SetMechProfile(p) => {
                app.config.tools.mech_profile = p;
                app.config.save();
                crate::system::mech_sound::play_mech_click(p, app.config.tools.mech_volume, app.config.tools.mech_pitch_var, false, 7);
            }
            SettingAction::ToggleMechKeyUp => {
                app.config.tools.mech_key_up = !app.config.tools.mech_key_up;
                app.config.save();
            }
            SettingAction::TestMechClick => {
                crate::system::mech_sound::play_mech_click(app.config.tools.mech_profile, app.config.tools.mech_volume, app.config.tools.mech_pitch_var, false, 42);
            }
            SettingAction::ToggleShelfQuickHash => {
                app.config.tools.shelf_quick_hash = !app.config.tools.shelf_quick_hash;
                app.config.save();
            }
            SettingAction::ToggleShakeSummon => {
                app.config.tools.shake_summon_enabled = !app.config.tools.shake_summon_enabled;
                app.config.save();
            }
            SettingAction::ToggleKeystrokeOsd => {
                app.config.tools.keystroke_osd_enabled = !app.config.tools.keystroke_osd_enabled;
                app.config.save();
            }
            SettingAction::SetOsdMode(m) => {
                app.config.tools.keystroke_osd_mode = m;
                app.config.save();
            }
            SettingAction::SetOsdPos(p) => {
                app.config.tools.keystroke_osd_pos = p;
                app.config.save();
            }
            SettingAction::ToggleLoupeWcag => {
                app.config.tools.loupe_wcag_enabled = !app.config.tools.loupe_wcag_enabled;
                app.config.save();
            }
            SettingAction::SetLoupeHarmony(h) => {
                app.config.tools.loupe_harmony_mode = h;
                app.config.save();
            }
            SettingAction::ToggleAutoHideStrip => {
                app.config.auto_hide_strip = !app.config.auto_hide_strip;
                app.config.save();
                app.sync_targets();
            }
            SettingAction::ToggleVisibleTab(idx) => {
                if idx < 5 {
                    let cur = app.config.tools.visible_tabs[idx];
                    let active_cnt = app.config.tools.visible_tabs.iter().filter(|&&v| v).count();
                    if !cur || active_cnt > 1 {
                        app.config.tools.visible_tabs[idx] = !cur;
                        if cur && app.active_tab == crate::ui::NotchTab::PRIMARY[idx] {
                            if let Some(first) = app.config.tools.visible_tabs.iter().position(|&v| v) {
                                app.active_tab = crate::ui::NotchTab::PRIMARY[first];
                            }
                        }
                        app.config.save();
                    }
                }
            }
            SettingAction::SetCollapsedRight(sl) => {
                app.config.tools.collapsed_right = sl;
                app.config.save();
            }
            SettingAction::ApplyPreset(name) => {
                if app.config.apply_preset(&name) {
                    app.config.save();
                    app.sync_targets();
                    app.flash_iridescent(1400);
                    self.set_status(format!("{}: {}", if is_id { "Profil" } else { "Profile" }, name));
                }
            }
            SettingAction::SaveCustomSlot(name) => {
                if app.config.save_custom_profile(&name).is_ok() {
                    app.config.save();
                    self.set_status(if is_id { "Disimpan ke profil kustom" } else { "Saved custom profile" });
                }
            }
            SettingAction::DeleteCustomProfile(name) => {
                if app.config.delete_custom_profile(&name) {
                    app.config.save();
                    self.set_status(if is_id { "Profil dihapus" } else { "Profile deleted" });
                }
            }
            SettingAction::SelectCityIndex(idx) => {
                let cities = preset_cities();
                if let Some(city) = cities.get(idx) {
                    app.config.city = city.clone();
                    app.config.save();
                    app.recompute_prayer();
                    app.refresh_weather();
                }
            }
            SettingAction::CycleCity => {
                let cities = preset_cities();
                let idx = cities
                    .iter()
                    .position(|c| c.name.eq_ignore_ascii_case(&app.config.city.name))
                    .unwrap_or(0);
                app.config.city = cities[(idx + 1) % cities.len()].clone();
                app.config.save();
                app.recompute_prayer();
                app.refresh_weather();
            }
            SettingAction::CyclePrayerMethod => {
                app.config.prayer_method = app.config.prayer_method.next();
                app.config.save();
                app.recompute_prayer();
            }
            SettingAction::TogglePrayerSound => {
                app.config.prayer_sound = !app.config.prayer_sound;
                app.config.save();
            }
            SettingAction::ToggleThrottleBattery => {
                app.config.privacy.auto_throttle_battery = !app.config.privacy.auto_throttle_battery;
                app.config.save();
            }
            SettingAction::ToggleThrottleFullscreen => {
                app.config.privacy.auto_throttle_fullscreen = !app.config.privacy.auto_throttle_fullscreen;
                app.config.save();
            }
            SettingAction::ToggleBossKeyEnabled => {
                app.config.privacy.boss_key_enabled = !app.config.privacy.boss_key_enabled;
                if !app.config.privacy.boss_key_enabled {
                    app.privacy_masked = false;
                }
                app.config.save();
            }
            SettingAction::ToggleBossMaskLyrics => {
                app.config.privacy.boss_mask_lyrics = !app.config.privacy.boss_mask_lyrics;
                app.config.save();
            }
            SettingAction::ToggleBossMaskTodo => {
                app.config.privacy.boss_mask_todo = !app.config.privacy.boss_mask_todo;
                app.config.save();
            }
            SettingAction::ToggleBossMaskClipboard => {
                app.config.privacy.boss_mask_clipboard = !app.config.privacy.boss_mask_clipboard;
                app.config.save();
            }
            SettingAction::ToggleBossMaskNotes => {
                app.config.privacy.boss_mask_notes = !app.config.privacy.boss_mask_notes;
                app.config.save();
            }
            SettingAction::ToggleFullscreenHide => {
                app.config.fullscreen_auto_hide = !app.config.fullscreen_auto_hide;
                app.config.save();
            }
            SettingAction::ToggleFollowMonitor => {
                app.config.follow_active_monitor = !app.config.follow_active_monitor;
                app.config.save();
            }
            SettingAction::ToggleAutostart => {
                let next = !app.config.start_with_windows;
                if set_autostart(next) {
                    app.config.start_with_windows = next;
                    app.config.save();
                }
            }
        }
        true
    }

    pub fn render(
        &mut self,
        r: &D2DRenderer,
        app: &NotchApp,
        blurred_backdrop: Option<&ID2D1Bitmap1>,
    ) {
        self.hits.clear();
        r.begin_frame();

        let pal = Palette::for_theme(app.config.theme, app.config.accent, app.wallpaper_accent);
        let s = app.s();
        let pad = 10.0;
        let wx = pad;
        let wy = pad;
        let ww = SETTINGS_W as f32 - pad * 2.0;
        let wh = SETTINGS_H as f32 - pad * 2.0;

        let bg = if app.config.theme.uses_wallpaper_blur() {
            blurred_backdrop
        } else {
            None
        };
        r.draw_glass_capsule(wx, wy, ww, wh, 18.0, &pal, SETTINGS_W as f32, SETTINGS_H as f32, bg);

        // Sidebar (8 organized sections)
        let side_w = 194.0;
        r.fill_rounded_rect(wx + 1.0, wy + 1.0, side_w, wh - 2.0, 17.0, pal.surface);
        r.draw_line(
            r.snap(wx + side_w),
            wy + 8.0,
            r.snap(wx + side_w),
            wy + wh - 8.0,
            1.0,
            pal.border,
        );

        // Traffic light close button + brand
        let close_dot = RectF::new(wx + 14.0, wy + 14.0, 16.0, 16.0);
        r.fill_circle(wx + 22.0, wy + 22.0, 6.0, rgba(255, 95, 87, 1.0));
        r.fill_circle(wx + 42.0, wy + 22.0, 6.0, rgba(254, 188, 46, 0.55));
        r.fill_circle(wx + 62.0, wy + 22.0, 6.0, rgba(40, 200, 64, 0.55));
        if close_dot.contains(self.mouse_x, self.mouse_y) {
            draw_icon(r, Icon::Close, wx + 22.0, wy + 22.0, 6.5, rgba(60, 0, 0, 0.85));
        }
        self.hits.push(SettingHit { rect: close_dot, action: SettingAction::CloseWindow, scrollable: false });

        r.draw_text("Xure", wx + 18.0, wy + 44.0, 90.0, 26.0, 19.0, FontWeight::Bold, TextAlign::Left, false, pal.text_primary);
        r.draw_text(
            "v1.0",
            wx + 112.0,
            wy + 50.0,
            62.0,
            18.0,
            11.0,
            FontWeight::SemiBold,
            TextAlign::Right,
            false,
            pal.accent,
        );

        let mut sy = wy + 80.0;
        for sec in SettingsSection::ALL {
            let row = RectF::new(wx + 10.0, sy, side_w - 20.0, 35.0);
            let active = self.search_query.is_empty() && self.section == sec;
            let hovered = row.contains(self.mouse_x, self.mouse_y);
            if active {
                r.fill_rounded_rect(row.x, row.y, row.w, row.h, 9.0, pal.surface_active);
            } else if hovered {
                r.fill_rounded_rect(row.x, row.y, row.w, row.h, 9.0, pal.surface_hover);
            }
            r.fill_rounded_rect(row.x + 8.0, row.y + 6.5, 22.0, 22.0, 6.5, sec.badge_color());
            draw_icon(r, sec.icon(), row.x + 19.0, row.y + 17.5, 11.5, rgba(255, 255, 255, 0.98));
            r.draw_text(
                sec.label(s),
                row.x + 36.0,
                row.y,
                row.w - 42.0,
                row.h,
                11.8,
                if active { FontWeight::SemiBold } else { FontWeight::Medium },
                TextAlign::Left,
                false,
                if active { pal.text_primary } else { pal.text_secondary },
            );
            self.hits.push(SettingHit { rect: row, action: SettingAction::SelectSection(sec), scrollable: false });
            sy += 40.0;
        }

        // Active Profile chip, Quit App button & Power Guard hint at bottom of sidebar
        let prof_y = wy + wh - 98.0;
        r.fill_rounded_rect(wx + 12.0, prof_y, side_w - 24.0, 24.0, 7.0, pal.surface_active);
        let prof_lbl = format!("{} · {}", if s.id { "Profil" } else { "Profile" }, app.config.active_profile);
        r.draw_text(&prof_lbl, wx + 20.0, prof_y, side_w - 40.0, 24.0, 10.2, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);

        let quit_rect = RectF::new(wx + 12.0, wy + wh - 66.0, side_w - 24.0, 28.0);
        let quit_hov = quit_rect.contains(self.mouse_x, self.mouse_y);
        let quit_bg = if quit_hov { rgba(255, 69, 58, 0.30) } else { rgba(255, 69, 58, 0.18) };
        let quit_fg = if pal.is_light { rgba(196, 36, 28, 1.0) } else { rgba(255, 138, 130, 1.0) };
        r.fill_rounded_rect(quit_rect.x, quit_rect.y, quit_rect.w, quit_rect.h, 8.0, quit_bg);
        r.stroke_rounded_rect(
            quit_rect.x,
            quit_rect.y,
            quit_rect.w,
            quit_rect.h,
            8.0,
            1.0,
            if quit_hov { rgba(255, 69, 58, 0.62) } else { rgba(255, 69, 58, 0.34) },
        );
        draw_icon(r, Icon::Close, quit_rect.x + 16.0, quit_rect.y + 14.0, 10.0, quit_fg);
        r.draw_text(
            if s.id { "Keluar Xure" } else { "Quit Xure" },
            quit_rect.x + 28.0,
            quit_rect.y,
            quit_rect.w - 36.0,
            quit_rect.h,
            11.0,
            FontWeight::SemiBold,
            TextAlign::Left,
            false,
            quit_fg,
        );
        self.hits.push(SettingHit { rect: quit_rect, action: SettingAction::QuitApp, scrollable: false });

        let guard_txt = if app.perf_throttled {
            if s.id { "Hemat Daya Aktif" } else { "Perf Guard Throttled" }
        } else {
            "Ctrl+F Cari · Esc Tutup"
        };
        r.draw_text(
            if !s.id && !app.perf_throttled { "Ctrl+F Search · Esc Close" } else { guard_txt },
            wx + 14.0,
            wy + wh - 30.0,
            side_w - 28.0,
            20.0,
            9.5,
            FontWeight::Regular,
            TextAlign::Left,
            false,
            if app.perf_throttled { pal.warning } else { pal.text_muted },
        );

        // Right header + Search bar (pinned)
        let px = wx + side_w + 20.0;
        let pw = ww - side_w - 40.0;
        let py = wy + 16.0;

        let top_close = RectF::new(wx + ww - 38.0, wy + 14.0, 24.0, 24.0);
        if top_close.contains(self.mouse_x, self.mouse_y) {
            r.fill_rounded_rect(top_close.x, top_close.y, top_close.w, top_close.h, 7.0, pal.surface_hover);
        }
        draw_icon(r, Icon::Close, top_close.x + 12.0, top_close.y + 12.0, 10.0, pal.text_muted);
        self.hits.push(SettingHit { rect: top_close, action: SettingAction::CloseWindow, scrollable: false });

        let hdr_title = if !self.search_query.is_empty() {
            if s.id { "Hasil Pencarian" } else { "Search Results" }
        } else {
            self.section.label(s)
        };
        r.draw_text(hdr_title, px, py, pw - 42.0, 26.0, 18.0, FontWeight::Bold, TextAlign::Left, false, pal.text_primary);

        // Real-time search input bar
        let sbar = RectF::new(px, py + 32.0, pw, 30.0);
        r.fill_rounded_rect(sbar.x, sbar.y, sbar.w, sbar.h, 8.5, pal.input_bg);
        r.stroke_rounded_rect(
            sbar.x,
            sbar.y,
            sbar.w,
            sbar.h,
            8.5,
            if self.search_focused { 1.3 } else { 0.8 },
            if self.search_focused { pal.accent } else { pal.border },
        );
        draw_icon(r, Icon::ScanText, sbar.x + 15.0, sbar.y + 15.0, 11.5, pal.text_muted);
        let q_txt = if self.search_query.is_empty() {
            if self.search_focused { format!("| {}", s.settings_search_ph()) } else { s.settings_search_ph().to_string() }
        } else if self.search_focused {
            format!("{}|", self.search_query)
        } else {
            self.search_query.clone()
        };
        r.draw_text(
            &q_txt,
            sbar.x + 28.0,
            sbar.y,
            sbar.w - 58.0,
            sbar.h,
            11.0,
            FontWeight::Regular,
            TextAlign::Left,
            false,
            if self.search_query.is_empty() { pal.text_muted } else { pal.text_primary },
        );
        self.hits.push(SettingHit { rect: sbar, action: SettingAction::FocusSearch, scrollable: false });
        if !self.search_query.is_empty() {
            let clr = RectF::new(sbar.x + sbar.w - 26.0, sbar.y + 4.0, 22.0, 22.0);
            draw_icon(r, Icon::Close, clr.x + 11.0, clr.y + 11.0, 9.0, pal.text_muted);
            self.hits.push(SettingHit { rect: clr, action: SettingAction::ClearSearch, scrollable: false });
        }

        // Scrollable body viewport
        let footer_h = 42.0;
        let clip_top = py + 70.0;
        let clip_h = (wy + wh - footer_h - clip_top).max(100.0);
        self.content_clip = RectF::new(px - 6.0, clip_top, pw + 12.0, clip_h);
        r.push_clip(self.content_clip.x, self.content_clip.y, self.content_clip.w, self.content_clip.h);

        let start_y = clip_top + 4.0 - self.scroll_y;
        let mut cursor_y = start_y;

        let searching = !self.search_query.trim().is_empty();
        if searching {
            self.render_search_results(r, app, &pal, px, pw, &mut cursor_y);
        } else {
            match self.section {
                SettingsSection::Appearance => self.render_appearance(r, app, &pal, px, pw, &mut cursor_y),
                SettingsSection::Motion => self.render_motion(r, app, &pal, px, pw, &mut cursor_y),
                SettingsSection::Media => self.render_media(r, app, &pal, px, pw, &mut cursor_y),
                SettingsSection::Mascot => self.render_mascot(r, app, &pal, px, pw, &mut cursor_y),
                SettingsSection::Live => self.render_live(r, app, &pal, px, pw, &mut cursor_y),
                SettingsSection::Tools => self.render_tools(r, app, &pal, px, pw, &mut cursor_y),
                SettingsSection::Profiles => self.render_profiles(r, app, &pal, px, pw, &mut cursor_y),
                SettingsSection::Shortcuts => self.render_shortcuts(r, app, &pal, px, pw, &mut cursor_y),
            }
        }

        let content_h = (cursor_y - start_y).max(0.0);
        self.max_scroll = (content_h - clip_h + 14.0).max(0.0);
        if self.scroll_y > self.max_scroll {
            self.scroll_y = self.max_scroll;
        }
        r.pop_clip();

        if self.max_scroll > 4.0 {
            let track_x = wx + ww - 9.0;
            let track_y = clip_top + 4.0;
            let track_h = clip_h - 8.0;
            let thumb_h = ((clip_h / (content_h + 14.0)) * track_h).clamp(28.0, track_h);
            let thumb_y = track_y + (self.scroll_y / self.max_scroll) * (track_h - thumb_h);
            r.fill_rounded_rect(track_x, track_y, 3.5, track_h, 1.8, rgba(128, 135, 150, 0.14));
            r.fill_rounded_rect(track_x, thumb_y, 3.5, thumb_h, 1.8, pal.accent);
        }

        // Fixed footer bar: Reset Section | Reset All | Status message
        let fy = wy + wh - footer_h;
        r.draw_line(px, r.snap(fy), px + pw, r.snap(fy), 1.0, pal.border);
        let rs_btn = RectF::new(px, fy + 8.0, 96.0, 26.0);
        let ra_btn = RectF::new(px + 102.0, fy + 8.0, 92.0, 26.0);
        self.draw_seg(r, rs_btn, s.reset_section_btn(), false, &pal, false);
        self.draw_seg(r, ra_btn, s.reset_all_btn(), false, &pal, false);
        self.hits.push(SettingHit { rect: rs_btn, action: SettingAction::ResetSection, scrollable: false });
        self.hits.push(SettingHit { rect: ra_btn, action: SettingAction::ResetAll, scrollable: false });

        let st_txt = if let Some((ref msg, until)) = self.status_msg {
            if Instant::now() < until { msg.as_str() } else { "" }
        } else if s.id {
            "Perubahan tersimpan otomatis"
        } else {
            "Changes save automatically"
        };
        r.draw_text(
            st_txt,
            px + 202.0,
            fy + 8.0,
            pw - 204.0,
            26.0,
            10.2,
            FontWeight::Medium,
            TextAlign::Right,
            false,
            if self.status_msg.as_ref().map(|(_, u)| Instant::now() < *u).unwrap_or(false) {
                pal.success
            } else {
                pal.text_muted
            },
        );

        r.end_frame();
    }

    fn render_preview_stage(&self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, y: f32) -> f32 {
        let s = app.s();
        let stage_h = 66.0;
        r.draw_card_surface(px, y, pw, stage_h, 13.0, pal, self.mouse_x, self.mouse_y, false);
        let mini_w = 216.0;
        let mini_h = if app.config.notch_style == NotchStyle::MinimalEdge { 18.0 } else { 32.0 };
        let mini_x = px + (pw - mini_w) * 0.5;
        let mini_y = if app.config.notch_style == NotchStyle::FloatingIsland { y + 12.0 } else { y + 2.0 };
        r.draw_notch_shell_styled(
            app.config.notch_style,
            mini_x,
            mini_y,
            mini_w,
            mini_h,
            15.0,
            9.0,
            pal,
            SETTINGS_W as f32,
            SETTINGS_H as f32,
            None,
            None,
            if app.config.iridescent_rim { 0.85 } else { 0.0 },
            Some(0.45),
            0.42,
        );
        if app.config.notch_style != NotchStyle::MinimalEdge {
            if app.config.split_island {
                r.draw_companion_bubble(
                    mini_x + mini_w,
                    mini_x + mini_w + 8.0,
                    mini_y + 2.0,
                    54.0,
                    mini_h - 4.0,
                    pal,
                    SETTINGS_W as f32,
                    SETTINGS_H as f32,
                    None,
                );
                r.draw_text("24:59", mini_x + mini_w + 10.0, mini_y + 2.0, 50.0, mini_h - 4.0, 10.0, FontWeight::Bold, TextAlign::Center, false, pal.accent);
            }
            app.mascot.render_integrated(
                r,
                mini_x + 28.0,
                mini_y + mini_h * 0.5,
                8.2,
                0.4,
                pal,
                app.config.bot_color,
                app.config.bot_eye_style,
                None,
            );
            r.draw_text(
                app.config.notch_style.label(s),
                mini_x + 38.0,
                mini_y,
                mini_w - 52.0,
                mini_h,
                11.0,
                FontWeight::SemiBold,
                TextAlign::Center,
                false,
                rgba(245, 248, 255, 0.92),
            );
        }
        let mut fx_tags: Vec<&str> = Vec::new();
        if app.config.appearance.audio_rim_enabled {
            fx_tags.push(if s.id { "Audio Rim" } else { "Audio Rim" });
        }
        if app.config.appearance.circadian_enabled {
            fx_tags.push("Circadian");
        }
        if app.config.appearance.weather_fx_enabled {
            fx_tags.push(if s.id { "Cuaca" } else { "Weather" });
        }
        if app.config.appearance.ambilight_enabled {
            fx_tags.push("Ambilight");
        }
        let left_lbl = if fx_tags.is_empty() {
            if s.id { "Pratinjau Live".to_string() } else { "Live Preview".to_string() }
        } else {
            format!("{} · {}", if s.id { "Live" } else { "Live" }, fx_tags.join(" · "))
        };
        r.draw_text(
            &left_lbl,
            px + 12.0,
            y + stage_h - 19.0,
            pw * 0.62,
            15.0,
            9.4,
            FontWeight::Medium,
            TextAlign::Left,
            false,
            pal.text_muted,
        );
        r.draw_text(
            app.config.theme.label(s),
            px + pw * 0.62,
            y + stage_h - 19.0,
            pw * 0.38 - 12.0,
            15.0,
            9.8,
            FontWeight::Medium,
            TextAlign::Right,
            false,
            pal.text_muted,
        );
        stage_h + 12.0
    }

    fn draw_preview_tag(&self, r: &D2DRenderer, x: f32, y: f32, w: f32, label: &str, active: bool, pal: &Palette) {
        let bg = if active {
            if pal.is_light { pal.surface_active } else { rgba(18, 24, 34, 0.68) }
        } else {
            pal.surface
        };
        r.fill_rounded_rect(x, y, w, 17.0, 5.0, bg);
        if active {
            r.stroke_rounded_rect(x, y, w, 17.0, 5.0, 1.0, pal.accent);
        }
        r.draw_text(
            label,
            x + 2.0,
            y,
            w - 4.0,
            17.0,
            8.6,
            if active { FontWeight::SemiBold } else { FontWeight::Medium },
            TextAlign::Center,
            false,
            if active { pal.text_primary } else { pal.text_secondary },
        );
    }

    fn render_motion_preview(&self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, y: f32) -> f32 {
        let id = app.config.language == Language::Id;
        let h = 76.0;
        r.draw_card_surface(px, y, pw, h, 13.0, pal, self.mouse_x, self.mouse_y, false);

        // Left: Spring response curve graph
        let gx = px + 14.0;
        let gy = y + 12.0;
        let gw = 166.0;
        let gh = 40.0;
        r.fill_rounded_rect(gx, gy, gw, gh, 8.0, pal.surface);
        r.draw_line(gx + 8.0, gy + 14.0, gx + gw - 8.0, gy + 14.0, 0.8, pal.border);
        let pts: [(f32, f32); 7] = if app.config.motion.reduce_motion {
            [
                (gx + 8.0, gy + gh - 8.0),
                (gx + 32.0, gy + 14.0),
                (gx + 58.0, gy + 14.0),
                (gx + 86.0, gy + 14.0),
                (gx + 114.0, gy + 14.0),
                (gx + 140.0, gy + 14.0),
                (gx + gw - 8.0, gy + 14.0),
            ]
        } else {
            match app.config.motion.spring_preset {
                SpringPreset::Calm => [
                    (gx + 8.0, gy + gh - 8.0),
                    (gx + 34.0, gy + 24.0),
                    (gx + 62.0, gy + 17.0),
                    (gx + 90.0, gy + 14.5),
                    (gx + 118.0, gy + 14.0),
                    (gx + 142.0, gy + 14.0),
                    (gx + gw - 8.0, gy + 14.0),
                ],
                SpringPreset::Balanced => [
                    (gx + 8.0, gy + gh - 8.0),
                    (gx + 32.0, gy + 13.0),
                    (gx + 56.0, gy + 10.0),
                    (gx + 82.0, gy + 15.5),
                    (gx + 108.0, gy + 13.8),
                    (gx + 134.0, gy + 14.0),
                    (gx + gw - 8.0, gy + 14.0),
                ],
                SpringPreset::Snappy => [
                    (gx + 8.0, gy + gh - 8.0),
                    (gx + 24.0, gy + 9.0),
                    (gx + 44.0, gy + 15.0),
                    (gx + 68.0, gy + 14.0),
                    (gx + 96.0, gy + 14.0),
                    (gx + 128.0, gy + 14.0),
                    (gx + gw - 8.0, gy + 14.0),
                ],
                SpringPreset::Bouncy => [
                    (gx + 8.0, gy + gh - 8.0),
                    (gx + 28.0, gy + 6.0),
                    (gx + 52.0, gy + 20.0),
                    (gx + 78.0, gy + 9.5),
                    (gx + 104.0, gy + 16.5),
                    (gx + 132.0, gy + 13.0),
                    (gx + gw - 8.0, gy + 14.0),
                ],
            }
        };
        let curve_col = if app.config.motion.reduce_motion { pal.text_muted } else { pal.accent };
        r.draw_smooth_area_curve(&pts, gy + gh - 6.0, 1.8, curve_col, 0.24);

        // Right: Mini interactive capsule + Gooey bridge + Ripple rings + Particle sparkles
        let cx = px + 266.0;
        let cy = y + 32.0;
        let pill_w = if app.config.split_island { 108.0 } else { 150.0 };
        let px0 = cx - pill_w * 0.5 + (if app.config.split_island { -18.0 } else { 0.0 });
        let py0 = cy - 12.0;
        if !app.config.motion.reduce_motion && (app.config.motion.ripple_on_click || app.config.motion.ripple_on_bass) {
            let r_alpha = (app.config.motion.ripple_opacity * 0.45).clamp(0.12, 0.55);
            r.stroke_circle(px0 + pill_w * 0.5, cy, 18.0, 1.2, windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: r_alpha, ..pal.accent });
            r.stroke_circle(px0 + pill_w * 0.5, cy, 27.0, 0.8, windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: r_alpha * 0.5, ..pal.accent });
        }
        if app.config.split_island && app.config.motion.gooey_enabled && !app.config.motion.reduce_motion {
            let bridge_a = (0.35 + app.config.motion.gooey_strength * 0.45).clamp(0.25, 0.85);
            r.fill_rounded_rect(px0 + pill_w - 6.0, cy - 6.0, 24.0, 12.0, 6.0, windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: bridge_a, ..rgba(16, 20, 28, 1.0) });
        }
        r.fill_rounded_rect(px0, py0, pill_w, 24.0, 12.0, rgba(16, 20, 28, 0.92));
        r.stroke_rounded_rect(px0, py0, pill_w, 24.0, 12.0, 1.0, pal.accent);
        if app.config.motion.specular_enabled && !app.config.motion.reduce_motion {
            r.fill_rounded_rect(px0 + 10.0, py0 + 2.0, 44.0, 5.0, 2.5, rgba(255, 255, 255, (0.14 + app.config.motion.specular_strength * 0.25).clamp(0.1, 0.42)));
        }
        if app.config.split_island {
            r.fill_rounded_rect(px0 + pill_w + 10.0, py0 + 2.0, 44.0, 20.0, 10.0, rgba(16, 20, 28, 0.92));
            r.stroke_rounded_rect(px0 + pill_w + 10.0, py0 + 2.0, 44.0, 20.0, 10.0, 0.9, pal.accent);
        }
        if app.config.motion.particles_enabled && !app.config.motion.reduce_motion {
            let dots = [(px0 - 12.0, cy - 12.0), (px0 + 18.0, cy - 18.0), (px0 + pill_w + 58.0, cy - 14.0), (px0 + pill_w + 64.0, cy + 10.0), (px0 + 6.0, cy + 15.0)];
            let cnt = match app.config.motion.particle_density {
                ParticleDensity::Low => 2,
                ParticleDensity::Medium => 4,
                ParticleDensity::High => 5,
            };
            for &(dx, dy) in dots.iter().take(cnt) {
                r.fill_circle(dx, dy, 2.2, pal.accent);
            }
        }

        // Far right: compact active motion chips
        let tx = px + pw - 134.0;
        self.draw_preview_tag(r, tx, y + 11.0, 58.0, app.config.motion.spring_preset.label(id), !app.config.motion.reduce_motion, pal);
        self.draw_preview_tag(r, tx + 62.0, y + 11.0, 58.0, if app.config.motion.gooey_enabled { "Gooey" } else { "Split" }, app.config.split_island && !app.config.motion.reduce_motion, pal);
        self.draw_preview_tag(r, tx, y + 32.0, 58.0, "Ripple", (app.config.motion.ripple_on_click || app.config.motion.ripple_on_bass) && !app.config.motion.reduce_motion, pal);
        self.draw_preview_tag(r, tx + 62.0, y + 32.0, 58.0, if id { "Partikel" } else { "Particles" }, app.config.motion.particles_enabled && !app.config.motion.reduce_motion, pal);

        let caption = if app.config.motion.reduce_motion {
            if id { "Pratinjau · Reduce Motion aktif (efek dekoratif dijeda)" } else { "Preview · Reduce Motion active (decorative FX paused)" }
        } else if id {
            "Pratinjau · Kurva pegas, gooey, ripple & partikel"
        } else {
            "Preview · Spring curve, gooey, ripples & particles"
        };
        r.draw_text(caption, px + 14.0, y + h - 19.0, pw - 28.0, 15.0, 9.2, FontWeight::Medium, TextAlign::Left, false, pal.text_muted);
        h + 12.0
    }

    fn render_live_preview(&self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, y: f32) -> f32 {
        let id = app.config.language == Language::Id;
        let h = 84.0;
        r.draw_card_surface(px, y, pw, h, 13.0, pal, self.mouse_x, self.mouse_y, false);

        let left_w = (pw - 36.0) * 0.52;
        let lx = px + 12.0;
        let ly = y + 10.0;
        // Left mock toast: AI Agent / Notif Mirror preview
        r.fill_rounded_rect(lx, ly, left_w, 46.0, 9.0, pal.surface);
        r.stroke_rounded_rect(lx, ly, left_w, 46.0, 9.0, 0.9, if app.config.live.ai_agent_enabled || app.config.live.notif_mirror_enabled { pal.accent } else { pal.border });
        r.fill_circle(lx + 14.0, ly + 16.0, 4.0, if app.config.live.ai_agent_enabled { pal.success } else { pal.text_muted });
        r.draw_text(
            if app.config.live.ai_agent_enabled {
                if id { "AI Agent · Menunggu Izin" } else { "AI Agent · Needs Approval" }
            } else if id {
                "Mirror Notifikasi (Sampel)"
            } else {
                "Notification Mirror (Sample)"
            },
            lx + 24.0,
            ly + 6.0,
            left_w - 32.0,
            16.0,
            9.8,
            FontWeight::SemiBold,
            TextAlign::Left,
            false,
            pal.text_primary,
        );
        let body_preview = if app.config.live.notif_hide_body {
            "••••••  •••••  ••••••••"
        } else if id {
            "Contoh pratinjau pesan & status langsung"
        } else {
            "Sample live message & approval preview"
        };
        r.draw_text(body_preview, lx + 12.0, ly + 24.0, left_w - 22.0, 16.0, 9.2, FontWeight::Regular, TextAlign::Left, false, pal.text_muted);

        // Right mock: Breathing Eye-Break circle + Teleprompter mini lines
        let rx = lx + left_w + 12.0;
        let rw = pw - left_w - 36.0;
        r.fill_rounded_rect(rx, ly, rw, 46.0, 9.0, pal.surface);
        let bcx = rx + 24.0;
        let bcy = ly + 23.0;
        let bcol = if app.config.live.eye_break_enabled { pal.accent } else { pal.text_muted };
        r.stroke_circle(bcx, bcy, 13.0, 1.5, windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: 0.35, ..bcol });
        r.stroke_circle(bcx, bcy, 8.5, 1.8, bcol);
        r.draw_text(
            if app.config.live.eye_break_478 { "4-7-8" } else { "4-4-4" },
            rx + 44.0,
            ly + 7.0,
            rw - 52.0,
            15.0,
            9.6,
            FontWeight::SemiBold,
            TextAlign::Left,
            false,
            pal.text_primary,
        );
        let tp_txt = if app.teleprompter_open {
            if id { "Teleprompter: Aktif" } else { "Teleprompter: Open" }
        } else {
            if id { "Skrip · {}px" } else { "Script · {}px" }
        };
        let tp_fmt = if app.teleprompter_open {
            tp_txt.to_string()
        } else {
            tp_txt.replace("{}", &format!("{:.0}", app.config.live.teleprompter_font_size))
        };
        r.draw_text(&tp_fmt, rx + 44.0, ly + 23.0, rw - 52.0, 15.0, 9.1, FontWeight::Regular, TextAlign::Left, false, pal.text_muted);

        // Bottom live chips
        let cy_chip = y + h - 22.0;
        let cw = (pw - 36.0) / 4.0;
        self.draw_preview_tag(r, px + 12.0, cy_chip, cw, "AI Agent", app.config.live.ai_agent_enabled, pal);
        self.draw_preview_tag(r, px + 12.0 + (cw + 4.0), cy_chip, cw, "USB HUD", app.config.live.usb_hud_enabled, pal);
        self.draw_preview_tag(r, px + 12.0 + (cw + 4.0) * 2.0, cy_chip, cw, "Eye-Break", app.config.live.eye_break_enabled, pal);
        self.draw_preview_tag(r, px + 12.0 + (cw + 4.0) * 3.0, cy_chip, cw, "Downloads", app.config.live.downloads_enabled, pal);
        h + 12.0
    }

    fn render_tools_preview(&self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, y: f32) -> f32 {
        let s = app.s();
        let id = s.id;
        let h = 84.0;
        r.draw_card_surface(px, y, pw, h, 13.0, pal, self.mouse_x, self.mouse_y, false);

        // Mini monitor top bar showing Notch position + auto-hide hairline + right slot
        let bx = px + 12.0;
        let by = y + 10.0;
        let bw = pw - 24.0;
        r.fill_rounded_rect(bx, by, bw, 26.0, 6.0, pal.surface);
        if app.config.auto_hide_strip {
            r.fill_rounded_rect(bx + bw * 0.5 - 38.0, by, 76.0, 3.0, 1.5, pal.accent);
        }
        let nw = 104.0;
        let nx = match app.config.notch_position {
            NotchPosition::Left => bx + 10.0,
            NotchPosition::Center => bx + (bw - nw) * 0.5,
            NotchPosition::Right => bx + bw - nw - 10.0,
        };
        r.fill_rounded_rect(nx, by + 3.0, nw, 20.0, 10.0, rgba(16, 20, 28, 0.92));
        r.stroke_rounded_rect(nx, by + 3.0, nw, 20.0, 10.0, 0.9, pal.accent);
        r.draw_text(
            app.config.tools.collapsed_right.label(id),
            nx + 8.0,
            by + 3.0,
            nw - 16.0,
            20.0,
            9.0,
            FontWeight::SemiBold,
            TextAlign::Center,
            false,
            rgba(245, 248, 255, 0.92),
        );

        // Visible primary tab pills preview
        let t_labels = [s.tab_media(), s.tab_widgets(), s.tab_focus(), s.tab_shelf(), s.tab_quick()];
        let tw = (bw - 16.0) / 5.0;
        for (i, lbl) in t_labels.iter().enumerate() {
            self.draw_preview_tag(r, bx + i as f32 * (tw + 4.0), y + 41.0, tw, lbl, app.config.tools.visible_tabs[i], pal);
        }

        // Bottom active tool chips
        let cy_chip = y + h - 22.0;
        let cw = (bw - 16.0) / 5.0;
        self.draw_preview_tag(r, bx, cy_chip, cw, "Mech", app.config.tools.mech_sound_enabled, pal);
        self.draw_preview_tag(r, bx + (cw + 4.0), cy_chip, cw, "SHA-256", app.config.tools.shelf_quick_hash, pal);
        self.draw_preview_tag(r, bx + (cw + 4.0) * 2.0, cy_chip, cw, "Shake", app.config.tools.shake_summon_enabled, pal);
        self.draw_preview_tag(r, bx + (cw + 4.0) * 3.0, cy_chip, cw, "OSD", app.config.tools.keystroke_osd_enabled, pal);
        self.draw_preview_tag(r, bx + (cw + 4.0) * 4.0, cy_chip, cw, "WCAG", app.config.tools.loupe_wcag_enabled, pal);
        h + 12.0
    }

    fn render_profiles_preview(&self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, y: f32) -> f32 {
        let s = app.s();
        let id = s.id;
        let h = 72.0;
        r.draw_card_surface(px, y, pw, h, 13.0, pal, self.mouse_x, self.mouse_y, false);

        let left_w = (pw - 36.0) * 0.48;
        let lx = px + 12.0;
        let ly = y + 10.0;
        r.fill_rounded_rect(lx, ly, left_w, h - 20.0, 9.0, pal.surface);
        r.fill_circle(lx + 15.0, ly + 16.0, 4.0, pal.accent);
        r.draw_text(
            &format!("{} · {}", if id { "Profil" } else { "Profile" }, app.config.active_profile),
            lx + 24.0,
            ly + 7.0,
            left_w - 34.0,
            18.0,
            11.2,
            FontWeight::Bold,
            TextAlign::Left,
            false,
            pal.text_primary,
        );
        let summary = format!("{} · {}", app.config.notch_style.label(s), app.config.theme.label(s));
        r.draw_text(&summary, lx + 12.0, ly + 27.0, left_w - 24.0, 16.0, 9.5, FontWeight::Medium, TextAlign::Left, false, pal.text_secondary);

        let rx = lx + left_w + 12.0;
        let rw = pw - left_w - 36.0;
        r.fill_rounded_rect(rx, ly, rw, h - 20.0, 9.0, pal.surface);
        let now = LocalDateTime::now();
        let (pname, ptime, _) = app.prayer_times.next_prayer(now, id);
        let city_line = format!("{} · {:.0}°C", app.config.city.name, app.weather.temp_c);
        r.draw_text(&city_line, rx + 12.0, ly + 7.0, rw - 24.0, 18.0, 11.2, FontWeight::Bold, TextAlign::Left, false, pal.text_primary);
        let pr_line = format!("{pname} {ptime} · {}", app.config.prayer_method.label());
        r.draw_text(&pr_line, rx + 12.0, ly + 27.0, rw - 24.0, 16.0, 9.5, FontWeight::Medium, TextAlign::Left, false, pal.text_secondary);
        h + 12.0
    }

    fn render_shortcuts_preview(&self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, y: f32) -> f32 {
        let id = app.config.language == Language::Id;
        let h = 80.0;
        r.draw_card_surface(px, y, pw, h, 13.0, pal, self.mouse_x, self.mouse_y, false);

        // Top row: Live Boss-Key Privacy Mask preview pills
        let status_hdr = if app.privacy_masked {
            if id { "Mode Privasi AKTIF (Ctrl+Alt+H) — data disembunyikan" } else { "Privacy Mask ACTIVE (Ctrl+Alt+H) — data hidden" }
        } else if id {
            "Pratinjau Boss-Key (Ctrl+Alt+H) · item yang ikut disembunyikan:"
        } else {
            "Boss-Key Preview (Ctrl+Alt+H) · items masked when active:"
        };
        r.draw_text(status_hdr, px + 12.0, y + 7.0, pw - 24.0, 15.0, 9.4, FontWeight::SemiBold, TextAlign::Left, false, if app.privacy_masked { pal.warning } else { pal.text_secondary });

        let bw = pw - 24.0;
        let cw = (bw - 12.0) / 4.0;
        let items = [
            (if id { "Lirik" } else { "Lyrics" }, app.config.privacy.boss_mask_lyrics),
            ("Todo", app.config.privacy.boss_mask_todo),
            ("Clipboard", app.config.privacy.boss_mask_clipboard),
            (if id { "Catatan" } else { "Notes" }, app.config.privacy.boss_mask_notes),
        ];
        for (i, (nm, will_mask)) in items.iter().enumerate() {
            let txt = if app.privacy_masked && *will_mask { "••••••".to_string() } else { (*nm).to_string() };
            self.draw_preview_tag(r, px + 12.0 + i as f32 * (cw + 4.0), y + 26.0, cw, &txt, *will_mask && app.config.privacy.boss_key_enabled, pal);
        }

        // Bottom row: Performance Guard & System status chips
        let cy_chip = y + 49.0;
        self.draw_preview_tag(r, px + 12.0, cy_chip, cw, "Battery", app.config.privacy.auto_throttle_battery, pal);
        self.draw_preview_tag(r, px + 12.0 + (cw + 4.0), cy_chip, cw, "Fullscreen", app.config.privacy.auto_throttle_fullscreen, pal);
        self.draw_preview_tag(r, px + 12.0 + (cw + 4.0) * 2.0, cy_chip, cw, "FS Hide", app.config.fullscreen_auto_hide, pal);
        self.draw_preview_tag(r, px + 12.0 + (cw + 4.0) * 3.0, cy_chip, cw, "Autostart", app.config.start_with_windows, pal);
        h + 12.0
    }

    fn render_appearance(&mut self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, cy: &mut f32) {
        let s = app.s();
        *cy += self.render_preview_stage(r, app, pal, px, pw, *cy);

        self.draw_row_header(r, px, *cy, pw, s.set_notch_style(), s.set_notch_style_desc(), None, pal);
        *cy += 38.0;
        let gap = 6.0;
        let st_w = (pw - gap * 3.0) / 4.0;
        for (i, st) in NotchStyle::ALL.iter().enumerate() {
            let rect = RectF::new(
                px + (i % 4) as f32 * (st_w + gap),
                *cy + (i / 4) as f32 * 36.0,
                st_w,
                31.0,
            );
            self.draw_seg(r, rect, st.label(s), app.config.notch_style == *st, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetNotchStyle(*st), scrollable: true });
        }
        *cy += 78.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw, s.set_theme(), s.set_theme_desc(), None, pal);
        *cy += 38.0;
        let cols = 4usize;
        let tw = (pw - gap * 3.0) / cols as f32;
        for (i, m) in ThemeMode::ALL.iter().enumerate() {
            let rect = RectF::new(px + (i % cols) as f32 * (tw + gap), *cy + (i / cols) as f32 * 38.0, tw, 33.0);
            let active = app.config.theme == *m;
            let hov = self.content_clip.contains(self.mouse_x, self.mouse_y) && rect.contains(self.mouse_x, self.mouse_y);
            r.fill_rounded_rect(rect.x, rect.y, rect.w, rect.h, 9.0, if active { pal.surface_active } else if hov { pal.surface_hover } else { pal.surface });
            if active {
                r.stroke_rounded_rect(rect.x, rect.y, rect.w, rect.h, 9.0, 1.25, pal.accent);
            }
            let sp = Palette::for_theme(*m, app.config.accent, app.wallpaper_accent);
            r.fill_circle(rect.x + 12.0, rect.y + 16.5, 4.5, sp.bg_top);
            r.stroke_circle(rect.x + 12.0, rect.y + 16.5, 4.5, 1.0, sp.accent);
            r.draw_text(m.label(s), rect.x + 21.0, rect.y, rect.w - 25.0, rect.h, 10.4, if active { FontWeight::SemiBold } else { FontWeight::Medium }, TextAlign::Left, false, if active { pal.text_primary } else { pal.text_secondary });
            self.hits.push(SettingHit { rect, action: SettingAction::SetTheme(*m), scrollable: true });
        }
        *cy += 124.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(
            r, px, *cy, pw,
            if s.id { "Mode Latar Kaca & Refraksi Live" } else { "Glass Backdrop & Live Refraction" },
            if app.live_lensing_fallback {
                if s.id { "Fallback aktif: DRM/layar kosong, kembali ke Wallpaper Blur" } else { "Fallback active: DRM/blank frame, reverted to Wallpaper Blur" }
            } else if s.id {
                "Wallpaper Blur (ringan), Live Lens (pembiasan real-time), atau Solid"
            } else {
                "Wallpaper Blur (light), Live Lens (real-time lensing), or Solid"
            },
            Some(if app.config.appearance.backdrop_mode == BackdropMode::LiveRefraction { EffectTier::High } else { EffectTier::Zero }),
            pal,
        );
        *cy += 38.0;
        let bw3 = (pw - 12.0) / 3.0;
        for (i, bm) in BackdropMode::ALL.iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (bw3 + 6.0), *cy, bw3, 29.0);
            self.draw_seg(r, rect, bm.label(s.id), app.config.appearance.backdrop_mode == *bm, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetBackdropMode(*bm), scrollable: true });
        }
        *cy += 36.0;
        if app.config.appearance.backdrop_mode == BackdropMode::LiveRefraction {
            let fps_opts = [15u32, 30, 60];
            for (i, fps) in fps_opts.iter().enumerate() {
                let rect = RectF::new(px + i as f32 * (bw3 + 6.0), *cy, bw3, 26.0);
                self.draw_seg(r, rect, &format!("{fps} FPS"), app.config.appearance.refraction_fps == *fps, pal, true);
                self.hits.push(SettingHit { rect, action: SettingAction::SetRefractionFps(*fps), scrollable: true });
            }
            *cy += 34.0;
            self.draw_slider_row(r, px, *cy, pw, if s.id { "Kekuatan Refraksi" } else { "Refraction Strength" }, "", &format!("{}%", (app.config.appearance.refraction_strength * 100.0).round() as i32), SliderKey::RefractionStrength, Self::slider_frac(SliderKey::RefractionStrength, app), None, pal);
            *cy += 38.0;
            self.draw_slider_row(r, px, *cy, pw, if s.id { "Dispersi Kromatik" } else { "Chromatic Dispersion" }, "", &format!("{}%", (app.config.appearance.chromatic_dispersion * 100.0).round() as i32), SliderKey::ChromaticDispersion, Self::slider_frac(SliderKey::ChromaticDispersion, app), None, pal);
            *cy += 42.0;
        }

        self.sep(r, px, *cy, pw, pal);
        self.draw_slider_row(
            r, px, *cy, pw,
            if s.id { "Opasitas Kaca" } else { "Glass Opacity" },
            if s.id { "Kontrol ketebalan tint Liquid Glass di atas wallpaper" } else { "Adjust Liquid Glass tint opacity over wallpaper" },
            &format!("{}%", (app.config.appearance.glass_opacity * 100.0).round() as i32),
            SliderKey::GlassOpacity,
            Self::slider_frac(SliderKey::GlassOpacity, app),
            Some(EffectTier::Zero),
            pal,
        );
        *cy += 54.0;
        self.draw_slider_row(
            r, px, *cy, pw,
            if s.id { "Batas Minimum Opasitas (Aksesibilitas)" } else { "Minimum Glass Opacity (Accessibility)" },
            if s.id { "Menjamin keterbacaan teks di atas wallpaper kontras tinggi" } else { "Enforces legible contrast floor over busy wallpapers" },
            &format!("{}%", (app.config.appearance.glass_min_opacity * 100.0).round() as i32),
            SliderKey::GlassMinOpacity,
            Self::slider_frac(SliderKey::GlassMinOpacity, app),
            Some(EffectTier::Zero),
            pal,
        );
        *cy += 54.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, s.set_iridescent_rim(), s.set_iridescent_rim_desc(), app.config.iridescent_rim, SettingAction::ToggleIridescentRim, Some(EffectTier::Low), pal);
        *cy += 48.0;
        self.draw_switch_row(r, px, *cy, pw, if s.id { "Audio-Reactive Living Border" } else { "Audio-Reactive Living Border" }, if s.id { "Pendaran tepi berdenyut mengikuti energi musik WASAPI" } else { "Rim pulses dynamically to live WASAPI audio energy" }, app.config.appearance.audio_rim_enabled, SettingAction::ToggleAudioRim, Some(EffectTier::Low), pal);
        *cy += 46.0;
        self.draw_slider_row(r, px, *cy, pw, if s.id { "Intensitas Rim Audio" } else { "Audio Rim Intensity" }, "", &format!("{}%", (app.config.appearance.audio_rim_intensity * 100.0).round() as i32), SliderKey::AudioRimIntensity, Self::slider_frac(SliderKey::AudioRimIntensity, app), None, pal);
        *cy += 40.0;
        self.draw_switch_row(r, px, *cy, pw, if s.id { "Pendaran Rim saat Mic Aktif" } else { "Glow Rim While Mic Active" }, "", app.config.appearance.audio_rim_mic_glow, SettingAction::ToggleAudioRimMic, None, pal);
        *cy += 46.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if s.id { "Tint Waktu Otomatis (Circadian)" } else { "Circadian Sky Tint" }, if s.id { "Nuansa subuh/siang/senja/malam tipis mengikuti jam lokal" } else { "Subtle dawn/day/sunset/night tint following local clock" }, app.config.appearance.circadian_enabled, SettingAction::ToggleCircadian, Some(EffectTier::Zero), pal);
        *cy += 46.0;
        self.draw_slider_row(r, px, *cy, pw, if s.id { "Kekuatan Tint Waktu" } else { "Circadian Strength" }, "", &format!("{}%", (app.config.appearance.circadian_strength * 100.0).round() as i32), SliderKey::CircadianStrength, Self::slider_frac(SliderKey::CircadianStrength, app), None, pal);
        *cy += 40.0;
        self.draw_switch_row(r, px, *cy, pw, if s.id { "Efek Partikel Cuaca Mikro" } else { "Micro Weather Particles" }, if s.id { "Hujan, salju, atau kilat halus di kaca Notch saat cuaca buruk" } else { "Rain streaks, snow dots or soft lightning on glass" }, app.config.appearance.weather_fx_enabled, SettingAction::ToggleWeatherFx, Some(EffectTier::Low), pal);
        *cy += 46.0;
        self.draw_slider_row(r, px, *cy, pw, if s.id { "Kepadatan Cuaca" } else { "Weather Density" }, "", &format!("{}%", (app.config.appearance.weather_fx_density * 100.0).round() as i32), SliderKey::WeatherDensity, Self::slider_frac(SliderKey::WeatherDensity, app), None, pal);
        *cy += 38.0;
        let wbtn_w = (pw - 12.0) / 3.0;
        for (i, (lbl, code)) in [
            (if s.id { "Tes Hujan" } else { "Test Rain" }, "rain"),
            (if s.id { "Tes Salju" } else { "Test Snow" }, "snow"),
            (if s.id { "Tes Badai" } else { "Test Storm" }, "thunder"),
        ].iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (wbtn_w + 6.0), *cy, wbtn_w, 26.0);
            self.draw_seg(r, rect, lbl, false, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::PreviewWeather(code), scrollable: true });
        }
        *cy += 40.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if s.id { "Top-Edge Mini Ambilight" } else { "Top-Edge Mini Ambilight" }, if s.id { "Pita cahaya warna sampul album tipis di tepi atas layar" } else { "Whisper-thin album-matched glow along top monitor edge" }, app.config.appearance.ambilight_enabled, SettingAction::ToggleAmbilight, Some(EffectTier::Med), pal);
        *cy += 46.0;
        self.draw_switch_row(r, px, *cy, pw, if s.id { "Ambilight Hanya Saat Musik" } else { "Ambilight Music Only" }, "", app.config.appearance.ambilight_music_only, SettingAction::ToggleAmbilightMusicOnly, None, pal);
        *cy += 42.0;
        self.draw_slider_row(r, px, *cy, pw, if s.id { "Tinggi Pita Ambilight" } else { "Ambilight Height" }, "", &format!("{}px", app.config.appearance.ambilight_height.round() as i32), SliderKey::AmbilightHeight, Self::slider_frac(SliderKey::AmbilightHeight, app), None, pal);
        *cy += 38.0;
        self.draw_slider_row(r, px, *cy, pw, if s.id { "Opasitas Ambilight" } else { "Ambilight Opacity" }, "", &format!("{}%", (app.config.appearance.ambilight_opacity * 100.0).round() as i32), SliderKey::AmbilightOpacity, Self::slider_frac(SliderKey::AmbilightOpacity, app), None, pal);
        *cy += 48.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw, s.set_accent(), s.set_accent_desc(), None, pal);
        *cy += 38.0;
        for (i, ac) in AccentColor::ALL.iter().enumerate() {
            let cx = px + 16.0 + (i as f32) * 40.0;
            let ccy = *cy + 12.0;
            let col = ac.color(pal.is_light, app.wallpaper_accent);
            if app.config.accent == *ac {
                r.stroke_circle(cx, ccy, 15.0, 2.0, pal.text_primary);
            }
            r.fill_circle(cx, ccy, 11.5, col);
            if *ac == AccentColor::Auto {
                r.draw_text("A", cx - 8.0, ccy - 8.0, 16.0, 16.0, 10.5, FontWeight::Bold, TextAlign::Center, false, rgba(255, 255, 255, 0.98));
            }
            self.hits.push(SettingHit { rect: RectF::new(cx - 16.0, ccy - 16.0, 32.0, 32.0), action: SettingAction::SetAccent(*ac), scrollable: true });
        }
        *cy += 40.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw - 186.0, s.set_notch_size(), s.set_notch_size_desc(), None, pal);
        let sz_opts = [(NotchSize::Small, s.size_small()), (NotchSize::Medium, s.size_medium()), (NotchSize::Large, s.size_large())];
        let sx0 = px + pw - 178.0;
        for (i, (sz, lbl)) in sz_opts.iter().enumerate() {
            let rect = RectF::new(sx0 + (i as f32) * 60.0, *cy + 8.0, 56.0, 28.0);
            self.draw_seg(r, rect, lbl, app.config.notch_size == *sz, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetNotchSize(*sz), scrollable: true });
        }
        *cy += 52.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw, s.set_language(), s.set_language_desc(), None, pal);
        *cy += 38.0;
        let lw = (pw - 10.0) * 0.5;
        for (i, (lang, lbl)) in [(Language::Id, "Bahasa Indonesia"), (Language::En, "English")].iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (lw + 10.0), *cy, lw, 30.0);
            self.draw_seg(r, rect, lbl, app.config.language == *lang, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetLanguage(*lang), scrollable: true });
        }
        *cy += 42.0;
    }

    fn render_motion(&mut self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, cy: &mut f32) {
        let id = app.config.language == Language::Id;
        let s = app.s();
        *cy += self.render_motion_preview(r, app, pal, px, pw, *cy);
        // Quick Action Test Bar
        let test_btn = RectF::new(px + pw - 108.0, *cy + 6.0, 108.0, 28.0);
        self.draw_row_header(
            r, px, *cy, pw - 118.0,
            if id { "Uji Langsung Animasi & Efek" } else { "Live Motion & FX Tester" },
            if id { "Tembak ripple & partikel langsung di Notch aktif" } else { "Trigger ripple & particle burst directly on Notch" },
            None,
            pal,
        );
        self.draw_seg(r, test_btn, if id { "Tes Efek!" } else { "Test FX!" }, true, pal, true);
        self.hits.push(SettingHit { rect: test_btn, action: SettingAction::TestFx, scrollable: true });
        *cy += 48.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(
            r, px, *cy, pw,
            if id { "Kurangi Gerakan (Reduce Motion)" } else { "Reduce Motion (Accessibility)" },
            if id { "Matikan squash, specular sweep, ripple, dan partikel sekaligus" } else { "Globally disable squash, specular sweep, ripples & particles" },
            app.config.motion.reduce_motion,
            SettingAction::ToggleReduceMotion,
            Some(EffectTier::Zero),
            pal,
        );
        *cy += 52.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw, if id { "Preset Fisika Pegas (Spring)" } else { "Spring Physics Preset" }, if id { "Kecepatan & pantulan morphing saat buka/tutup Notch" } else { "Speed & bounce feel when morphing Notch" }, Some(EffectTier::Zero), pal);
        *cy += 38.0;
        let gap = 6.0;
        let sw = (pw - gap * 3.0) / 4.0;
        for (i, p) in SpringPreset::ALL.iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (sw + gap), *cy, sw, 30.0);
            self.draw_seg(r, rect, p.label(id), app.config.motion.spring_preset == *p, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetSpringPreset(*p), scrollable: true });
        }
        *cy += 44.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, s.set_split_island(), s.set_split_island_desc(), app.config.split_island, SettingAction::ToggleSplitIsland, Some(EffectTier::Low), pal);
        *cy += 50.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "True Gooey Metaball (GPU D2D)" } else { "True Gooey Metaball (GPU D2D)" }, if id { "Jembatan cairan Blur + Alpha Threshold antara dua pil (auto-fallback)" } else { "Liquid Blur + Alpha Threshold bridge between split pills (auto-fallback)" }, app.config.motion.gooey_enabled, SettingAction::ToggleGooey, Some(EffectTier::Med), pal);
        *cy += 46.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Kekuatan Gooey" } else { "Gooey Strength" }, "", &format!("{}%", (app.config.motion.gooey_strength * 100.0).round() as i32), SliderKey::GooeyStrength, Self::slider_frac(SliderKey::GooeyStrength, app), None, pal);
        *cy += 38.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Sebaran Blur Gooey" } else { "Gooey Spread" }, "", &format!("{:.0}px", app.config.motion.gooey_spread), SliderKey::GooeySpread, Self::slider_frac(SliderKey::GooeySpread, app), None, pal);
        *cy += 44.0;
        self.draw_switch_row(r, px, *cy, pw, s.set_adaptive_morph(), s.set_adaptive_morph_desc(), app.config.adaptive_morph, SettingAction::ToggleAdaptiveMorph, Some(EffectTier::Zero), pal);
        *cy += 50.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Seret Notch untuk Pindah Posisi" } else { "Magnetic Drag-to-Reposition" }, if id { "Seret kapsul tertutup ke kiri/tengah/kanan untuk snap magnetis" } else { "Drag collapsed pill horizontally to snap Left/Center/Right" }, app.config.motion.drag_to_move, SettingAction::ToggleDragToMove, Some(EffectTier::Zero), pal);
        *cy += 46.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Kunci Posisi Notch" } else { "Lock Notch Position" }, "", app.config.motion.lock_position, SettingAction::ToggleLockPosition, None, pal);
        *cy += 44.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Zoom Ikon Tab ala Dock" } else { "Dock-Style Tab Magnification" }, if id { "Ikon tab atas membesar halus mengikuti jarak kursor" } else { "Top bar tab icons scale smoothly near the cursor" }, app.config.motion.dock_magnify_enabled, SettingAction::ToggleDockMagnify, Some(EffectTier::Zero), pal);
        *cy += 46.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Skala Maksimum Dock" } else { "Dock Max Scale" }, "", &format!("{:.2}x", app.config.motion.dock_magnify_scale), SliderKey::DockScale, Self::slider_frac(SliderKey::DockScale, app), None, pal);
        *cy += 38.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Radius Pengaruh Dock" } else { "Dock Influence Radius" }, "", &format!("{:.0}px", app.config.motion.dock_magnify_radius), SliderKey::DockRadius, Self::slider_frac(SliderKey::DockRadius, app), None, pal);
        *cy += 46.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "Squash & Stretch" } else { "Velocity Squash & Stretch" }, if id { "Kapsul memipih/melar organik mengikuti kecepatan spring" } else { "Organic elasticity driven by live spring velocity" }, app.config.motion.squash_enabled, SettingAction::ToggleSquash, Some(EffectTier::Zero), pal);
        *cy += 48.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Intensitas Squash" } else { "Squash Intensity" }, if id { "Seberapa elastis deformasi saat expand/collapse" } else { "Strength of velocity stretch deformation" }, &format!("{}%", (app.config.motion.squash_intensity * 100.0).round() as i32), SliderKey::SquashIntensity, Self::slider_frac(SliderKey::SquashIntensity, app), None, pal);
        *cy += 52.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "Kilap Kaca Kursor" } else { "Cursor Specular Sheen" }, if id { "Pantulan cahaya kaca mengikuti gerakan mouse di atas Notch" } else { "Liquid Glass highlight tracking cursor over Notch" }, app.config.motion.specular_enabled, SettingAction::ToggleSpecular, Some(EffectTier::Low), pal);
        *cy += 48.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Kekuatan Kilap" } else { "Specular Strength" }, if id { "Kecerahan pantulan specular" } else { "Brightness of cursor specular sweep" }, &format!("{}%", (app.config.motion.specular_strength * 100.0).round() as i32), SliderKey::SpecularStrength, Self::slider_frac(SliderKey::SpecularStrength, app), None, pal);
        *cy += 52.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Micro-Parallax Isi Tab" } else { "Content Micro-Parallax" }, if id { "Pergeseran depth tipis pada isi kartu mengikuti kursor" } else { "Subtle depth shift on expanded tab contents" }, app.config.motion.parallax_enabled, SettingAction::ToggleParallax, Some(EffectTier::Low), pal);
        *cy += 48.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Kekuatan Parallax" } else { "Parallax Tilt" }, if id { "Jarak geser maksimum dalam piksel" } else { "Maximum cursor parallax shift" }, &format!("{}%", (app.config.motion.parallax_strength * 100.0).round() as i32), SliderKey::ParallaxStrength, Self::slider_frac(SliderKey::ParallaxStrength, app), None, pal);
        *cy += 52.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "Gelombang Ripple saat Klik" } else { "Shockwave Ripple on Click" }, if id { "Riak radial dari titik klik tombol di Notch" } else { "Expanding radial wave from button clicks" }, app.config.motion.ripple_on_click, SettingAction::ToggleRippleClick, Some(EffectTier::Low), pal);
        *cy += 48.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Gelombang Ripple saat Bass" } else { "Shockwave Ripple on Bass" }, if id { "Denyut ring halus otomatis mengikuti kick bass musik" } else { "Subtle ring wave on strong WASAPI bass kicks" }, app.config.motion.ripple_on_bass, SettingAction::ToggleRippleBass, Some(EffectTier::Low), pal);
        *cy += 48.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Opasitas Ripple" } else { "Ripple Opacity" }, "", &format!("{}%", (app.config.motion.ripple_opacity * 100.0).round() as i32), SliderKey::RippleOpacity, Self::slider_frac(SliderKey::RippleOpacity, app), None, pal);
        *cy += 42.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Radius Ripple" } else { "Ripple Radius" }, "", &format!("{}%", (app.config.motion.ripple_radius_pct * 100.0).round() as i32), SliderKey::RippleRadius, Self::slider_frac(SliderKey::RippleRadius, app), None, pal);
        *cy += 46.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "Ledakan Partikel / Konfeti" } else { "Milestone Particle Burst" }, if id { "Partikel vektor ringan tanpa aset untuk pencapaian harian" } else { "Zero-asset D2D particles on milestones" }, app.config.motion.particles_enabled, SettingAction::ToggleParticles, Some(EffectTier::Low), pal);
        *cy += 50.0;
        let evs = [
            ("Pomodoro", app.config.motion.particle_pomodoro, SettingAction::ToggleParticlePomodoro),
            ("Todo", app.config.motion.particle_todo, SettingAction::ToggleParticleTodo),
            (if id { "Minum" } else { "Water" }, app.config.motion.particle_water, SettingAction::ToggleParticleWater),
            ("Charger", app.config.motion.particle_charger, SettingAction::ToggleParticleCharger),
        ];
        let ew = (pw - 18.0) / 4.0;
        for (i, (lbl, on, act)) in evs.into_iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (ew + 6.0), *cy, ew, 28.0);
            self.draw_seg(r, rect, lbl, on, pal, true);
            self.hits.push(SettingHit { rect, action: act, scrollable: true });
        }
        *cy += 38.0;
        let dw = (pw - 12.0) / 3.0;
        for (i, d) in ParticleDensity::ALL.iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (dw + 6.0), *cy, dw, 28.0);
            self.draw_seg(r, rect, d.label(id), app.config.motion.particle_density == *d, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetParticleDensity(*d), scrollable: true });
        }
        *cy += 42.0;
    }

    fn render_media(&mut self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, cy: &mut f32) {
        let id = app.config.language == Language::Id;
        let s = app.s();
        // Live Skin Preview Card
        let prev_h = 104.0;
        r.draw_card_surface(px, *cy, pw, prev_h, 13.0, pal, self.mouse_x, self.mouse_y, false);
        let accent = app.album_accent.unwrap_or(pal.accent);
        match app.config.media.player_skin {
            PlayerSkin::Vinyl => r.draw_vinyl_disc(app.cached_art_bmp.as_ref(), px + 48.0, *cy + 39.0, 29.0, 35.0, accent),
            PlayerSkin::Cassette => r.draw_cassette_deck(px + 12.0, *cy + 14.0, 74.0, 50.0, 42.0, 0.42, 0.0, accent, pal.is_light),
            PlayerSkin::HoloCd => r.draw_holo_cd(app.cached_art_bmp.as_ref(), px + 48.0, *cy + 39.0, 29.0, 35.0, accent),
            PlayerSkin::Cover => {
                r.fill_rounded_rect(px + 18.0, *cy + 10.0, 58.0, 58.0, 10.0, pal.accent_soft);
                draw_icon(r, Icon::Music, px + 47.0, *cy + 39.0, 21.0, accent);
            }
        }
        let sample_bands = [0.35, 0.65, 0.92, 0.58, 0.80, 0.48, 0.72, 0.60, 0.86, 0.44, 0.52, 0.30];
        let vx = px + 104.0;
        let vw = pw - 122.0;
        match app.config.media.viz_expanded {
            VisualizerMode::Off => { r.draw_text(if id { "Visualizer dimatikan" } else { "Visualizer Off" }, vx, *cy + 20.0, vw, 28.0, 11.2, FontWeight::Medium, TextAlign::Center, false, pal.text_muted); }
            VisualizerMode::SoundJelly => r.draw_sound_jelly_viz(vx, *cy + 14.0, vw, 38.0, &sample_bands, accent),
            VisualizerMode::MirroredWave => r.draw_mirrored_wave_viz(vx, *cy + 14.0, vw, 38.0, &sample_bands, accent),
            VisualizerMode::AnalogVu => r.draw_analog_vu_viz(vx, *cy + 12.0, vw, 42.0, &sample_bands, accent, pal.is_light),
            VisualizerMode::RadialHalo => r.draw_radial_halo_viz(px + 48.0, *cy + 39.0, 31.0, 7.0, &sample_bands, accent),
            VisualizerMode::Bars => {
                let step = vw / 12.0;
                for (i, &b) in sample_bands.iter().enumerate() {
                    let bh = 5.0 + b * 32.0;
                    r.fill_rounded_rect(vx + i as f32 * step + 2.0, *cy + 52.0 - bh, step * 0.62, bh, 3.0, accent);
                }
            }
        }
        // Mini scrubber bar preview (Line vs Waveform)
        let sy_bar = *cy + 62.0;
        if app.config.media.scrubber_mode == ScrubberMode::Waveform {
            r.draw_waveform_scrubber(
                vx, sy_bar, vw, 14.0, 0.48, "xure-preview", 0.35, 0.0,
                app.config.media.scrubber_animated_peaks, accent, pal.border, None, None, pal,
            );
        } else {
            r.fill_rounded_rect(vx, sy_bar + 5.0, vw, 4.0, 2.0, pal.surface_hover);
            r.fill_rounded_rect(vx, sy_bar + 5.0, vw * 0.48, 4.0, 2.0, accent);
        }
        // Compact media mode tags
        let mcw = (pw - 36.0) / 4.0;
        self.draw_preview_tag(r, px + 12.0, *cy + prev_h - 22.0, mcw, app.config.media.player_skin.label(id), true, pal);
        self.draw_preview_tag(r, px + 12.0 + (mcw + 4.0), *cy + prev_h - 22.0, mcw, app.config.media.scrubber_mode.label(id), app.config.media.scrubber_mode == ScrubberMode::Waveform, pal);
        self.draw_preview_tag(r, px + 12.0 + (mcw + 4.0) * 2.0, *cy + prev_h - 22.0, mcw, "Word-Pop", app.config.media.word_pop_enabled, pal);
        self.draw_preview_tag(r, px + 12.0 + (mcw + 4.0) * 3.0, *cy + prev_h - 22.0, mcw, "Dual-Lang", app.config.media.dual_lang_lyrics, pal);
        *cy += prev_h + 14.0;

        self.draw_row_header(r, px, *cy, pw, if id { "Skin Pemutar Musik" } else { "Player Artwork Skin" }, if id { "Klik sampul di tab Media atau pilih langsung di sini" } else { "Click artwork in Media tab or pick here" }, Some(EffectTier::Zero), pal);
        *cy += 38.0;
        let sw = (pw - 18.0) / 4.0;
        for (i, sk) in PlayerSkin::ALL.iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (sw + 6.0), *cy, sw, 30.0);
            self.draw_seg(r, rect, sk.label(id), app.config.media.player_skin == *sk, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetPlayerSkin(*sk), scrollable: true });
        }
        *cy += 42.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Getaran Bass pada Kaset" } else { "Cassette Bass Shake" }, if id { "Getar tipis mengikuti energi low-end lagu" } else { "Subtle vibration synced to low-end energy" }, app.config.media.cassette_bass_shake, SettingAction::ToggleCassetteShake, Some(EffectTier::Zero), pal);
        *cy += 50.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw, if id { "Visualizer Kapsul Tertutup" } else { "Collapsed Visualizer" }, if id { "Mode spektrum di pil kecil saat musik berjalan" } else { "Mini spectrum style on collapsed pill" }, Some(EffectTier::Low), pal);
        *cy += 38.0;
        let cw = (pw - 18.0) / 4.0;
        for (i, v) in VisualizerMode::COLLAPSED_ALL.iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (cw + 6.0), *cy, cw, 28.0);
            self.draw_seg(r, rect, v.label(id), app.config.media.viz_collapsed == *v, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetVizCollapsed(*v), scrollable: true });
        }
        *cy += 40.0;

        self.draw_row_header(r, px, *cy, pw, if id { "Visualizer Tab Media" } else { "Expanded Media Visualizer" }, if id { "Pilih Bars, Sound Jelly, Radial Halo, Wave, atau Analog VU" } else { "Pick Bars, Sound Jelly, Radial Halo, Wave, or Analog VU" }, Some(EffectTier::Low), pal);
        *cy += 38.0;
        let ew = (pw - 12.0) / 3.0;
        for (i, v) in VisualizerMode::ALL.iter().enumerate() {
            let rect = RectF::new(px + (i % 3) as f32 * (ew + 6.0), *cy + (i / 3) as f32 * 33.0, ew, 28.0);
            self.draw_seg(r, rect, v.label(id), app.config.media.viz_expanded == *v, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetVizExpanded(*v), scrollable: true });
        }
        *cy += 76.0;

        self.draw_slider_row(r, px, *cy, pw, if id { "Sensitivitas Spektrum" } else { "Spectrum Sensitivity" }, "", &format!("{:.1}x", app.config.media.viz_sensitivity), SliderKey::VizSensitivity, Self::slider_frac(SliderKey::VizSensitivity, app), None, pal);
        *cy += 42.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Kehalusan (Smoothing)" } else { "Smoothing" }, "", &format!("{}%", (app.config.media.viz_smoothing * 100.0).round() as i32), SliderKey::VizSmoothing, Self::slider_frac(SliderKey::VizSmoothing, app), None, pal);
        *cy += 48.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw - 166.0, if id { "Scrubber Timeline" } else { "Progress Scrubber" }, if id { "Pilih garis datar atau gelombang waveform per lagu" } else { "Choose flat line or per-track waveform peaks" }, Some(EffectTier::Low), pal);
        for (i, sm) in [ScrubberMode::Line, ScrubberMode::Waveform].iter().enumerate() {
            let rect = RectF::new(px + pw - 158.0 + i as f32 * 80.0, *cy + 8.0, 76.0, 28.0);
            self.draw_seg(r, rect, sm.label(id), app.config.media.scrubber_mode == *sm, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetScrubberMode(*sm), scrollable: true });
        }
        *cy += 50.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Tooltip Waktu saat Hover" } else { "Hover Timestamp Tooltip" }, "", app.config.media.scrubber_hover_tip, SettingAction::ToggleScrubberHoverTip, None, pal);
        *cy += 44.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Animasi Puncak Waveform" } else { "Animated Waveform Peaks" }, "", app.config.media.scrubber_animated_peaks, SettingAction::ToggleScrubberAnimated, None, pal);
        *cy += 46.0;
        self.draw_switch_row(r, px, *cy, pw, s.set_auto_lyrics(), s.set_auto_lyrics_desc(), app.config.auto_lyrics, SettingAction::ToggleAutoLyrics, Some(EffectTier::Zero), pal);
        *cy += 48.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Kinetic Word-Pop Lirik" } else { "Kinetic Word-Pop Lyrics" }, if id { "Baris aktif membesar halus mengikuti energi vokal" } else { "Active lyric scales gently with vocal mid energy" }, app.config.media.word_pop_enabled, SettingAction::ToggleWordPop, Some(EffectTier::Zero), pal);
        *cy += 44.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Skala Word-Pop" } else { "Word-Pop Scale" }, "", &format!("{:.2}x", app.config.media.word_pop_scale), SliderKey::WordPopScale, Self::slider_frac(SliderKey::WordPopScale, app), None, pal);
        *cy += 38.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Depth Fade Baris Tetangga" } else { "Depth Fade Neighbor Lines" }, "", app.config.media.depth_lyrics_enabled, SettingAction::ToggleDepthLyrics, None, pal);
        *cy += 42.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Offset Global Lirik" } else { "Global Lyrics Offset" }, "", &format!("{:+}ms", app.config.media.global_lyrics_offset_ms), SliderKey::GlobalLyricsOffset, Self::slider_frac(SliderKey::GlobalLyricsOffset, app), None, pal);
        *cy += 44.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Terjemahan Dual-Bahasa (Online)" } else { "Dual-Language Sub-Line (Online)" }, if id { "1× request/lagu di-cache lokal (max 50 lagu)" } else { "1× batch request/track cached locally (max 50 tracks)" }, app.config.media.dual_lang_lyrics, SettingAction::ToggleDualLang, Some(EffectTier::Low), pal);
        *cy += 46.0;
        let langs = ["Indonesian", "English", "Japanese", "Korean", "Arabic", "Spanish"];
        let lw3 = (pw - 12.0) / 3.0;
        for (i, lg) in langs.iter().enumerate() {
            let rect = RectF::new(px + (i % 3) as f32 * (lw3 + 6.0), *cy + (i / 3) as f32 * 30.0, lw3, 25.0);
            self.draw_seg(r, rect, lg, app.config.media.dual_lang_target.eq_ignore_ascii_case(lg), pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetDualLangTarget(lg), scrollable: true });
        }
        *cy += 68.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw, if id { "Mixer Suara Fokus 8-Kanal (Offline)" } else { "8-Channel Offline Ambient Mixer" }, if id { "Campur hujan, brown, pink, ombak, api, angin, jangkrik & vinyl" } else { "Blend rain, brown, pink, ocean, fire, wind, crickets & vinyl" }, Some(EffectTier::Low), pal);
        *cy += 38.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Volume Master Ambient" } else { "Ambient Master Volume" }, "", &format!("{}%", (app.config.media.ambient_master * 100.0).round() as i32), SliderKey::AmbientMaster, Self::slider_frac(SliderKey::AmbientMaster, app), None, pal);
        *cy += 38.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Jeda Ambient saat Musik Main" } else { "Pause Ambient on Music" }, "", app.config.media.ambient_pause_on_media, SettingAction::ToggleAmbientPauseMedia, None, pal);
        *cy += 42.0;
        let names = if id { crate::system::ambient::AMBIENT_NAMES_ID } else { crate::system::ambient::AMBIENT_NAMES_EN };
        for (i, nm) in names.iter().enumerate() {
            let pct = (app.config.media.ambient_levels[i] * 100.0).round() as i32;
            self.draw_slider_row(r, px, *cy, pw, nm, "", &format!("{pct}%"), SliderKey::AmbientChannel(i), Self::slider_frac(SliderKey::AmbientChannel(i), app), None, pal);
            *cy += 34.0;
        }
        *cy += 10.0;
    }

    fn render_mascot(&mut self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, cy: &mut f32) {
        let s = app.s();
        let id = s.id;
        // Dedicated live Xure Bot stage
        let mh = 78.0;
        r.draw_card_surface(px, *cy, pw, mh, 13.0, pal, self.mouse_x, self.mouse_y, false);
        app.mascot.render_integrated(r, px + 68.0, *cy + mh * 0.5, 16.0, 0.85, pal, app.config.bot_color, app.config.bot_eye_style, None);
        let mx = px + 132.0;
        let mw = pw - 146.0;
        let lvl = app.data.mascot_level;
        let xp = app.data.mascot_xp;
        let xp_need = (lvl.max(1) * 100) as f32;
        let xp_frac = (xp as f32 / xp_need).clamp(0.0, 1.0);
        r.draw_text(
            &format!("Xure Bot · Lv {lvl} · {xp} XP"),
            mx,
            *cy + 12.0,
            mw,
            18.0,
            11.4,
            FontWeight::Bold,
            TextAlign::Left,
            false,
            pal.text_primary,
        );
        r.fill_rounded_rect(mx, *cy + 33.0, mw, 6.0, 3.0, pal.surface_hover);
        r.fill_rounded_rect(mx, *cy + 33.0, (mw * xp_frac).max(4.0), 6.0, 3.0, if app.config.mascot.xp_enabled { pal.accent } else { pal.text_muted });
        let bw = (mw - 12.0) / 4.0;
        self.draw_preview_tag(r, mx, *cy + 47.0, bw, if app.config.mascot.bongo_enabled { app.config.mascot.bongo_style.label(id) } else { "Bongo Off" }, app.config.mascot.bongo_enabled, pal);
        self.draw_preview_tag(r, mx + (bw + 4.0), *cy + 47.0, bw, app.config.mascot.hat_override.label(id), app.config.mascot.hat_override != MascotHat::Auto, pal);
        self.draw_preview_tag(r, mx + (bw + 4.0) * 2.0, *cy + 47.0, bw, "Drag-Feed", app.config.mascot.drag_feed_enabled, pal);
        self.draw_preview_tag(r, mx + (bw + 4.0) * 3.0, *cy + 47.0, bw, "App Mood", app.config.mascot.app_mood_enabled, pal);
        *cy += mh + 12.0;

        self.draw_switch_row(r, px, *cy, pw, s.set_idle_eyes(), s.set_idle_eyes_desc(), app.config.idle_eyes, SettingAction::ToggleIdleEyes, Some(EffectTier::Zero), pal);
        *cy += 52.0;
        self.draw_switch_row(r, px, *cy, pw, s.set_bot_accessories(), s.set_bot_accessories_desc(), app.config.bot_accessories, SettingAction::ToggleBotAccessories, Some(EffectTier::Zero), pal);
        *cy += 54.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw, s.set_bot_style(), s.set_bot_style_desc(), None, pal);
        *cy += 38.0;
        for (i, bc) in BotColor::ALL.iter().enumerate() {
            let cx = px + 16.0 + (i as f32) * 38.0;
            let ccy = *cy + 13.0;
            let (ctop, _, _) = bc.colors(pal.accent);
            if app.config.bot_color == *bc {
                r.stroke_circle(cx, ccy, 14.5, 2.0, pal.text_primary);
            }
            r.fill_circle(cx, ccy, 11.0, ctop);
            if *bc == BotColor::Auto {
                r.draw_text("A", cx - 8.0, ccy - 8.0, 16.0, 16.0, 10.0, FontWeight::Bold, TextAlign::Center, false, rgba(255, 255, 255, 0.98));
            }
            self.hits.push(SettingHit { rect: RectF::new(cx - 15.0, ccy - 15.0, 30.0, 30.0), action: SettingAction::SetBotColor(*bc), scrollable: true });
        }
        let eye_opts = [(BotEyeStyle::Pill, s.eye_pill()), (BotEyeStyle::Round, s.eye_round()), (BotEyeStyle::Visor, s.eye_visor())];
        let ex0 = px + pw - 172.0;
        for (i, (es, lbl)) in eye_opts.iter().enumerate() {
            let rect = RectF::new(ex0 + (i as f32) * 58.0, *cy, 54.0, 26.0);
            self.draw_seg(r, rect, lbl, app.config.bot_eye_style == *es, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetBotEyeStyle(*es), scrollable: true });
        }
        *cy += 52.0;

        self.sep(r, px, *cy, pw, pal);
        let lvl = app.data.mascot_level;
        let xp = app.data.mascot_xp;
        self.draw_switch_row(r, px, *cy, pw, if id { "Bongo Cat Keystroke Rhythm (Nol Keylog)" } else { "Bongo Cat Keystroke Rhythm (Zero Keylog)" }, if id { "Hanya hitung ritme ketukan tanpa merekam tombol karakter" } else { "Counts pulse rhythm only — never logs key characters" }, app.config.mascot.bongo_enabled, SettingAction::ToggleBongo, Some(EffectTier::Low), pal);
        *cy += 48.0;
        let bw3 = (pw - 12.0) / 3.0;
        for (i, bs) in BongoStyle::ALL.iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (bw3 + 6.0), *cy, bw3, 27.0);
            self.draw_seg(r, rect, bs.label(id), app.config.mascot.bongo_style == *bs, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetBongoStyle(*bs), scrollable: true });
        }
        *cy += 36.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Ambang Keringat WPM" } else { "WPM Sweat Threshold" }, "", &format!("{} WPM", app.config.mascot.wpm_sweat_threshold), SliderKey::BongoWpm, Self::slider_frac(SliderKey::BongoWpm, app), None, pal);
        *cy += 42.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, &format!("{} (Lv {lvl} · {xp} XP)", if id { "Sistem XP & Topi Evolusi" } else { "XP & Hat Evolution" }), if id { "Dapat XP dari Pomodoro, todo & minum air harian" } else { "Earn XP from Pomodoro, todos & hydration" }, app.config.mascot.xp_enabled, SettingAction::ToggleXpSystem, Some(EffectTier::Zero), pal);
        *cy += 48.0;
        let cols = 4usize;
        let hw = (pw - 18.0) / cols as f32;
        for (i, hat) in MascotHat::ALL.iter().enumerate() {
            let rect = RectF::new(px + (i % cols) as f32 * (hw + 6.0), *cy + (i / cols) as f32 * 31.0, hw, 26.0);
            let unlocked = lvl >= hat.unlock_level();
            let lbl = if unlocked { hat.label(id).to_string() } else { format!("{} L{}", hat.label(id), hat.unlock_level()) };
            self.draw_seg(r, rect, &lbl, app.config.mascot.hat_override == *hat, pal, true);
            if unlocked {
                self.hits.push(SettingHit { rect, action: SettingAction::SetMascotHat(*hat), scrollable: true });
            }
        }
        *cy += 68.0;
        let rx_btn = RectF::new(px, *cy, 128.0, 26.0);
        self.draw_seg(r, rx_btn, if id { "Reset XP" } else { "Reset XP" }, false, pal, true);
        self.hits.push(SettingHit { rect: rx_btn, action: SettingAction::ResetMascotXp, scrollable: true });
        *cy += 38.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "Drag-to-Feed Mulut Lapar" } else { "Drag-to-Feed Hungry Mouth" }, if id { "Maskot membuka mulut saat file diseret di atas Notch" } else { "Opens cute mouth while dragging files over Notch" }, app.config.mascot.drag_feed_enabled, SettingAction::ToggleDragFeed, Some(EffectTier::Zero), pal);
        *cy += 46.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Peek-a-Boo saat Idle" } else { "Idle Peek-a-Boo" }, "", app.config.mascot.peek_a_boo_enabled, SettingAction::TogglePeekABoo, None, pal);
        *cy += 44.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Mood Otomatis per Aplikasi Aktif" } else { "Context-Aware App Mood" }, if id { "Deteksi coding (VS Code/Terminal), call (Zoom/Discord) & malam" } else { "Reacts to coding, calls & late-night hours" }, app.config.mascot.app_mood_enabled, SettingAction::ToggleAppMood, Some(EffectTier::Low), pal);
        *cy += 46.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Jam Mulai Mode Tidur" } else { "Nightcap Start Hour" }, "", &format!("{:02}:00", app.config.mascot.sleep_hour_start), SliderKey::SleepHour, Self::slider_frac(SliderKey::SleepHour, app), None, pal);
        *cy += 46.0;
    }

    fn render_live(&mut self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, cy: &mut f32) {
        let id = app.config.language == Language::Id;
        *cy += self.render_live_preview(r, app, pal, px, pw, *cy);
        // 1. AI Coding Agent Status (local JSON watcher — zero network!)
        let sim_btn = RectF::new(px + pw - 108.0, *cy + 6.0, 108.0, 26.0);
        self.draw_row_header(r, px, *cy, pw - 118.0, if id { "AI Coding Agent Status (Lokal)" } else { "AI Coding Agent Status (Local)" }, if id { "Pantau agent-status.json di folder data (Claude/Cursor/Codex)" } else { "Watches local agent-status.json (zero network)" }, Some(EffectTier::Low), pal);
        self.draw_seg(r, sim_btn, if id { "Simulasi" } else { "Simulate" }, false, pal, true);
        self.hits.push(SettingHit { rect: sim_btn, action: SettingAction::SimulateAiApproval, scrollable: true });
        *cy += 44.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Aktifkan Watcher AI Agent" } else { "Enable AI Agent Watcher" }, "", app.config.live.ai_agent_enabled, SettingAction::ToggleAiAgent, None, pal);
        *cy += 42.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Auto-Expand saat Butuh Izin" } else { "Auto-Expand on Approval" }, "", app.config.live.ai_agent_auto_expand, SettingAction::ToggleAiAutoExpand, None, pal);
        *cy += 42.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Suara Notifikasi Approval" } else { "Approval Chime Sound" }, "", app.config.live.ai_agent_chime, SettingAction::ToggleAiChime, None, pal);
        *cy += 42.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Auto-Reset Timeout" } else { "Status Timeout" }, "", &format!("{}s", app.config.live.ai_agent_timeout_secs), SliderKey::AgentTimeout, Self::slider_frac(SliderKey::AgentTimeout, app), None, pal);
        *cy += 44.0;

        // 2. Hardware / USB Plug-in HUD
        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "HUD Colok/Lepas USB & Hardware" } else { "USB / Hardware Plug-in HUD" }, if id { "Tampilkan kapsul animasi via WM_DEVICECHANGE" } else { "Animated toast on USB/peripheral arrival or removal" }, app.config.live.usb_hud_enabled, SettingAction::ToggleUsbHud, Some(EffectTier::Zero), pal);
        *cy += 46.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Durasi HUD Perangkat" } else { "HUD Duration" }, "", &format!("{}s", app.config.live.usb_hud_duration_secs), SliderKey::UsbHudDuration, Self::slider_frac(SliderKey::UsbHudDuration, app), None, pal);
        *cy += 44.0;

        // 3. Notch Teleprompter
        self.sep(r, px, *cy, pw, pal);
        let tp_w = (pw - 6.0) * 0.5;
        self.draw_row_header(r, px, *cy, pw, if id { "Notch Teleprompter (Di Bawah Webcam)" } else { "Notch Teleprompter (Under Webcam)" }, if id { "Gulir skrip presentasi tepat di bawah kamera" } else { "Scroll presentation script directly under webcam" }, Some(EffectTier::Low), pal);
        *cy += 38.0;
        let t_tog = RectF::new(px, *cy, tp_w, 28.0);
        let t_file = RectF::new(px + tp_w + 6.0, *cy, tp_w, 28.0);
        self.draw_seg(r, t_tog, if app.teleprompter_open { if id { "Tutup Teleprompter" } else { "Close Teleprompter" } } else if id { "Buka Teleprompter" } else { "Open Teleprompter" }, app.teleprompter_open, pal, true);
        self.draw_seg(r, t_file, if id { "Edit teleprompter.txt" } else { "Edit teleprompter.txt" }, false, pal, true);
        self.hits.push(SettingHit { rect: t_tog, action: SettingAction::ToggleTeleprompterOpen, scrollable: true });
        self.hits.push(SettingHit { rect: t_file, action: SettingAction::OpenTeleprompterFile, scrollable: true });
        *cy += 38.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Notifikasi saat Kamera Aktif" } else { "Prompt When Camera Turns On" }, "", app.config.live.teleprompter_auto_on_cam, SettingAction::ToggleTeleprompterAutoCam, None, pal);
        *cy += 42.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Cermin Horizontal (Mirror)" } else { "Horizontal Mirror" }, "", app.config.live.teleprompter_mirror, SettingAction::ToggleTeleprompterMirror, None, pal);
        *cy += 42.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Ukuran Font Skrip" } else { "Script Font Size" }, "", &format!("{:.0}px", app.config.live.teleprompter_font_size), SliderKey::TeleprompterFont, Self::slider_frac(SliderKey::TeleprompterFont, app), None, pal);
        *cy += 38.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Kecepatan Gulir" } else { "Scroll Speed" }, "", &format!("{:.0} px/s", app.config.live.teleprompter_scroll_speed), SliderKey::TeleprompterSpeed, Self::slider_frac(SliderKey::TeleprompterSpeed, app), None, pal);
        *cy += 38.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Opasitas Teleprompter" } else { "Prompter Opacity" }, "", &format!("{}%", (app.config.live.teleprompter_opacity * 100.0).round() as i32), SliderKey::TeleprompterOpacity, Self::slider_frac(SliderKey::TeleprompterOpacity, app), None, pal);
        *cy += 44.0;

        // 4. Eye-Break 20-20-20 & Breathing Circle
        self.sep(r, px, *cy, pw, pal);
        let eb_btn = RectF::new(px + pw - 108.0, *cy + 6.0, 108.0, 26.0);
        self.draw_row_header(r, px, *cy, pw - 118.0, if id { "Istirahat Mata 20-20-20 & Napas" } else { "20-20-20 Eye-Break & Breathing" }, if id { "Lingkaran panduan napas lembut berkala" } else { "Periodic calming breathing-ring overlay" }, Some(EffectTier::Zero), pal);
        self.draw_seg(r, eb_btn, if id { "Uji Sekarang" } else { "Test Now" }, false, pal, true);
        self.hits.push(SettingHit { rect: eb_btn, action: SettingAction::TestEyeBreakNow, scrollable: true });
        *cy += 44.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Aktifkan Pengingat Eye-Break" } else { "Enable Eye-Break Timer" }, "", app.config.live.eye_break_enabled, SettingAction::ToggleEyeBreak, None, pal);
        *cy += 42.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Pola Napas 4-7-8 (Off = 4-4-4)" } else { "4-7-8 Breath Cadence (Off = 4-4-4)" }, "", app.config.live.eye_break_478, SettingAction::ToggleEyeBreak478, None, pal);
        *cy += 42.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Lewati saat Fullscreen Game/Film" } else { "Pause During Fullscreen" }, "", app.config.live.eye_break_skip_fullscreen, SettingAction::ToggleEyeBreakSkipFs, None, pal);
        *cy += 42.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Suara Lonceng Lembut" } else { "Soft Chime Sound" }, "", app.config.live.eye_break_chime, SettingAction::ToggleEyeBreakChime, None, pal);
        *cy += 42.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Interval Pengingat" } else { "Break Interval" }, "", &format!("{}m", app.config.live.eye_break_interval_min), SliderKey::EyeBreakInterval, Self::slider_frac(SliderKey::EyeBreakInterval, app), None, pal);
        *cy += 38.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Durasi Istirahat" } else { "Break Duration" }, "", &format!("{}s", app.config.live.eye_break_duration_secs), SliderKey::EyeBreakDuration, Self::slider_frac(SliderKey::EyeBreakDuration, app), None, pal);
        *cy += 46.0;

        self.sep(r, px, *cy, pw, pal);
        let nt_btn = RectF::new(px + pw - 108.0, *cy + 6.0, 108.0, 26.0);
        self.draw_row_header(
            r, px, *cy, pw - 118.0,
            if id { "Mirror Notifikasi Windows" } else { "Windows Notification Mirror" },
            app.notif_mirror.status_label(id),
            Some(EffectTier::Low),
            pal,
        );
        self.draw_seg(r, nt_btn, if id { "Tes Notif" } else { "Test Notif" }, false, pal, true);
        self.hits.push(SettingHit { rect: nt_btn, action: SettingAction::TestNotifSample, scrollable: true });
        *cy += 44.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Aktifkan Mirror Notifikasi" } else { "Enable Notification Mirror" }, "", app.config.live.notif_mirror_enabled, SettingAction::ToggleNotifMirror, None, pal);
        *cy += 42.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Sembunyikan Isi Pesan (Privasi)" } else { "Hide Message Body (Privacy)" }, "", app.config.live.notif_hide_body, SettingAction::ToggleNotifHideBody, None, pal);
        *cy += 42.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Durasi Notifikasi" } else { "Notification Duration" }, "", &format!("{}s", app.config.live.notif_duration_secs), SliderKey::NotifDuration, Self::slider_frac(SliderKey::NotifDuration, app), None, pal);
        *cy += 44.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_slider_row(r, px, *cy, pw, if id { "Maks. Baris Window Switcher (>win)" } else { "Window Switcher Max Items (>win)" }, "", &format!("{}", app.config.live.win_switcher_max_items), SliderKey::WinSwitcherMax, Self::slider_frac(SliderKey::WinSwitcherMax, app), Some(EffectTier::Zero), pal);
        *cy += 46.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "Pantau Progres Unduhan (Downloads)" } else { "Live Download Progress Watcher" }, if id { "Deteksi file .crdownload/.part/.tmp di folder Downloads" } else { "Tracks active .crdownload/.part/.tmp downloads" }, app.config.live.downloads_enabled, SettingAction::ToggleDownloads, Some(EffectTier::Low), pal);
        *cy += 46.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Ukuran Minimum Unduhan" } else { "Min Download Size" }, "", &format!("{} KB", app.config.live.downloads_min_kb), SliderKey::DownloadsMinKb, Self::slider_frac(SliderKey::DownloadsMinKb, app), None, pal);
        *cy += 46.0;
    }

    fn render_tools(&mut self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, cy: &mut f32) {
        let s = app.s();
        let id = s.id;
        *cy += self.render_tools_preview(r, app, pal, px, pw, *cy);
        self.draw_row_header(r, px, *cy, pw - 140.0, s.set_open_mode(), s.set_open_mode_desc(), None, pal);
        let m_hover = RectF::new(px + pw - 134.0, *cy + 6.0, 64.0, 28.0);
        let m_click = RectF::new(px + pw - 66.0, *cy + 6.0, 64.0, 28.0);
        self.draw_seg(r, m_hover, s.mode_hover(), app.config.open_mode == OpenMode::Hover, pal, true);
        self.draw_seg(r, m_click, s.mode_click(), app.config.open_mode == OpenMode::Click, pal, true);
        self.hits.push(SettingHit { rect: m_hover, action: SettingAction::SetOpenMode(OpenMode::Hover), scrollable: true });
        self.hits.push(SettingHit { rect: m_click, action: SettingAction::SetOpenMode(OpenMode::Click), scrollable: true });
        *cy += 54.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw - 186.0, s.set_notch_pos(), s.set_notch_pos_desc(), None, pal);
        let pos_opts = [(NotchPosition::Left, s.pos_left()), (NotchPosition::Center, s.pos_center()), (NotchPosition::Right, s.pos_right())];
        let px0 = px + pw - 178.0;
        for (i, (pos, lbl)) in pos_opts.iter().enumerate() {
            let rect = RectF::new(px0 + (i as f32) * 60.0, *cy + 8.0, 56.0, 28.0);
            self.draw_seg(r, rect, lbl, app.config.notch_position == *pos, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetNotchPosition(*pos), scrollable: true });
        }
        *cy += 54.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, s.set_auto_hide_strip(), s.set_auto_hide_strip_desc(), app.config.auto_hide_strip, SettingAction::ToggleAutoHideStrip, Some(EffectTier::Zero), pal);
        *cy += 54.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw, if id { "Tab Utama yang Tampil" } else { "Visible Primary Tabs" }, if id { "Minimal 1 tab harus tetap menyala" } else { "At least 1 tab must remain enabled" }, Some(EffectTier::Zero), pal);
        *cy += 38.0;
        let t_labels = [s.tab_media(), s.tab_widgets(), s.tab_focus(), s.tab_shelf(), s.tab_quick()];
        let tw = (pw - 24.0) / 5.0;
        for (i, lbl) in t_labels.iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (tw + 6.0), *cy, tw, 30.0);
            self.draw_seg(r, rect, lbl, app.config.tools.visible_tabs[i], pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::ToggleVisibleTab(i), scrollable: true });
        }
        *cy += 46.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw, if id { "Slot Kanan Kapsul Idle" } else { "Idle Collapsed Right Slot" }, if id { "Pilih informasi yang tampil saat tidak ada musik/timer" } else { "Pick data displayed when no media/timer is active" }, Some(EffectTier::Zero), pal);
        *cy += 38.0;
        let cols = 4usize;
        let sw = (pw - 18.0) / cols as f32;
        for (i, sl) in CollapsedSlot::ALL.iter().enumerate() {
            let rect = RectF::new(px + (i % cols) as f32 * (sw + 6.0), *cy + (i / cols) as f32 * 33.0, sw, 28.0);
            self.draw_seg(r, rect, sl.label(id), app.config.tools.collapsed_right == *sl, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetCollapsedRight(*sl), scrollable: true });
        }
        *cy += 80.0;

        self.sep(r, px, *cy, pw, pal);
        let mk_btn = RectF::new(px + pw - 96.0, *cy + 6.0, 96.0, 26.0);
        self.draw_row_header(r, px, *cy, pw - 106.0, if id { "Suara Keyboard Mekanikal (Offline)" } else { "Mechanical Keyboard Synth (Offline)" }, if id { "Synth waveOut ala Klack (nol aset WAV, nol keylog)" } else { "Klack-style waveOut synth (zero assets, zero keylog)" }, Some(EffectTier::Low), pal);
        self.draw_seg(r, mk_btn, if id { "Tes Klik" } else { "Test Click" }, false, pal, true);
        self.hits.push(SettingHit { rect: mk_btn, action: SettingAction::TestMechClick, scrollable: true });
        *cy += 44.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Aktifkan Suara Keyboard" } else { "Enable Mech Sound" }, "", app.config.tools.mech_sound_enabled, SettingAction::ToggleMechSound, None, pal);
        *cy += 44.0;
        let m_w = (pw - 18.0) / 4.0;
        for (i, mp) in MechProfile::ALL.iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (m_w + 6.0), *cy, m_w, 27.0);
            self.draw_seg(r, rect, mp.label(id), app.config.tools.mech_profile == *mp, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetMechProfile(*mp), scrollable: true });
        }
        *cy += 36.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Volume Switch" } else { "Switch Volume" }, "", &format!("{}%", (app.config.tools.mech_volume * 100.0).round() as i32), SliderKey::MechVolume, Self::slider_frac(SliderKey::MechVolume, app), None, pal);
        *cy += 38.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Variasi Pitch" } else { "Pitch Variance" }, "", &format!("{}%", (app.config.tools.mech_pitch_var * 100.0).round() as i32), SliderKey::MechPitchVar, Self::slider_frac(SliderKey::MechPitchVar, app), None, pal);
        *cy += 38.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Suara Lepas Tombol (Key-Up)" } else { "Key-Up Release Sound" }, "", app.config.tools.mech_key_up, SettingAction::ToggleMechKeyUp, None, pal);
        *cy += 48.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "Tombol SHA-256 Cepat di Rak File" } else { "Quick SHA-256 Button on File Shelf" }, if id { "Tombol # menyalin hash file 1-klik" } else { "# button copies file SHA-256 checksum in 1 click" }, app.config.tools.shelf_quick_hash, SettingAction::ToggleShelfQuickHash, Some(EffectTier::Zero), pal);
        *cy += 48.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Goyang Kursor untuk Buka Rak File" } else { "Shake Cursor to Summon Shelf" }, if id { "Goyangkan mouse cepat di layar untuk membuka tab Rak" } else { "Rapidly shake mouse anywhere to pop File Shelf" }, app.config.tools.shake_summon_enabled, SettingAction::ToggleShakeSummon, Some(EffectTier::Zero), pal);
        *cy += 46.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Sensitivitas Goyang Kursor" } else { "Shake Sensitivity" }, "", &format!("{}%", (app.config.tools.shake_sensitivity * 100.0).round() as i32), SliderKey::ShakeSensitivity, Self::slider_frac(SliderKey::ShakeSensitivity, app), None, pal);
        *cy += 46.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "Keystroke Presenter OSD (Opt-In)" } else { "Keystroke Presenter OSD (Opt-In)" }, if id { "Tampilkan shortcut yang ditekan untuk demo/rekam layar" } else { "Display live shortcuts for demos/recordings" }, app.config.tools.keystroke_osd_enabled, SettingAction::ToggleKeystrokeOsd, Some(EffectTier::Low), pal);
        *cy += 46.0;
        let half = (pw - 6.0) * 0.5;
        for (i, m) in [OsdMode::ShortcutsOnly, OsdMode::AllKeys].iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (half + 6.0), *cy, half, 26.0);
            self.draw_seg(r, rect, m.label(id), app.config.tools.keystroke_osd_mode == *m, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetOsdMode(*m), scrollable: true });
        }
        *cy += 33.0;
        for (i, p) in [OsdPosition::UnderNotch, OsdPosition::Bottom].iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (half + 6.0), *cy, half, 26.0);
            self.draw_seg(r, rect, p.label(id), app.config.tools.keystroke_osd_pos == *p, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetOsdPos(*p), scrollable: true });
        }
        *cy += 35.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Durasi Tampil OSD" } else { "OSD Linger Duration" }, "", &format!("{}ms", app.config.tools.keystroke_osd_linger_ms), SliderKey::OsdLinger, Self::slider_frac(SliderKey::OsdLinger, app), None, pal);
        *cy += 38.0;
        self.draw_slider_row(r, px, *cy, pw, if id { "Ukuran Font OSD" } else { "OSD Font Size" }, "", &format!("{:.0}px", app.config.tools.keystroke_osd_font), SliderKey::OsdFont, Self::slider_frac(SliderKey::OsdFont, app), None, pal);
        *cy += 44.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "Rasio Kontras WCAG & Harmoni di Loupe" } else { "WCAG Contrast & Harmonies in Loupe" }, "", app.config.tools.loupe_wcag_enabled, SettingAction::ToggleLoupeWcag, Some(EffectTier::Zero), pal);
        *cy += 42.0;
        for (i, h) in HarmonyMode::ALL.iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (m_w + 6.0), *cy, m_w, 26.0);
            self.draw_seg(r, rect, h.label(id), app.config.tools.loupe_harmony_mode == *h, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SetLoupeHarmony(*h), scrollable: true });
        }
        *cy += 38.0;
    }

    fn render_profiles(&mut self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, cy: &mut f32) {
        let s = app.s();
        let id = s.id;
        *cy += self.render_profiles_preview(r, app, pal, px, pw, *cy);
        self.draw_row_header(r, px, *cy, pw, if id { "Preset Profil Cepat" } else { "Built-In Profile Presets" }, if id { "Ganti suasana visual & performa dalam 1 klik (atau >profile)" } else { "Switch visual & perf balance in 1 click (or >profile)" }, None, pal);
        *cy += 38.0;
        let cols = 3usize;
        let pw_c = (pw - 12.0) / cols as f32;
        for (i, name) in BUILTIN_PROFILES.iter().enumerate() {
            let rect = RectF::new(px + (i % cols) as f32 * (pw_c + 6.0), *cy + (i / cols) as f32 * 34.0, pw_c, 29.0);
            let active = app.config.active_profile.eq_ignore_ascii_case(name);
            let label = match *name {
                "balanced" => if id { "Seimbang" } else { "Balanced" },
                "cinematic" => if id { "Sinematik" } else { "Cinematic" },
                "minimal" => "Minimal",
                "performance" => if id { "Hemat Daya" } else { "Performance" },
                "gaming" => "Gaming",
                "stream" => "Stream",
                other => other,
            };
            self.draw_seg(r, rect, label, active, pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::ApplyPreset((*name).to_string()), scrollable: true });
        }
        *cy += 78.0;

        // 2 quick custom profile slots
        self.draw_row_header(r, px, *cy, pw, if id { "Slot Profil Kustom" } else { "Custom Profile Slots" }, if id { "Simpan konfigurasi saat ini ke Slot 1 atau Slot 2" } else { "Snapshot current setup into Slot 1 or Slot 2" }, None, pal);
        *cy += 36.0;
        for (i, slot_name) in ["Custom-1", "Custom-2"].iter().enumerate() {
            let y0 = *cy + i as f32 * 34.0;
            let exists = app.config.profiles.iter().any(|p| p.name.eq_ignore_ascii_case(slot_name));
            let active = app.config.active_profile.eq_ignore_ascii_case(slot_name);
            let load_r = RectF::new(px, y0, pw - 146.0, 28.0);
            let save_r = RectF::new(px + pw - 140.0, y0, 74.0, 28.0);
            let del_r = RectF::new(px + pw - 60.0, y0, 60.0, 28.0);
            let lbl = if exists { format!("{slot_name} ({})", if id { "Tersimpan" } else { "Saved" }) } else { format!("{slot_name} ({})", if id { "Kosong" } else { "Empty" }) };
            self.draw_seg(r, load_r, &lbl, active, pal, true);
            self.draw_seg(r, save_r, if id { "Simpan" } else { "Save" }, false, pal, true);
            self.draw_seg(r, del_r, if id { "Hapus" } else { "Del" }, false, pal, true);
            if exists {
                self.hits.push(SettingHit { rect: load_r, action: SettingAction::ApplyPreset((*slot_name).to_string()), scrollable: true });
                self.hits.push(SettingHit { rect: del_r, action: SettingAction::DeleteCustomProfile((*slot_name).to_string()), scrollable: true });
            }
            self.hits.push(SettingHit { rect: save_r, action: SettingAction::SaveCustomSlot((*slot_name).to_string()), scrollable: true });
        }
        *cy += 78.0;

        // Export / Import / Open Data Dir
        let bw = (pw - 12.0) / 3.0;
        let ex_r = RectF::new(px, *cy, bw, 30.0);
        let im_r = RectF::new(px + bw + 6.0, *cy, bw, 30.0);
        let op_r = RectF::new(px + (bw + 6.0) * 2.0, *cy, bw, 30.0);
        self.draw_seg(r, ex_r, s.export_cfg_btn(), false, pal, true);
        self.draw_seg(r, im_r, s.import_cfg_btn(), false, pal, true);
        self.draw_seg(r, op_r, if id { "Folder Data" } else { "Data Folder" }, false, pal, true);
        self.hits.push(SettingHit { rect: ex_r, action: SettingAction::ExportJson, scrollable: true });
        self.hits.push(SettingHit { rect: im_r, action: SettingAction::ImportJson, scrollable: true });
        self.hits.push(SettingHit { rect: op_r, action: SettingAction::OpenDataDir, scrollable: true });
        *cy += 44.0;

        // City & Prayer (moved cleanly under Profiles & Location)
        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw - 134.0, s.set_city(), s.set_city_desc(), None, pal);
        let c_btn = RectF::new(px + pw - 126.0, *cy + 6.0, 126.0, 28.0);
        self.draw_seg(r, c_btn, &app.config.city.name, true, pal, true);
        self.hits.push(SettingHit { rect: c_btn, action: SettingAction::CycleCity, scrollable: true });
        *cy += 46.0;

        let cities = preset_cities();
        let c_cols = 3usize;
        let cw = (pw - 12.0) / c_cols as f32;
        for (idx, city) in cities.iter().enumerate() {
            let rect = RectF::new(px + (idx % c_cols) as f32 * (cw + 6.0), *cy + (idx / c_cols) as f32 * 31.0, cw, 26.0);
            self.draw_seg(r, rect, &city.name, city.name.eq_ignore_ascii_case(&app.config.city.name), pal, true);
            self.hits.push(SettingHit { rect, action: SettingAction::SelectCityIndex(idx), scrollable: true });
        }
        *cy += ((cities.len() + 2) / 3) as f32 * 31.0 + 14.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_row_header(r, px, *cy, pw - 134.0, s.set_prayer_method(), s.set_prayer_method_desc(), None, pal);
        let m_btn = RectF::new(px + pw - 126.0, *cy + 6.0, 126.0, 28.0);
        self.draw_seg(r, m_btn, app.config.prayer_method.label(), false, pal, true);
        self.hits.push(SettingHit { rect: m_btn, action: SettingAction::CyclePrayerMethod, scrollable: true });
        *cy += 56.0;
        self.draw_switch_row(r, px, *cy, pw, s.set_prayer_sound(), s.set_prayer_sound_desc(), app.config.prayer_sound, SettingAction::TogglePrayerSound, None, pal);
        *cy += 52.0;
    }

    fn render_shortcuts(&mut self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, cy: &mut f32) {
        let s = app.s();
        let id = s.id;
        *cy += self.render_shortcuts_preview(r, app, pal, px, pw, *cy);
        // Performance Guard & Boss-Key Privacy Mask
        self.draw_switch_row(r, px, *cy, pw, if id { "Auto-Throttle saat Battery Saver" } else { "Auto-Throttle on Battery Saver" }, if id { "Turunkan partikel & efek berat otomatis saat baterai hemat" } else { "Pause heavy particles & effects on Windows Battery Saver" }, app.config.privacy.auto_throttle_battery, SettingAction::ToggleThrottleBattery, Some(EffectTier::Zero), pal);
        *cy += 50.0;
        self.draw_switch_row(r, px, *cy, pw, if id { "Auto-Throttle saat Fullscreen" } else { "Auto-Throttle in Fullscreen" }, if id { "Hentikan efek dekoratif saat bermain game/nonton" } else { "Pause decorative FX when fullscreen app is active" }, app.config.privacy.auto_throttle_fullscreen, SettingAction::ToggleThrottleFullscreen, Some(EffectTier::Zero), pal);
        *cy += 52.0;

        self.sep(r, px, *cy, pw, pal);
        let test_p = RectF::new(px + pw - 112.0, *cy + 8.0, 112.0, 26.0);
        self.draw_row_header(r, px, *cy, pw - 122.0, if id { "Boss-Key Mode Privasi" } else { "Boss-Key Privacy Mask" }, if id { "Tekan Ctrl+Alt+H untuk menyembunyikan data saat share screen" } else { "Press Ctrl+Alt+H to mask sensitive data while sharing" }, None, pal);
        self.draw_seg(r, test_p, if app.privacy_masked { if id { "Matikan" } else { "Turn Off" } } else if id { "Tes Privasi" } else { "Test Mask" }, app.privacy_masked, pal, true);
        self.hits.push(SettingHit { rect: test_p, action: SettingAction::TestPrivacy, scrollable: true });
        *cy += 48.0;
        let masks = [
            (if id { "Lirik" } else { "Lyrics" }, app.config.privacy.boss_mask_lyrics, SettingAction::ToggleBossMaskLyrics),
            ("Todo", app.config.privacy.boss_mask_todo, SettingAction::ToggleBossMaskTodo),
            ("Clipboard", app.config.privacy.boss_mask_clipboard, SettingAction::ToggleBossMaskClipboard),
            (if id { "Catatan" } else { "Notes" }, app.config.privacy.boss_mask_notes, SettingAction::ToggleBossMaskNotes),
        ];
        let mw = (pw - 18.0) / 4.0;
        for (i, (lbl, on, act)) in masks.into_iter().enumerate() {
            let rect = RectF::new(px + i as f32 * (mw + 6.0), *cy, mw, 28.0);
            self.draw_seg(r, rect, lbl, on, pal, true);
            self.hits.push(SettingHit { rect, action: act, scrollable: true });
        }
        *cy += 42.0;

        self.sep(r, px, *cy, pw, pal);
        self.draw_switch_row(r, px, *cy, pw, if id { "Aktifkan Hotkey Boss-Key" } else { "Enable Boss-Key Hotkey" }, "", app.config.privacy.boss_key_enabled, SettingAction::ToggleBossKeyEnabled, None, pal);
        *cy += 44.0;
        self.draw_switch_row(r, px, *cy, pw, s.set_fullscreen_hide(), s.set_fullscreen_hide_desc(), app.config.fullscreen_auto_hide, SettingAction::ToggleFullscreenHide, None, pal);
        *cy += 50.0;
        self.draw_switch_row(r, px, *cy, pw, s.set_follow_monitor(), s.set_follow_monitor_desc(), app.config.follow_active_monitor, SettingAction::ToggleFollowMonitor, None, pal);
        *cy += 50.0;
        self.draw_switch_row(r, px, *cy, pw, s.set_autostart(), s.set_autostart_desc(), app.config.start_with_windows, SettingAction::ToggleAutostart, None, pal);
        *cy += 54.0;

        self.sep(r, px, *cy, pw, pal);
        r.draw_text(s.shortcuts_heading(), px, *cy, pw, 22.0, 12.5, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
        *cy += 26.0;
        let list: [(&str, &str); 6] = if id {
            [
                ("Buka / Tutup Notch", "Ctrl + Alt + N"),
                ("Pencarian Cepat / >profile / >privacy", "Ctrl + Alt + Space"),
                ("Smart OCR Offline", "Ctrl + Alt + O"),
                ("Tangkapan Layar (P = Tempel)", "Ctrl + Alt + S"),
                ("Color Picker Loupe", "Ctrl + Alt + C"),
                ("Boss-Key Mode Privasi", "Ctrl + Alt + H"),
            ]
        } else {
            [
                ("Toggle Notch", "Ctrl + Alt + N"),
                ("Quick Search / >profile / >privacy", "Ctrl + Alt + Space"),
                ("Smart Offline OCR", "Ctrl + Alt + O"),
                ("Screen Snip (P = Pin)", "Ctrl + Alt + S"),
                ("Color Picker Loupe", "Ctrl + Alt + C"),
                ("Boss-Key Privacy Mask", "Ctrl + Alt + H"),
            ]
        };
        for (name, keys) in list {
            r.fill_rounded_rect(px, *cy, pw, 29.0, 8.0, pal.surface);
            r.draw_text(name, px + 12.0, *cy, pw - 160.0, 29.0, 11.0, FontWeight::Medium, TextAlign::Left, false, pal.text_primary);
            r.draw_text(keys, px + pw - 148.0, *cy, 136.0, 29.0, 10.6, FontWeight::SemiBold, TextAlign::Right, false, pal.accent);
            *cy += 33.0;
        }
        r.draw_text(s.tips_heading(), px, *cy, pw, 20.0, 12.2, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
        r.draw_text(s.tips_body(), px, *cy + 22.0, pw, 54.0, 10.6, FontWeight::Regular, TextAlign::Left, true, pal.text_secondary);
        *cy += 82.0;
    }

    fn render_search_results(&mut self, r: &D2DRenderer, app: &NotchApp, pal: &Palette, px: f32, pw: f32, cy: &mut f32) {
        let q = self.search_query.trim().to_ascii_lowercase();
        let id = app.config.language == Language::Id;
        let catalog: &[(&str, &str, SettingsSection)] = &[
            ("tema theme glass opacity opasitas silhouette notch crt matte paper nothing stealth dot matrix refraction lens ambilight circadian weather hujan salju", "Tampilan / Appearance", SettingsSection::Appearance),
            ("accent warna aurora rim iridescent audio border ukuran size bahasa language", "Tampilan / Appearance", SettingsSection::Appearance),
            ("animasi motion gooey metaball squash stretch specular kilap parallax ripple gelombang partikel konfeti spring reduce drag dock zoom", "Animasi & Efek / Motion", SettingsSection::Motion),
            ("kaset cassette vinyl holo cd cover visualizer jelly halo wave vu scrubber waveform lirik lyrics translate terjemah ambient mixer api angin jangkrik", "Musik & Audio / Media", SettingsSection::Media),
            ("maskot bot mata eyes warna color aksesoris accessories bongo cat wpm xp level topi hat drag feed peek mood coding call malam nightcap", "Maskot Bot / Mascot", SettingsSection::Mascot),
            ("ai agent claude cursor codex approval usb hardware teleprompter prompter webcam eye break 20-20-20 napas breathing notif download switcher", "Live & OS", SettingsSection::Live),
            ("tab slot posisi position hover click auto hide strip mech keyboard klack thocky creamy typewriter sha256 hash shake goyang osd keystroke presenter wcag harmony loupe", "Alat & Layout / Tools", SettingsSection::Tools),
            ("profil profile preset export import json kota city sholat prayer", "Profil & Lokasi / Profiles", SettingsSection::Profiles),
            ("privasi privacy boss key hotkey shortcut battery saver fullscreen autostart", "Pintasan & Privasi / Shortcuts", SettingsSection::Shortcuts),
        ];

        let matches: Vec<(SettingsSection, &str)> = catalog
            .iter()
            .filter(|(kw, lbl, _)| kw.contains(&q) || lbl.to_ascii_lowercase().contains(&q))
            .map(|(_, lbl, sec)| (*sec, *lbl))
            .collect();

        if matches.is_empty() {
            r.draw_text(
                if id { "Tidak ada pengaturan cocok. Coba kata lain (mis. kaset, ripple, privasi)." } else { "No matching settings. Try another term (e.g. cassette, ripple, privacy)." },
                px, *cy + 20.0, pw, 40.0, 12.0, FontWeight::Regular, TextAlign::Center, true, pal.text_muted,
            );
            *cy += 70.0;
            return;
        }
        for (sec, desc) in matches {
            let row = RectF::new(px, *cy, pw, 44.0);
            let hov = self.content_clip.contains(self.mouse_x, self.mouse_y) && row.contains(self.mouse_x, self.mouse_y);
            r.fill_rounded_rect(row.x, row.y, row.w, row.h, 10.0, if hov { pal.surface_hover } else { pal.surface });
            r.fill_rounded_rect(row.x + 10.0, row.y + 10.0, 24.0, 24.0, 7.0, sec.badge_color());
            draw_icon(r, sec.icon(), row.x + 22.0, row.y + 22.0, 12.0, rgba(255, 255, 255, 0.98));
            r.draw_text(sec.label(app.s()), row.x + 42.0, row.y + 5.0, row.w - 110.0, 18.0, 12.2, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
            r.draw_text(desc, row.x + 42.0, row.y + 23.0, row.w - 110.0, 16.0, 10.4, FontWeight::Regular, TextAlign::Left, false, pal.text_muted);
            r.draw_text(if id { "Buka →" } else { "Open →" }, row.x + row.w - 66.0, row.y, 56.0, row.h, 10.8, FontWeight::SemiBold, TextAlign::Right, false, pal.accent);
            self.hits.push(SettingHit { rect: row, action: SettingAction::SelectSection(sec), scrollable: true });
            *cy += 50.0;
        }
    }

    fn sep(&self, r: &D2DRenderer, x: f32, y: f32, w: f32, pal: &Palette) {
        r.draw_line(x, r.snap(y - 6.0), x + w, r.snap(y - 6.0), 1.0, pal.border);
    }

    #[allow(dead_code)]
    fn draw_roadmap_note(&self, r: &D2DRenderer, x: f32, y: f32, w: f32, title: &str, body: &str, pal: &Palette) {
        r.fill_rounded_rect(x, y, w, 66.0, 11.0, pal.accent_soft);
        r.stroke_rounded_rect(x, y, w, 66.0, 11.0, 1.0, pal.accent);
        r.draw_text(title, x + 14.0, y + 8.0, w - 28.0, 18.0, 11.8, FontWeight::Bold, TextAlign::Left, false, pal.accent);
        r.draw_text(body, x + 14.0, y + 26.0, w - 28.0, 34.0, 10.4, FontWeight::Regular, TextAlign::Left, true, pal.text_primary);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_row_header(&self, r: &D2DRenderer, x: f32, y: f32, w: f32, title: &str, desc: &str, tier: Option<EffectTier>, pal: &Palette) {
        let badge_w = if tier.is_some() { 42.0 } else { 0.0 };
        r.draw_text(title, x, y, (w - badge_w).max(60.0), 19.0, 12.2, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
        if let Some(t) = tier {
            let bx = x + w - 38.0;
            let col = t.color();
            r.fill_rounded_rect(bx, y + 2.5, 36.0, 14.0, 4.5, windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: 0.18, ..col });
            r.draw_text(t.label(), bx, y + 2.5, 36.0, 14.0, 7.6, FontWeight::Bold, TextAlign::Center, false, col);
        }
        if !desc.is_empty() {
            r.draw_text(desc, x, y + 19.0, w, 24.0, 10.5, FontWeight::Regular, TextAlign::Left, true, pal.text_muted);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_slider_row(
        &mut self,
        r: &D2DRenderer,
        x: f32,
        y: f32,
        w: f32,
        title: &str,
        desc: &str,
        value_txt: &str,
        key: SliderKey,
        frac: f32,
        tier: Option<EffectTier>,
        pal: &Palette,
    ) {
        let slider_w = 176.0;
        let left_w = (w - slider_w - 60.0).max(120.0);
        self.draw_row_header(r, x, y, left_w, title, desc, tier, pal);
        let vx = x + w - 48.0;
        r.draw_text(value_txt, vx, y + 6.0, 48.0, 22.0, 10.8, FontWeight::SemiBold, TextAlign::Right, false, pal.accent);
        let tx = x + w - 54.0 - slider_w;
        let ty = y + 17.0;
        let hit_r = RectF::new(tx - 6.0, y + 4.0, slider_w + 12.0, 28.0);
        r.fill_rounded_rect(tx, ty - 2.5, slider_w, 5.0, 2.5, pal.surface_hover);
        let fill_w = (slider_w * frac.clamp(0.0, 1.0)).max(2.0);
        r.fill_rounded_rect(tx, ty - 2.5, fill_w, 5.0, 2.5, pal.accent);
        let thumb_x = tx + slider_w * frac.clamp(0.0, 1.0);
        r.fill_circle(thumb_x, ty, 6.5, pal.text_primary);
        r.stroke_circle(thumb_x, ty, 6.5, 1.2, pal.accent);
        self.hits.push(SettingHit { rect: hit_r, action: SettingAction::DragSlider(key, tx, slider_w), scrollable: true });
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_switch_row(
        &mut self,
        r: &D2DRenderer,
        x: f32,
        y: f32,
        w: f32,
        title: &str,
        desc: &str,
        on: bool,
        action: SettingAction,
        tier: Option<EffectTier>,
        pal: &Palette,
    ) {
        let hit_rect = RectF::new(x - 4.0, y - 3.0, w + 8.0, 44.0);
        let hovered = self.content_clip.contains(self.mouse_x, self.mouse_y) && hit_rect.contains(self.mouse_x, self.mouse_y);
        if hovered {
            r.fill_rounded_rect(hit_rect.x, hit_rect.y, hit_rect.w, hit_rect.h, 10.0, pal.surface_hover);
        }
        self.draw_row_header(r, x, y, w - 54.0, title, desc, tier, pal);
        let t = if on { if hovered { 0.94 } else { 1.0 } } else if hovered { 0.06 } else { 0.0 };
        r.draw_ios_switch_anim(x + w - 42.0, y + 9.0, t, pal);
        self.hits.push(SettingHit { rect: hit_rect, action, scrollable: true });
    }

    fn draw_seg(&self, r: &D2DRenderer, rect: RectF, label: &str, active: bool, pal: &Palette, scrollable: bool) {
        let hovered = (!scrollable || self.content_clip.contains(self.mouse_x, self.mouse_y)) && rect.contains(self.mouse_x, self.mouse_y);
        let bg = if active { pal.surface_active } else if hovered { pal.surface_hover } else { pal.surface };
        r.fill_rounded_rect(rect.x, rect.y, rect.w, rect.h, 8.5, bg);
        if active {
            r.stroke_rounded_rect(rect.x, rect.y, rect.w, rect.h, 8.5, 1.15, pal.accent);
        }
        r.draw_text(label, rect.x + 4.0, rect.y, rect.w - 8.0, rect.h, 10.8, if active { FontWeight::SemiBold } else { FontWeight::Medium }, TextAlign::Center, false, if active { pal.text_primary } else { pal.text_secondary });
    }
}
