pub mod mascot;
pub mod notch;
pub mod overlay;
pub mod settings;

use std::time::Instant;

use crate::i18n::Strings;
use crate::icons::Icon;
use crate::services::currency::ExchangeRates;
use crate::services::lyrics::LyricsTrack;
use crate::services::weather::WeatherData;
use crate::system::audio::RadioStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotchTab {
    Media,
    Widgets,
    Today,
    Shelf,
    Quick,
    Control,
}

impl NotchTab {
    /// 5 clean primary tabs across the top bar (Control Center is accessed via the sleek Sliders icon on the right).
    pub const PRIMARY: [NotchTab; 5] = [
        NotchTab::Media,
        NotchTab::Widgets,
        NotchTab::Today,
        NotchTab::Shelf,
        NotchTab::Quick,
    ];

    pub fn label(self, s: Strings) -> &'static str {
        match self {
            Self::Media => s.tab_media(),
            Self::Widgets => s.tab_widgets(),
            Self::Today => s.tab_focus(),
            Self::Shelf => s.tab_shelf(),
            Self::Quick => s.tab_quick(),
            Self::Control => s.tab_control(),
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Media => Icon::Music,
            Self::Widgets => Icon::Widgets,
            Self::Today => Icon::CheckCircle,
            Self::Shelf => Icon::Tray,
            Self::Quick => Icon::Sparkles,
            Self::Control => Icon::Sliders,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickMode {
    Search,
    Translate,
    Currency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomodoroPhase {
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone)]
pub struct PomodoroState {
    pub phase: PomodoroPhase,
    pub running: bool,
    pub total_secs: u32,
    pub remaining_secs: u32,
    pub last_tick: Instant,
}

impl PomodoroState {
    pub fn new(focus_min: u32) -> Self {
        let secs = focus_min.max(1) * 60;
        Self {
            phase: PomodoroPhase::Focus,
            running: false,
            total_secs: secs,
            remaining_secs: secs,
            last_tick: Instant::now(),
        }
    }

    pub fn switch_phase(&mut self, phase: PomodoroPhase, focus_m: u32, short_m: u32, long_m: u32) {
        self.phase = phase;
        self.running = false;
        let mins = match phase {
            PomodoroPhase::Focus => focus_m,
            PomodoroPhase::ShortBreak => short_m,
            PomodoroPhase::LongBreak => long_m,
        };
        self.total_secs = mins.max(1) * 60;
        self.remaining_secs = self.total_secs;
        self.last_tick = Instant::now();
    }

    pub fn tick(&mut self) -> Option<u32> {
        if !self.running {
            self.last_tick = Instant::now();
            return None;
        }
        let elapsed = self.last_tick.elapsed().as_secs() as u32;
        if elapsed == 0 {
            return None;
        }
        self.last_tick = Instant::now();
        if elapsed >= self.remaining_secs {
            self.remaining_secs = 0;
            self.running = false;
            if self.phase == PomodoroPhase::Focus {
                return Some((self.total_secs / 60).max(1));
            }
            return Some(0);
        }
        self.remaining_secs -= elapsed;
        None
    }

    pub fn progress(&self) -> f32 {
        if self.total_secs == 0 {
            return 0.0;
        }
        1.0 - (self.remaining_secs as f32 / self.total_secs as f32)
    }

    pub fn formatted(&self) -> String {
        format!("{:02}:{:02}", self.remaining_secs / 60, self.remaining_secs % 60)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Debug, Clone)]
pub enum HitAction {
    SelectTab(NotchTab),
    ToggleControlCenter,
    OpenSettingsWindow,
    TogglePin,
    MediaPrev,
    MediaPlayPause,
    MediaNext,
    MediaSeek(f32),
    MediaSeekMs(i64),
    ToggleFloatingLyrics,
    ToggleLyrics,
    LyricsOffsetAdjust(i64),
    LyricsOffsetReset,
    PlainLyricsScroll(i32),
    ToggleVinyl,
    CycleAmbientSound,
    ToggleWeatherHourly,
    ShelfConvertImage(usize),
    ShelfHashFile(usize),
    ShelfZipAll,
    ShowQrText(String),
    CloseQr,
    SpotlightRun(usize),
    ToggleCameraMirror,
    WidgetPage(usize),
    TodoToggle(u64),
    TodoDelete(u64),
    TodoFocusInput,
    NoteFocusInput,
    CalendarPrevMonth,
    CalendarNextMonth,
    CalendarSelectDay(u32),
    AddWaterGlass,
    PomodoroStartPause,
    PomodoroReset,
    PomodoroMode(PomodoroPhase),
    StartQuickTimer(u32),
    CancelQuickTimer,
    ShelfOpen(usize),
    ShelfReveal(usize),
    ShelfRemove(usize),
    ShelfDragStart(usize),
    ShelfClear,
    ClipCopy(usize),
    ClipPin(usize),
    ClipClear,
    QuickSetMode(QuickMode),
    QuickFocusInput,
    QuickSubmit,
    QuickCopyOutput,
    QuickClear,
    QuickCycleTranslateLang,
    QuickExample(String),
    CurrencySwap,
    CurrencyCycleFrom,
    CurrencyCycleTo,
    CurrencySetPreset(f64),
    CurrencyCopyResult,
    CurrencyClearInput,
    VolumeSlider,
    ToggleMute,
    CycleAudioOutput,
    ToggleAppMixer,
    AppSessionVolume { pid: u32, rect_x: f32, rect_w: f32 },
    BrightnessSlider,
    ToggleExtraDimmer,
    CyclePowerPlan,
    CopyHexSwatch(String),
    PinLastSnip,
    ToggleWifi,
    ToggleBluetooth,
    ActionLock,
    ActionSleep,
    LaunchOcr,
    LaunchSnip,
    LaunchColorPicker,
    ToggleKeepAwake,
    CycleTheme,
    NoteCopy,
    NoteClear,
    ToastCopy,
    ToastDismiss,
    PetMascot,
    AgentDecision(bool),
    SkipEyeBreak,
}

#[derive(Debug, Clone)]
pub struct HitZone {
    pub rect: RectF,
    pub action: HitAction,
}

pub enum BgResult {
    Lyrics(LyricsTrack),
    LyricsTranslated {
        track_key: String,
        lines: Vec<String>,
    },
    Weather(WeatherData),
    Rates(ExchangeRates),
    TranslateAnswer(Result<String, String>),
    Radios(RadioStatus),
    Brightness(u32),
    BtBatteries(Vec<(String, u8)>),
    AudioOutputs(Vec<crate::system::audio::AudioOutputDevice>),
    AppSessions(Vec<crate::system::audio::AppAudioSession>),
    AppsIndexed(Vec<crate::services::launcher::LaunchEntry>),
    OcrDone(Result<String, String>),
    SnipDone {
        res: Result<String, String>,
        pinned_bgra: Option<std::sync::Arc<(u32, u32, Vec<u8>)>>,
    },
    ColorPicked {
        formatted: String,
        hex: String,
        rgb: (u8, u8, u8),
    },
    ShelfOpDone {
        title: String,
        body: String,
        added_path: Option<String>,
        copy_text: Option<String>,
    },
}
