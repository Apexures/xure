use serde::{Deserialize, Serialize};
use windows::core::PCWSTR;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_VALUE_TYPE,
};

use crate::i18n::Strings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotchStyle {
    Notch,
    FloatingIsland,
    CyberHud,
    MinimalEdge,
    StealthHairline,
    DotMatrix,
    CassetteFrame,
}

impl Default for NotchStyle {
    fn default() -> Self {
        Self::Notch
    }
}

impl NotchStyle {
    pub const ALL: [NotchStyle; 7] = [
        NotchStyle::Notch,
        NotchStyle::FloatingIsland,
        NotchStyle::CyberHud,
        NotchStyle::MinimalEdge,
        NotchStyle::StealthHairline,
        NotchStyle::DotMatrix,
        NotchStyle::CassetteFrame,
    ];

    pub fn label(self, s: Strings) -> &'static str {
        match self {
            Self::Notch => s.style_notch(),
            Self::FloatingIsland => s.style_island(),
            Self::CyberHud => s.style_cyber(),
            Self::MinimalEdge => s.style_edge(),
            Self::StealthHairline => if s.id { "Garis Tipis" } else { "Stealth Line" },
            Self::DotMatrix => "Dot Matrix",
            Self::CassetteFrame => if s.id { "Bingkai Kaset" } else { "Cassette" },
        }
    }

    pub fn top_offset(self, is_strip: bool) -> f32 {
        if is_strip {
            return 0.0;
        }
        match self {
            Self::FloatingIsland | Self::CassetteFrame => 7.0,
            Self::Notch | Self::CyberHud | Self::MinimalEdge | Self::StealthHairline | Self::DotMatrix => 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    AutoSystem,
    FrostedGlass,
    OledBlack,
    LightGlass,
    MidnightNord,
    CatppuccinMocha,
    WarmTitanium,
    CyberNeon,
    CrtPhosphor,
    MattePaper,
    NothingMono,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::FrostedGlass
    }
}

/// Reads Windows `AppsUseLightTheme` registry DWORD (returns true when Windows is in Light mode).
pub fn is_windows_light_theme() -> bool {
    unsafe {
        let subkey: Vec<u16> =
            "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
                .encode_utf16()
                .collect();
        let val_name: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(subkey.as_ptr()), 0, KEY_READ, &mut hkey).is_err()
        {
            return false;
        }
        let mut data = 0u32;
        let mut len = std::mem::size_of::<u32>() as u32;
        let mut kind = REG_VALUE_TYPE::default();
        let ok = RegQueryValueExW(
            hkey,
            PCWSTR(val_name.as_ptr()),
            None,
            Some(&mut kind),
            Some(&mut data as *mut u32 as *mut u8),
            Some(&mut len),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        ok && data != 0
    }
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 11] = [
        ThemeMode::AutoSystem,
        ThemeMode::FrostedGlass,
        ThemeMode::OledBlack,
        ThemeMode::LightGlass,
        ThemeMode::MidnightNord,
        ThemeMode::CatppuccinMocha,
        ThemeMode::WarmTitanium,
        ThemeMode::CyberNeon,
        ThemeMode::CrtPhosphor,
        ThemeMode::MattePaper,
        ThemeMode::NothingMono,
    ];

    pub fn resolved(self) -> Self {
        match self {
            Self::AutoSystem => {
                if is_windows_light_theme() {
                    Self::LightGlass
                } else {
                    Self::FrostedGlass
                }
            }
            other => other,
        }
    }

    pub fn label(self, s: Strings) -> &'static str {
        match self {
            Self::AutoSystem => s.theme_auto(),
            Self::FrostedGlass => s.theme_liquid(),
            Self::OledBlack => s.theme_obsidian(),
            Self::LightGlass => s.theme_light(),
            Self::MidnightNord => "Nord Frost",
            Self::CatppuccinMocha => "Mocha",
            Self::WarmTitanium => "Titanium",
            Self::CyberNeon => "Cyber Neon",
            Self::CrtPhosphor => "CRT Green",
            Self::MattePaper => "Matte Paper",
            Self::NothingMono => "Nothing",
        }
    }

    pub fn uses_wallpaper_blur(self) -> bool {
        !matches!(self.resolved(), Self::OledBlack | Self::CrtPhosphor | Self::MattePaper | Self::NothingMono)
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

/// `#7` Glass backdrop rendering source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackdropMode {
    WallpaperBlur,
    LiveRefraction,
    Solid,
}

