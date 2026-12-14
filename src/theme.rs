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
}

impl Default for NotchStyle {
    fn default() -> Self {
        Self::Notch
    }
}

impl NotchStyle {
    pub const ALL: [NotchStyle; 4] = [
        NotchStyle::Notch,
        NotchStyle::FloatingIsland,
        NotchStyle::CyberHud,
        NotchStyle::MinimalEdge,
    ];

    pub fn label(self, s: Strings) -> &'static str {
        match self {
            Self::Notch => s.style_notch(),
            Self::FloatingIsland => s.style_island(),
            Self::CyberHud => s.style_cyber(),
            Self::MinimalEdge => s.style_edge(),
        }
    }

    pub fn top_offset(self, is_strip: bool) -> f32 {
        if is_strip {
            return 0.0;
        }
        match self {
            Self::FloatingIsland => 7.0,
            Self::Notch | Self::CyberHud | Self::MinimalEdge => 0.0,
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
    pub const ALL: [ThemeMode; 8] = [
        ThemeMode::AutoSystem,
        ThemeMode::FrostedGlass,
        ThemeMode::OledBlack,
        ThemeMode::LightGlass,
        ThemeMode::MidnightNord,
        ThemeMode::CatppuccinMocha,
        ThemeMode::WarmTitanium,
        ThemeMode::CyberNeon,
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
        }
    }

    pub fn uses_wallpaper_blur(self) -> bool {
        !matches!(self.resolved(), Self::OledBlack)
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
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
        let is_light = matches!(mode, ThemeMode::LightGlass);
        let ac = match (mode, accent_choice) {
            (ThemeMode::CyberNeon, AccentColor::Auto) => rgba(0, 240, 255, 1.0),
            (ThemeMode::CatppuccinMocha, AccentColor::Auto) => rgba(203, 166, 247, 1.0),
            (ThemeMode::MidnightNord, AccentColor::Auto) => rgba(136, 192, 208, 1.0),
            (ThemeMode::WarmTitanium, AccentColor::Auto) => rgba(235, 178, 108, 1.0),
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
        }
    }
}