impl Default for BackdropMode {
    fn default() -> Self {
        Self::WallpaperBlur
    }
}

impl BackdropMode {
    pub const ALL: [BackdropMode; 3] = [
        BackdropMode::WallpaperBlur,
        BackdropMode::LiveRefraction,
        BackdropMode::Solid,
    ];

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::WallpaperBlur, true) => "Wallpaper",
            (Self::WallpaperBlur, false) => "Wallpaper",
            (Self::LiveRefraction, true) => "Refraksi Live",
            (Self::LiveRefraction, false) => "Live Lens",
            (Self::Solid, _) => "Solid",
        }
    }
}

/// `#10` Computes subtle circadian ambient tint color from local minutes since midnight.
pub fn circadian_tint_color(mins_since_midnight: i32, strength: f32) -> D2D1_COLOR_F {
    let s = strength.clamp(0.0, 1.0) * 0.24;
    match mins_since_midnight.rem_euclid(1440) {
        300..=510 => rgba(255, 186, 128, s),   // Dawn peach
        511..=990 => rgba(168, 218, 255, s * 0.55), // Crisp daylight
        991..=1140 => rgba(255, 134, 96, s),   // Sunset coral
        _ => rgba(64, 86, 198, s * 1.05),      // Midnight indigo
    }
}

/// Performance impact badge shown beside controls in Settings.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectTier {
    Zero,
    Low,
    Med,
    High,
}

impl EffectTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::Zero => "ZERO",
            Self::Low => "LOW",
            Self::Med => "MED",
            Self::High => "HIGH",
        }
    }

    pub fn color(self) -> D2D1_COLOR_F {
        match self {
            Self::Zero => rgba(130, 148, 174, 0.90),
            Self::Low => rgba(52, 209, 132, 0.96),
            Self::Med => rgba(255, 188, 52, 0.98),
            Self::High => rgba(255, 96, 118, 0.98),
        }
    }
}

/// Media player album artwork skin (`#13`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerSkin {
    Cover,
    Vinyl,
    Cassette,
    HoloCd,
}

impl Default for PlayerSkin {
    fn default() -> Self {
        Self::Vinyl
    }
}

impl PlayerSkin {
    pub const ALL: [PlayerSkin; 4] = [
        PlayerSkin::Cover,
        PlayerSkin::Vinyl,
        PlayerSkin::Cassette,
        PlayerSkin::HoloCd,
    ];

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Cover, _) => "Cover",
            (Self::Vinyl, _) => "Vinyl",
            (Self::Cassette, true) => "Kaset",
            (Self::Cassette, false) => "Cassette",
            (Self::HoloCd, _) => "Holo CD",
        }
    }

    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&v| v == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

/// Audio visualizer mode (`#14`), configurable separately for collapsed & expanded views.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VisualizerMode {
    Off,
    Bars,
    SoundJelly,
    RadialHalo,
    MirroredWave,
    AnalogVu,
}

impl Default for VisualizerMode {
    fn default() -> Self {
        Self::Bars
    }
}

impl VisualizerMode {
    pub const ALL: [VisualizerMode; 6] = [
        VisualizerMode::Off,
        VisualizerMode::Bars,
        VisualizerMode::SoundJelly,
        VisualizerMode::RadialHalo,
        VisualizerMode::MirroredWave,
        VisualizerMode::AnalogVu,
    ];

    pub const COLLAPSED_ALL: [VisualizerMode; 4] = [
        VisualizerMode::Off,
        VisualizerMode::Bars,
        VisualizerMode::SoundJelly,
        VisualizerMode::MirroredWave,
    ];

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Off, true) => "Mati",
            (Self::Off, false) => "Off",
            (Self::Bars, _) => "Bars",
            (Self::SoundJelly, _) => "Jelly",
            (Self::RadialHalo, _) => "Halo",
            (Self::MirroredWave, true) => "Gelombang",
            (Self::MirroredWave, false) => "Wave",
            (Self::AnalogVu, _) => "VU",
        }
    }
}

/// Timeline progress bar mode (`#15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScrubberMode {
    Line,
    Waveform,
}

impl Default for ScrubberMode {
    fn default() -> Self {
        Self::Waveform
    }
}

impl ScrubberMode {
    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Line, true) => "Garis",
            (Self::Line, false) => "Line",
            (Self::Waveform, _) => "Waveform",
        }
    }
}

/// Particle burst density (`#5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParticleDensity {
    Low,
    Medium,
    High,
}

impl Default for ParticleDensity {
    fn default() -> Self {
        Self::Medium
    }
}

impl ParticleDensity {
    pub const ALL: [ParticleDensity; 3] = [
        ParticleDensity::Low,
        ParticleDensity::Medium,
        ParticleDensity::High,
    ];

    pub fn count(self) -> usize {
        match self {
            Self::Low => 10,
            Self::Medium => 20,
            Self::High => 34,
        }
    }

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Low, true) => "Ringan",
            (Self::Low, false) => "Low",
            (Self::Medium, true) => "Sedang",
            (Self::Medium, false) => "Med",
            (Self::High, true) => "Ramai",
            (Self::High, false) => "High",
        }
    }
}

/// Customizable widget slot on the idle collapsed notch (`#33`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CollapsedSlot {
    Empty,
    Mascot,
    Clock,
    Weather,
    Battery,
    CpuRam,
    Prayer,
}

impl Default for CollapsedSlot {
    fn default() -> Self {
        Self::Clock
    }
}

impl CollapsedSlot {
    pub const ALL: [CollapsedSlot; 7] = [
        CollapsedSlot::Empty,
        CollapsedSlot::Mascot,
        CollapsedSlot::Clock,
        CollapsedSlot::Weather,
        CollapsedSlot::Battery,
        CollapsedSlot::CpuRam,
        CollapsedSlot::Prayer,
    ];

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Empty, true) => "Kosong",
            (Self::Empty, false) => "Empty",
            (Self::Mascot, _) => "Bot",
            (Self::Clock, true) => "Jam",
            (Self::Clock, false) => "Clock",
            (Self::Weather, true) => "Cuaca",
            (Self::Weather, false) => "Weather",
            (Self::Battery, true) => "Baterai",
            (Self::Battery, false) => "Battery",
            (Self::CpuRam, _) => "CPU",
            (Self::Prayer, true) => "Sholat",
            (Self::Prayer, false) => "Prayer",
        }
    }
}

/// `#18` Bongo Cat typing animation style (zero keylogging — pulse count only!).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BongoStyle {
    Paws,
    Drums,
    Sparks,
}

impl Default for BongoStyle {
    fn default() -> Self {
        Self::Paws
    }
}

impl BongoStyle {
    pub const ALL: [BongoStyle; 3] = [BongoStyle::Paws, BongoStyle::Drums, BongoStyle::Sparks];

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Paws, true) => "Cakar",
            (Self::Paws, false) => "Paws",
            (Self::Drums, _) => "Drums",
            (Self::Sparks, true) => "Kilat",
            (Self::Sparks, false) => "Sparks",
        }
    }
}

/// `#19` Tamagotchi evolution cosmetic hat/accessory override.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MascotHat {
    Auto,
    None,
    CoderGlasses,
    GamingHeadset,
    Wizard,
    Nightcap,
    Raincoat,
}

impl Default for MascotHat {
    fn default() -> Self {
        Self::Auto
    }
}

impl MascotHat {
    pub const ALL: [MascotHat; 7] = [
        MascotHat::Auto,
        MascotHat::None,
        MascotHat::CoderGlasses,
        MascotHat::GamingHeadset,
        MascotHat::Wizard,
        MascotHat::Nightcap,
        MascotHat::Raincoat,
    ];

    pub fn unlock_level(self) -> u32 {
        match self {
            Self::Auto | Self::None | Self::CoderGlasses | Self::Raincoat => 1,
            Self::GamingHeadset => 2,
            Self::Wizard => 3,
            Self::Nightcap => 4,
        }
    }

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Auto, _) => "Auto",
            (Self::None, true) => "Tidak",
            (Self::None, false) => "None",
            (Self::CoderGlasses, _) => "Coder",
            (Self::GamingHeadset, _) => "Headset",
            (Self::Wizard, _) => "Wizard",
            (Self::Nightcap, true) => "Tidur",
            (Self::Nightcap, false) => "Night",
            (Self::Raincoat, true) => "Hujan",
            (Self::Raincoat, false) => "Rain",
        }
    }
}

/// `#29` Offline mechanical keyboard switch sound profile (zero WAV assets).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MechProfile {
    Thocky,
    Creamy,
    Typewriter,
    Soft,
}

impl Default for MechProfile {
    fn default() -> Self {
        Self::Thocky
    }
}

impl MechProfile {
    pub const ALL: [MechProfile; 4] = [
        MechProfile::Thocky,
        MechProfile::Creamy,
        MechProfile::Typewriter,
        MechProfile::Soft,
    ];

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Thocky, _) => "Thocky",
            (Self::Creamy, _) => "Creamy",
            (Self::Typewriter, _) => "Typewriter",
            (Self::Soft, true) => "Lembut",
            (Self::Soft, false) => "Soft",
        }
    }
}

/// `#31` Keystroke Presenter OSD filter mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdMode {
    ShortcutsOnly,
    AllKeys,
}

impl Default for OsdMode {
    fn default() -> Self {
        Self::ShortcutsOnly
    }
}

impl OsdMode {
    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::ShortcutsOnly, true) => "Shortcut",
            (Self::ShortcutsOnly, false) => "Shortcuts",
            (Self::AllKeys, true) => "Semua",
            (Self::AllKeys, false) => "All Keys",
        }
    }
}

/// `#31` Keystroke Presenter OSD screen position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdPosition {
    UnderNotch,
    Bottom,
}

impl Default for OsdPosition {
    fn default() -> Self {
        Self::UnderNotch
    }
}

impl OsdPosition {
    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::UnderNotch, true) => "Bawah Notch",
            (Self::UnderNotch, false) => "Under Notch",
            (Self::Bottom, true) => "Bawah Layar",
            (Self::Bottom, false) => "Bottom",
        }
    }
}

/// `#32` Color Loupe palette harmony mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HarmonyMode {
    Off,
    Complementary,
    Analogous,
    Triadic,
}

impl Default for HarmonyMode {
    fn default() -> Self {
        Self::Complementary
    }
}

impl HarmonyMode {
    pub const ALL: [HarmonyMode; 4] = [
        HarmonyMode::Off,
        HarmonyMode::Complementary,
        HarmonyMode::Analogous,
        HarmonyMode::Triadic,
    ];

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Off, true) => "Mati",
            (Self::Off, false) => "Off",
            (Self::Complementary, _) => "Comp",
            (Self::Analogous, _) => "Analog",
            (Self::Triadic, _) => "Triad",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_light: bool,
    pub bg_top: D2D1_COLOR_F,
    pub bg_bottom: D2D1_COLOR_F,
    /// Tint applied OVER the blurred desktop wallpaper for Liquid/Crystal Glass.
    pub glass_tint_top: D2D1_COLOR_F,
    pub glass_tint_bottom: D2D1_COLOR_F,
    pub surface: D2D1_COLOR_F,
    pub surface_hover: D2D1_COLOR_F,
    pub surface_active: D2D1_COLOR_F,
    pub input_bg: D2D1_COLOR_F,
    pub border: D2D1_COLOR_F,
    pub rim_top: D2D1_COLOR_F,
    pub shadow: D2D1_COLOR_F,
    pub text_primary: D2D1_COLOR_F,
    pub text_secondary: D2D1_COLOR_F,
    pub text_muted: D2D1_COLOR_F,
    pub accent: D2D1_COLOR_F,
    pub accent_soft: D2D1_COLOR_F,
    pub success: D2D1_COLOR_F,
    pub warning: D2D1_COLOR_F,
    pub danger: D2D1_COLOR_F,
    pub water: D2D1_COLOR_F,
    pub prayer: D2D1_COLOR_F,
    pub switch_on: D2D1_COLOR_F,
    pub switch_off: D2D1_COLOR_F,
}

pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (r as f32) / 255.0,
        g: (g as f32) / 255.0,
        b: (b as f32) / 255.0,
        a,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccentColor {
    Auto,
    Blue,
    Emerald,
    Purple,
    Amber,
    Rose,
}

impl Default for AccentColor {
    fn default() -> Self {
        Self::Blue
    }
}

impl AccentColor {
    pub const ALL: [AccentColor; 6] = [
        AccentColor::Auto,
        AccentColor::Blue,
        AccentColor::Emerald,
        AccentColor::Purple,
        AccentColor::Amber,
        AccentColor::Rose,
    ];

    pub fn color(self, light: bool, wallpaper_accent: Option<D2D1_COLOR_F>) -> D2D1_COLOR_F {
        match (self, light) {
            (Self::Auto, false) => wallpaper_accent.unwrap_or(rgba(64, 156, 255, 1.0)),
            (Self::Auto, true) => wallpaper_accent
                .map(|c| D2D1_COLOR_F {
                    r: (c.r * 0.72).clamp(0.08, 0.78),
                    g: (c.g * 0.72).clamp(0.08, 0.78),
                    b: (c.b * 0.72).clamp(0.08, 0.85),
                    a: 1.0,
                })
                .unwrap_or(rgba(0, 122, 255, 1.0)),
            (Self::Blue, false) => rgba(64, 156, 255, 1.0),
            (Self::Blue, true) => rgba(0, 122, 255, 1.0),
            (Self::Emerald, false) => rgba(52, 224, 148, 1.0),
            (Self::Emerald, true) => rgba(16, 168, 104, 1.0),
            (Self::Purple, false) => rgba(175, 118, 255, 1.0),
            (Self::Purple, true) => rgba(124, 58, 237, 1.0),
            (Self::Amber, false) => rgba(255, 179, 36, 1.0),
            (Self::Amber, true) => rgba(217, 119, 6, 1.0),
            (Self::Rose, false) => rgba(255, 100, 138, 1.0),
            (Self::Rose, true) => rgba(225, 29, 72, 1.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BotColor {
    Emerald,
    Violet,
    Cyan,
    Amber,
    Sakura,
    Auto,
}

impl Default for BotColor {
    fn default() -> Self {
        Self::Emerald
    }
}

impl BotColor {
    pub const ALL: [BotColor; 6] = [
        BotColor::Emerald,
        BotColor::Violet,
        BotColor::Cyan,
        BotColor::Amber,
        BotColor::Sakura,
        BotColor::Auto,
    ];

    pub fn colors(self, pal_accent: D2D1_COLOR_F) -> (D2D1_COLOR_F, D2D1_COLOR_F, D2D1_COLOR_F) {
        match self {
            Self::Emerald => (rgba(72, 236, 158, 1.0), rgba(24, 142, 92, 1.0), rgba(58, 226, 146, 1.0)),
            Self::Violet => (rgba(148, 122, 255, 1.0), rgba(74, 48, 206, 1.0), rgba(132, 100, 255, 1.0)),
            Self::Cyan => (rgba(64, 222, 255, 1.0), rgba(16, 128, 198, 1.0), rgba(52, 205, 250, 1.0)),
            Self::Amber => (rgba(255, 204, 72, 1.0), rgba(210, 116, 18, 1.0), rgba(255, 182, 42, 1.0)),
            Self::Sakura => (rgba(255, 134, 178, 1.0), rgba(206, 54, 114, 1.0), rgba(255, 112, 162, 1.0)),
            Self::Auto => (
                D2D1_COLOR_F {
                    r: (pal_accent.r * 1.16).min(1.0),
                    g: (pal_accent.g * 1.16).min(1.0),
                    b: (pal_accent.b * 1.16).min(1.0),
                    a: 1.0,
                },
                D2D1_COLOR_F {
                    r: pal_accent.r * 0.56,
                    g: pal_accent.g * 0.56,
                    b: pal_accent.b * 0.56,
                    a: 1.0,
                },
                pal_accent,
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BotEyeStyle {
    Pill,
    Round,
    Visor,
}

impl Default for BotEyeStyle {
    fn default() -> Self {
        Self::Pill
    }
}

impl Palette {
    pub fn for_theme(
        mode: ThemeMode,
        accent_choice: AccentColor,
        wallpaper_accent: Option<D2D1_COLOR_F>,
    ) -> Self {
        let mode = mode.resolved();
        let is_light = matches!(mode, ThemeMode::LightGlass | ThemeMode::MattePaper);
        let ac = match (mode, accent_choice) {
            (ThemeMode::CyberNeon, AccentColor::Auto) => rgba(0, 240, 255, 1.0),
            (ThemeMode::CatppuccinMocha, AccentColor::Auto) => rgba(203, 166, 247, 1.0),
            (ThemeMode::MidnightNord, AccentColor::Auto) => rgba(136, 192, 208, 1.0),
            (ThemeMode::WarmTitanium, AccentColor::Auto) => rgba(235, 178, 108, 1.0),
            (ThemeMode::CrtPhosphor, AccentColor::Auto) => rgba(74, 255, 128, 1.0),
            (ThemeMode::MattePaper, AccentColor::Auto) => rgba(217, 119, 6, 1.0),
            (ThemeMode::NothingMono, AccentColor::Auto) => rgba(255, 59, 48, 1.0),
            _ => accent_choice.color(is_light, wallpaper_accent),
        };
        let ac_soft = D2D1_COLOR_F { a: if is_light { 0.15 } else { 0.22 }, ..ac };
        let ac_active = D2D1_COLOR_F { a: if is_light { 0.18 } else { 0.28 }, ..ac };

        match mode {
            ThemeMode::FrostedGlass | ThemeMode::AutoSystem => Self {
                is_light: false,
                bg_top: rgba(16, 22, 34, 0.80),
                bg_bottom: rgba(8, 12, 20, 0.88),
                glass_tint_top: rgba(18, 25, 38, 0.44),
                glass_tint_bottom: rgba(10, 14, 24, 0.58),
                surface: rgba(255, 255, 255, 0.095),
                surface_hover: rgba(255, 255, 255, 0.165),
                surface_active: ac_active,
                input_bg: rgba(0, 0, 0, 0.30),
                border: rgba(255, 255, 255, 0.25),
                rim_top: rgba(255, 255, 255, 0.50),
                shadow: rgba(0, 0, 0, 0.42),
                text_primary: rgba(252, 254, 255, 0.99),
                text_secondary: rgba(224, 232, 246, 0.95),
                text_muted: rgba(190, 204, 226, 0.90),
                accent: ac,
                accent_soft: ac_soft,
                success: rgba(48, 209, 88, 1.0),
                warning: rgba(255, 214, 10, 1.0),
                danger: rgba(255, 69, 58, 1.0),
                water: rgba(50, 197, 255, 1.0),
                prayer: rgba(191, 130, 255, 1.0),
                switch_on: rgba(48, 209, 88, 1.0),
                switch_off: rgba(255, 255, 255, 0.22),
            },
            ThemeMode::MidnightNord => Self {
                is_light: false,
                bg_top: rgba(36, 44, 60, 0.88),
                bg_bottom: rgba(24, 30, 42, 0.94),
                glass_tint_top: rgba(38, 48, 66, 0.56),
                glass_tint_bottom: rgba(24, 30, 42, 0.72),
                surface: rgba(216, 222, 233, 0.085),
                surface_hover: rgba(216, 222, 233, 0.15),
                surface_active: ac_active,
                input_bg: rgba(18, 22, 32, 0.42),
                border: rgba(136, 192, 208, 0.26),
                rim_top: rgba(229, 233, 240, 0.46),
                shadow: rgba(8, 12, 20, 0.48),
                text_primary: rgba(236, 239, 244, 0.99),
                text_secondary: rgba(216, 222, 233, 0.92),
                text_muted: rgba(163, 178, 199, 0.86),
                accent: ac,
                accent_soft: ac_soft,
                success: rgba(163, 190, 140, 1.0),
                warning: rgba(235, 203, 139, 1.0),
                danger: rgba(191, 97, 106, 1.0),
                water: rgba(136, 192, 208, 1.0),
                prayer: rgba(180, 142, 173, 1.0),
                switch_on: rgba(136, 192, 208, 1.0),
                switch_off: rgba(216, 222, 233, 0.20),
            },
            ThemeMode::CatppuccinMocha => Self {
                is_light: false,
                bg_top: rgba(30, 30, 46, 0.90),
                bg_bottom: rgba(17, 17, 27, 0.95),
                glass_tint_top: rgba(30, 30, 46, 0.62),
                glass_tint_bottom: rgba(17, 17, 27, 0.76),
                surface: rgba(205, 214, 244, 0.08),
                surface_hover: rgba(205, 214, 244, 0.14),
                surface_active: ac_active,
                input_bg: rgba(17, 17, 27, 0.48),
                border: rgba(203, 166, 247, 0.25),
                rim_top: rgba(245, 224, 220, 0.42),
                shadow: rgba(8, 8, 14, 0.50),
                text_primary: rgba(205, 214, 244, 0.99),
                text_secondary: rgba(186, 194, 222, 0.92),
                text_muted: rgba(147, 153, 178, 0.88),
                accent: ac,
                accent_soft: ac_soft,
                success: rgba(166, 227, 161, 1.0),
                warning: rgba(249, 226, 175, 1.0),
                danger: rgba(243, 139, 168, 1.0),
                water: rgba(137, 220, 235, 1.0),
                prayer: rgba(203, 166, 247, 1.0),
                switch_on: rgba(166, 227, 161, 1.0),
                switch_off: rgba(205, 214, 244, 0.18),
            },
            ThemeMode::WarmTitanium => Self {
                is_light: false,
                bg_top: rgba(34, 29, 26, 0.90),
                bg_bottom: rgba(20, 16, 14, 0.95),
                glass_tint_top: rgba(38, 32, 28, 0.58),
                glass_tint_bottom: rgba(20, 16, 14, 0.74),
                surface: rgba(255, 240, 224, 0.08),
                surface_hover: rgba(255, 240, 224, 0.145),
                surface_active: ac_active,
                input_bg: rgba(12, 9, 8, 0.42),
                border: rgba(235, 198, 158, 0.25),
                rim_top: rgba(255, 234, 208, 0.46),
                shadow: rgba(10, 6, 4, 0.50),
                text_primary: rgba(254, 249, 243, 0.99),
                text_secondary: rgba(230, 217, 204, 0.92),
                text_muted: rgba(186, 171, 156, 0.86),
                accent: ac,
                accent_soft: ac_soft,
                success: rgba(114, 214, 134, 1.0),
                warning: rgba(245, 189, 78, 1.0),
                danger: rgba(242, 102, 89, 1.0),
                water: rgba(108, 198, 236, 1.0),
                prayer: rgba(216, 162, 248, 1.0),
                switch_on: rgba(235, 178, 108, 1.0),
                switch_off: rgba(255, 240, 224, 0.20),
            },
            ThemeMode::CyberNeon => Self {
                is_light: false,
                bg_top: rgba(10, 12, 28, 0.92),
                bg_bottom: rgba(5, 6, 16, 0.97),
                glass_tint_top: rgba(12, 14, 34, 0.66),
                glass_tint_bottom: rgba(6, 7, 18, 0.82),
                surface: rgba(0, 240, 255, 0.075),
                surface_hover: rgba(0, 240, 255, 0.145),
                surface_active: ac_active,
                input_bg: rgba(3, 4, 12, 0.56),
                border: rgba(0, 240, 255, 0.36),
                rim_top: rgba(0, 245, 255, 0.68),
                shadow: rgba(0, 0, 0, 0.58),
                text_primary: rgba(242, 252, 255, 1.0),
                text_secondary: rgba(182, 226, 245, 0.94),
                text_muted: rgba(128, 172, 204, 0.86),
                accent: ac,
                accent_soft: ac_soft,
                success: rgba(0, 255, 163, 1.0),
                warning: rgba(255, 214, 0, 1.0),
                danger: rgba(255, 42, 109, 1.0),
                water: rgba(0, 240, 255, 1.0),
                prayer: rgba(214, 92, 255, 1.0),
                switch_on: rgba(0, 240, 255, 1.0),
                switch_off: rgba(130, 180, 210, 0.22),
            },
            ThemeMode::OledBlack => Self {
                is_light: false,
                bg_top: rgba(5, 5, 7, 0.985),
                bg_bottom: rgba(0, 0, 0, 0.995),
                glass_tint_top: rgba(5, 5, 7, 0.985),
                glass_tint_bottom: rgba(0, 0, 0, 0.995),
                surface: rgba(255, 255, 255, 0.065),
                surface_hover: rgba(255, 255, 255, 0.12),
                surface_active: ac_active,
                input_bg: rgba(255, 255, 255, 0.05),
                border: rgba(255, 255, 255, 0.12),
                rim_top: rgba(255, 255, 255, 0.18),
                shadow: rgba(0, 0, 0, 0.55),
                text_primary: rgba(255, 255, 255, 1.0),
                text_secondary: rgba(192, 198, 210, 0.92),
                text_muted: rgba(130, 138, 154, 0.85),
                accent: ac,
                accent_soft: ac_soft,
                success: rgba(48, 209, 88, 1.0),
                warning: rgba(255, 214, 10, 1.0),
                danger: rgba(255, 69, 58, 1.0),
                water: rgba(50, 197, 255, 1.0),
                prayer: rgba(191, 130, 255, 1.0),
                switch_on: rgba(48, 209, 88, 1.0),
                switch_off: rgba(255, 255, 255, 0.18),
            },
            ThemeMode::LightGlass => Self {
                is_light: true,
                bg_top: rgba(248, 250, 254, 0.86),
                bg_bottom: rgba(236, 242, 252, 0.92),
                glass_tint_top: rgba(252, 254, 255, 0.56),
                glass_tint_bottom: rgba(236, 243, 252, 0.68),
                surface: rgba(15, 23, 42, 0.065),
                surface_hover: rgba(15, 23, 42, 0.11),
                surface_active: ac_active,
                input_bg: rgba(255, 255, 255, 0.72),
                border: rgba(255, 255, 255, 0.72),
                rim_top: rgba(255, 255, 255, 0.96),
                shadow: rgba(15, 23, 42, 0.20),
                text_primary: rgba(15, 23, 42, 0.97),
                text_secondary: rgba(51, 65, 85, 0.92),
                text_muted: rgba(100, 116, 139, 0.88),
                accent: ac,
                accent_soft: ac_soft,
                success: rgba(22, 163, 74, 1.0),
                warning: rgba(217, 119, 6, 1.0),
                danger: rgba(220, 38, 38, 1.0),
                water: rgba(2, 132, 199, 1.0),
                prayer: rgba(124, 58, 237, 1.0),
                switch_on: rgba(52, 199, 89, 1.0),
                switch_off: rgba(15, 23, 42, 0.18),
            },
            ThemeMode::CrtPhosphor => Self {
                is_light: false,
                bg_top: rgba(6, 18, 10, 0.96),
                bg_bottom: rgba(2, 10, 5, 0.985),
                glass_tint_top: rgba(6, 20, 10, 0.92),
                glass_tint_bottom: rgba(2, 10, 5, 0.96),
                surface: rgba(74, 255, 128, 0.08),
                surface_hover: rgba(74, 255, 128, 0.16),
                surface_active: rgba(74, 255, 128, 0.24),
                input_bg: rgba(0, 14, 4, 0.72),
                border: rgba(74, 255, 128, 0.34),
                rim_top: rgba(112, 255, 160, 0.62),
                shadow: rgba(0, 0, 0, 0.56),
                text_primary: rgba(196, 255, 212, 1.0),
                text_secondary: rgba(132, 236, 162, 0.92),
                text_muted: rgba(78, 178, 108, 0.84),
                accent: ac,
                accent_soft: ac_soft,
                success: rgba(74, 255, 128, 1.0),
                warning: rgba(255, 214, 64, 1.0),
                danger: rgba(255, 84, 96, 1.0),
                water: rgba(74, 255, 206, 1.0),
                prayer: rgba(156, 255, 132, 1.0),
                switch_on: rgba(74, 255, 128, 1.0),
                switch_off: rgba(74, 255, 128, 0.20),
            },
            ThemeMode::MattePaper => Self {
                is_light: true,
                bg_top: rgba(246, 241, 232, 0.98),
                bg_bottom: rgba(235, 228, 216, 0.99),
                glass_tint_top: rgba(246, 241, 232, 0.95),
                glass_tint_bottom: rgba(235, 228, 216, 0.97),
                surface: rgba(48, 38, 28, 0.06),
                surface_hover: rgba(48, 38, 28, 0.11),
                surface_active: ac_active,
                input_bg: rgba(255, 252, 246, 0.92),
                border: rgba(48, 38, 28, 0.16),
                rim_top: rgba(255, 252, 246, 0.80),
                shadow: rgba(48, 38, 28, 0.18),
                text_primary: rgba(32, 26, 20, 0.98),
                text_secondary: rgba(82, 70, 56, 0.92),
                text_muted: rgba(126, 112, 96, 0.88),
                accent: ac,
                accent_soft: ac_soft,
                success: rgba(21, 128, 61, 1.0),
                warning: rgba(180, 83, 9, 1.0),
                danger: rgba(185, 28, 28, 1.0),
                water: rgba(3, 105, 161, 1.0),
                prayer: rgba(109, 40, 217, 1.0),
                switch_on: rgba(21, 128, 61, 1.0),
                switch_off: rgba(48, 38, 28, 0.22),
            },
            ThemeMode::NothingMono => Self {
                is_light: false,
                bg_top: rgba(14, 14, 16, 0.98),
                bg_bottom: rgba(6, 6, 8, 0.995),
                glass_tint_top: rgba(14, 14, 16, 0.96),
                glass_tint_bottom: rgba(6, 6, 8, 0.99),
                surface: rgba(255, 255, 255, 0.06),
                surface_hover: rgba(255, 255, 255, 0.12),
                surface_active: rgba(255, 59, 48, 0.22),
                input_bg: rgba(255, 255, 255, 0.05),
                border: rgba(255, 255, 255, 0.22),
                rim_top: rgba(255, 255, 255, 0.40),
                shadow: rgba(0, 0, 0, 0.62),
                text_primary: rgba(255, 255, 255, 1.0),
                text_secondary: rgba(208, 208, 212, 0.90),
                text_muted: rgba(142, 142, 148, 0.84),
                accent: ac,
                accent_soft: ac_soft,
                success: rgba(240, 240, 244, 0.95),
                warning: rgba(255, 180, 40, 1.0),
                danger: rgba(255, 59, 48, 1.0),
                water: rgba(220, 224, 232, 0.95),
                prayer: rgba(255, 92, 82, 1.0),
                switch_on: rgba(255, 59, 48, 1.0),
                switch_off: rgba(255, 255, 255, 0.20),
            },
        }
    }
}
