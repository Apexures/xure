use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;

use crate::config::{preset_cities, set_autostart, Language, NotchPosition, NotchSize, OpenMode};
use crate::i18n::Strings;
use crate::icons::{draw_icon, Icon};
use crate::render::{D2DRenderer, FontWeight, TextAlign};
use crate::theme::{rgba, AccentColor, BotColor, BotEyeStyle, NotchStyle, Palette, ThemeMode};
use crate::ui::notch::NotchApp;
use crate::ui::RectF;

pub const SETTINGS_W: i32 = 696;
pub const SETTINGS_H: i32 = 612;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    Appearance,
    Behavior,
    Location,
    Shortcuts,
}

impl SettingsSection {
    pub const ALL: [SettingsSection; 4] = [
        SettingsSection::Appearance,
        SettingsSection::Behavior,
        SettingsSection::Location,
        SettingsSection::Shortcuts,
    ];

    pub fn label(self, s: Strings) -> &'static str {
        match self {
            Self::Appearance => s.sec_appearance(),
            Self::Behavior => s.sec_behavior(),
            Self::Location => s.sec_location(),
            Self::Shortcuts => s.sec_shortcuts(),
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Appearance => Icon::Palette,
            Self::Behavior => Icon::Sliders,
            Self::Location => Icon::Globe,
            Self::Shortcuts => Icon::Sparkles,
        }
    }

    pub fn badge_color(self) -> windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F {
        match self {
            Self::Appearance => rgba(88, 86, 214, 1.0),
            Self::Behavior => rgba(48, 209, 88, 1.0),
            Self::Location => rgba(175, 82, 222, 1.0),
            Self::Shortcuts => rgba(255, 149, 0, 1.0),
        }
    }
}

#[derive(Debug, Clone)]
enum SettingAction {
    CloseWindow,
    SelectSection(SettingsSection),
    SetNotchStyle(NotchStyle),
    SetTheme(ThemeMode),
    SetAccent(AccentColor),
    SetBotColor(BotColor),
    SetBotEyeStyle(BotEyeStyle),
    SetNotchSize(NotchSize),
    SetNotchPosition(NotchPosition),
    SetLanguage(Language),
    SetOpenMode(OpenMode),
    ToggleSplitIsland,
    ToggleAdaptiveMorph,
    ToggleIridescentRim,
    ToggleBotAccessories,
    ToggleAutoHideStrip,
    ToggleFullscreenHide,
    ToggleAutoLyrics,
    ToggleFollowMonitor,
    ToggleIdleEyes,
    ToggleAutostart,
    SelectCityIndex(usize),
    CycleCity,
    CyclePrayerMethod,
    TogglePrayerSound,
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
    content_clip: RectF,
    hits: Vec<SettingHit>,
    pub close_requested: bool,
}

impl SettingsView {
    pub fn new() -> Self {
        Self {
            section: SettingsSection::Appearance,
            mouse_x: -1.0,
            mouse_y: -1.0,
            scroll_y: 0.0,
            max_scroll: 0.0,
            content_clip: RectF::new(0.0, 0.0, SETTINGS_W as f32, SETTINGS_H as f32),
            hits: Vec::with_capacity(64),
            close_requested: false,
        }
    }

    /// Returns true if the point is in the top draggable titlebar strip (outside interactive controls).
    pub fn is_titlebar_drag_zone(&self, x: f32, y: f32) -> bool {
        y <= 42.0 && !self.hits.iter().any(|h| !h.scrollable && h.rect.contains(x, y))
    }

    pub fn handle_wheel(&mut self, delta: i16) -> bool {
        if self.max_scroll <= 1.0 {
            return false;
        }
        let step = if delta > 0 { -46.0 } else { 46.0 };
        let next = (self.scroll_y + step).clamp(0.0, self.max_scroll);
        if (next - self.scroll_y).abs() > 0.5 {
            self.scroll_y = next;
            true
        } else {
            false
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
            return false;
        };

        match action {
            SettingAction::CloseWindow => {
                self.close_requested = true;
            }
            SettingAction::SelectSection(sec) => {
                if self.section != sec {
                    self.section = sec;
                    self.scroll_y = 0.0;
                }
            }
            SettingAction::SetNotchStyle(st) => {
                app.config.notch_style = st;
                app.config.save();
                app.iridescent_until = Some(std::time::Instant::now() + std::time::Duration::from_millis(1600));
                app.sync_targets();
            }
            SettingAction::SetTheme(mode) => {
                app.config.theme = mode;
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
            SettingAction::ToggleIridescentRim => {
                app.config.iridescent_rim = !app.config.iridescent_rim;
                if app.config.iridescent_rim {
                    app.iridescent_until = Some(std::time::Instant::now() + std::time::Duration::from_millis(1800));
                }
                app.config.save();
            }
            SettingAction::ToggleBotAccessories => {
                app.config.bot_accessories = !app.config.bot_accessories;
                app.config.save();
            }
            SettingAction::ToggleAutoHideStrip => {
                app.config.auto_hide_strip = !app.config.auto_hide_strip;
                app.config.save();
                app.sync_targets();
            }
            SettingAction::ToggleFullscreenHide => {
                app.config.fullscreen_auto_hide = !app.config.fullscreen_auto_hide;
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
            SettingAction::ToggleFollowMonitor => {
                app.config.follow_active_monitor = !app.config.follow_active_monitor;
                app.config.save();
            }
            SettingAction::ToggleIdleEyes => {
                app.config.idle_eyes = !app.config.idle_eyes;
                app.config.save();
                app.sync_targets();
            }
            SettingAction::ToggleAutostart => {
                let next = !app.config.start_with_windows;
                if set_autostart(next) {
                    app.config.start_with_windows = next;
                    app.config.save();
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

        // Sidebar panel
        let side_w = 190.0;
        r.fill_rounded_rect(wx + 1.0, wy + 1.0, side_w, wh - 2.0, 17.0, pal.surface);
        r.draw_line(
            r.snap(wx + side_w),
            wy + 8.0,
            r.snap(wx + side_w),
            wy + wh - 8.0,
            1.0,
            pal.border,
        );

        // Close button top-left dot + brand
        let close_dot = RectF::new(wx + 14.0, wy + 14.0, 16.0, 16.0);
        r.fill_circle(wx + 22.0, wy + 22.0, 6.0, rgba(255, 95, 87, 1.0));
        r.fill_circle(wx + 42.0, wy + 22.0, 6.0, rgba(254, 188, 46, 0.55));
        r.fill_circle(wx + 62.0, wy + 22.0, 6.0, rgba(40, 200, 64, 0.55));
        if close_dot.contains(self.mouse_x, self.mouse_y) {
            draw_icon(r, Icon::Close, wx + 22.0, wy + 22.0, 6.5, rgba(60, 0, 0, 0.85));
        }
        self.hits.push(SettingHit { rect: close_dot, action: SettingAction::CloseWindow, scrollable: false });

        r.draw_text("Xure", wx + 18.0, wy + 46.0, 90.0, 26.0, 19.0, FontWeight::Bold, TextAlign::Left, false, pal.text_primary);
        r.draw_text(
            concat!("v", env!("CARGO_PKG_VERSION")),
            wx + 112.0,
            wy + 52.0,
            56.0,
            18.0,
            11.0,
            FontWeight::SemiBold,
            TextAlign::Right,
            false,
            pal.accent,
        );

        let mut sy = wy + 88.0;
        for sec in SettingsSection::ALL {
            let row = RectF::new(wx + 10.0, sy, side_w - 20.0, 38.0);
            let active = self.section == sec;
            let hovered = row.contains(self.mouse_x, self.mouse_y);
            if active {
                r.fill_rounded_rect(row.x, row.y, row.w, row.h, 10.0, pal.surface_active);
            } else if hovered {
                r.fill_rounded_rect(row.x, row.y, row.w, row.h, 10.0, pal.surface_hover);
            }
            r.fill_rounded_rect(row.x + 8.0, row.y + 7.0, 24.0, 24.0, 7.0, sec.badge_color());
            draw_icon(r, sec.icon(), row.x + 20.0, row.y + 19.0, 13.0, rgba(255, 255, 255, 0.98));
            r.draw_text(
                sec.label(s),
                row.x + 40.0,
                row.y,
                row.w - 46.0,
                row.h,
                12.5,
                if active { FontWeight::SemiBold } else { FontWeight::Medium },
                TextAlign::Left,
                false,
                if active { pal.text_primary } else { pal.text_secondary },
            );
            self.hits.push(SettingHit { rect: row, action: SettingAction::SelectSection(sec), scrollable: false });
            sy += 44.0;
        }

        // Subtle hint at bottom of sidebar
        let scroll_tip = if s.id { "Gunakan roda mouse untuk gulir" } else { "Use mouse wheel to scroll" };
        r.draw_text(scroll_tip, wx + 14.0, wy + wh - 34.0, side_w - 28.0, 24.0, 10.0, FontWeight::Regular, TextAlign::Left, false, pal.text_muted);

        // Right Content Header (pinned)
        let px = wx + side_w + 22.0;
        let pw = ww - side_w - 44.0;
        let py = wy + 18.0;

        let top_close = RectF::new(wx + ww - 38.0, wy + 14.0, 24.0, 24.0);
        if top_close.contains(self.mouse_x, self.mouse_y) {
            r.fill_rounded_rect(top_close.x, top_close.y, top_close.w, top_close.h, 7.0, pal.surface_hover);
        }
        draw_icon(r, Icon::Close, top_close.x + 12.0, top_close.y + 12.0, 10.0, pal.text_muted);
        self.hits.push(SettingHit { rect: top_close, action: SettingAction::CloseWindow, scrollable: false });

        r.draw_text(
            self.section.label(s),
            px,
            py,
            pw - 40.0,
            28.0,
            19.0,
            FontWeight::Bold,
            TextAlign::Left,
            false,
            pal.text_primary,
        );

        // Scrollable viewport clip
        let clip_top = py + 36.0;
        let clip_h = (wy + wh - 12.0 - clip_top).max(100.0);
        self.content_clip = RectF::new(px - 6.0, clip_top, pw + 12.0, clip_h);
        r.push_clip(self.content_clip.x, self.content_clip.y, self.content_clip.w, self.content_clip.h);

        let start_y = clip_top + 4.0 - self.scroll_y;
        let mut cursor_y = start_y;

        match self.section {
            SettingsSection::Appearance => {
                // 0. Live Mini Notch & Xure Bot Preview Stage
                let stage_h = 68.0;
                r.draw_card_surface(px, cursor_y, pw, stage_h, 13.0, &pal, self.mouse_x, self.mouse_y, false);
                let mini_w = 204.0;
                let mini_h = if app.config.notch_style == NotchStyle::MinimalEdge { 18.0 } else { 32.0 };
                let mini_x = px + (pw - mini_w) * 0.5;
                let top_attached = app.config.notch_style != NotchStyle::FloatingIsland;
                let mini_y = if top_attached {
                    cursor_y + 2.0
                } else {
                    cursor_y + 12.0
                };
                r.draw_notch_shell_styled(
                    app.config.notch_style,
                    mini_x,
                    mini_y,
                    mini_w,
                    mini_h,
                    15.0,
                    9.0,
                    &pal,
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
                            &pal,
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
                        &pal,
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
                r.draw_text(
                    app.config.theme.label(s),
                    px + 12.0,
                    cursor_y + stage_h - 20.0,
                    pw - 24.0,
                    16.0,
                    10.0,
                    FontWeight::Medium,
                    TextAlign::Right,
                    false,
                    pal.text_muted,
                );
                cursor_y += stage_h + 14.0;

                // 1. Notch Silhouette (4 styles)
                self.draw_row_header(r, px, cursor_y, pw, s.set_notch_style(), s.set_notch_style_desc(), &pal);
                cursor_y += 40.0;
                let st_gap = 6.0;
                let st_w = (pw - st_gap * 3.0) / 4.0;
                for (i, st) in NotchStyle::ALL.iter().enumerate() {
                    let rect = RectF::new(px + i as f32 * (st_w + st_gap), cursor_y, st_w, 34.0);
                    self.draw_seg(r, rect, st.label(s), app.config.notch_style == *st, &pal);
                    self.hits.push(SettingHit { rect, action: SettingAction::SetNotchStyle(*st), scrollable: true });
                }
                cursor_y += 46.0;
                r.draw_line(px, r.snap(cursor_y - 6.0), px + pw, r.snap(cursor_y - 6.0), 1.0, pal.border);

                // 2. Theme Presets (8 themes in a clean 4x2 grid with color preview dots)
                self.draw_row_header(r, px, cursor_y, pw, s.set_theme(), s.set_theme_desc(), &pal);
                cursor_y += 40.0;
                let cols = 4usize;
                let t_gap = 6.0;
                let tw = (pw - t_gap * (cols as f32 - 1.0)) / cols as f32;
                let th = 36.0;
                for (i, m) in ThemeMode::ALL.iter().enumerate() {
                    let col = i % cols;
                    let row = i / cols;
                    let rect = RectF::new(
                        px + col as f32 * (tw + t_gap),
                        cursor_y + row as f32 * (th + 6.0),
                        tw,
                        th,
                    );
                    let active = app.config.theme == *m;
                    let hovered = self.content_clip.contains(self.mouse_x, self.mouse_y)
                        && rect.contains(self.mouse_x, self.mouse_y);
                    let card_bg = if active {
                        pal.surface_active
                    } else if hovered {
                        pal.surface_hover
                    } else {
                        pal.surface
                    };
                    r.fill_rounded_rect(rect.x, rect.y, rect.w, rect.h, 10.0, card_bg);
                    if active {
                        r.stroke_rounded_rect(rect.x, rect.y, rect.w, rect.h, 10.0, 1.3, pal.accent);
                    }
                    let sample_pal = Palette::for_theme(*m, app.config.accent, app.wallpaper_accent);
                    r.fill_circle(rect.x + 12.0, rect.y + rect.h * 0.5, 4.5, sample_pal.bg_top);
                    r.stroke_circle(rect.x + 12.0, rect.y + rect.h * 0.5, 4.5, 1.0, sample_pal.accent);
                    r.draw_text(
                        m.label(s),
                        rect.x + 20.0,
                        rect.y,
                        rect.w - 24.0,
                        rect.h,
                        10.8,
                        if active { FontWeight::SemiBold } else { FontWeight::Medium },
                        TextAlign::Left,
                        false,
                        if active { pal.text_primary } else { pal.text_secondary },
                    );
                    self.hits.push(SettingHit { rect, action: SettingAction::SetTheme(*m), scrollable: true });
                }
                cursor_y += (th * 2.0) + 20.0;
                r.draw_line(px, r.snap(cursor_y - 6.0), px + pw, r.snap(cursor_y - 6.0), 1.0, pal.border);

                // 3. Language
                self.draw_row_header(r, px, cursor_y, pw, s.set_language(), s.set_language_desc(), &pal);
                cursor_y += 40.0;
                let lw = (pw - 10.0) * 0.5;
                for (i, (lang, lbl)) in [(Language::Id, "Bahasa Indonesia"), (Language::En, "English")].iter().enumerate() {
                    let rect = RectF::new(px + i as f32 * (lw + 10.0), cursor_y, lw, 34.0);
                    self.draw_seg(r, rect, lbl, app.config.language == *lang, &pal);
                    self.hits.push(SettingHit { rect, action: SettingAction::SetLanguage(*lang), scrollable: true });
                }
                cursor_y += 48.0;
                r.draw_line(px, r.snap(cursor_y - 6.0), px + pw, r.snap(cursor_y - 6.0), 1.0, pal.border);

                // 4. Accent Color
                self.draw_row_header(r, px, cursor_y, pw, s.set_accent(), s.set_accent_desc(), &pal);
                cursor_y += 40.0;
                for (i, ac) in AccentColor::ALL.iter().enumerate() {
                    let cx = px + 16.0 + (i as f32) * 40.0;
                    let cy = cursor_y + 12.0;
                    let col = ac.color(pal.is_light, app.wallpaper_accent);
                    let active = app.config.accent == *ac;
                    if active {
                        r.stroke_circle(cx, cy, 15.0, 2.0, pal.text_primary);
                    }
                    r.fill_circle(cx, cy, 11.5, col);
                    if *ac == AccentColor::Auto {
                        r.draw_text("A", cx - 8.0, cy - 8.0, 16.0, 16.0, 10.5, FontWeight::Bold, TextAlign::Center, false, rgba(255, 255, 255, 0.98));
                    }
                    self.hits.push(SettingHit {
                        rect: RectF::new(cx - 16.0, cy - 16.0, 32.0, 32.0),
                        action: SettingAction::SetAccent(*ac),
                        scrollable: true,
                    });
                }
                cursor_y += 38.0;
                r.draw_line(px, r.snap(cursor_y - 6.0), px + pw, r.snap(cursor_y - 6.0), 1.0, pal.border);

                // 5. Xure Bot Color & Eye Style
                self.draw_row_header(r, px, cursor_y, pw, s.set_bot_style(), s.set_bot_style_desc(), &pal);
                cursor_y += 40.0;
                for (i, bc) in BotColor::ALL.iter().enumerate() {
                    let cx = px + 16.0 + (i as f32) * 38.0;
                    let cy = cursor_y + 13.0;
                    let (ctop, _, _) = bc.colors(pal.accent);
                    let active = app.config.bot_color == *bc;
                    if active {
                        r.stroke_circle(cx, cy, 14.5, 2.0, pal.text_primary);
                    }
                    r.fill_circle(cx, cy, 11.0, ctop);
                    if *bc == BotColor::Auto {
                        r.draw_text("A", cx - 8.0, cy - 8.0, 16.0, 16.0, 10.0, FontWeight::Bold, TextAlign::Center, false, rgba(255, 255, 255, 0.98));
                    }
                    self.hits.push(SettingHit {
                        rect: RectF::new(cx - 15.0, cy - 15.0, 30.0, 30.0),
                        action: SettingAction::SetBotColor(*bc),
                        scrollable: true,
                    });
                }
                let eye_opts = [
                    (BotEyeStyle::Pill, s.eye_pill()),
                    (BotEyeStyle::Round, s.eye_round()),
                    (BotEyeStyle::Visor, s.eye_visor()),
                ];
                let ex0 = px + pw - 172.0;
                for (i, (es, lbl)) in eye_opts.iter().enumerate() {
                    let rect = RectF::new(ex0 + (i as f32) * 58.0, cursor_y, 54.0, 26.0);
                    self.draw_seg(r, rect, lbl, app.config.bot_eye_style == *es, &pal);
                    self.hits.push(SettingHit { rect, action: SettingAction::SetBotEyeStyle(*es), scrollable: true });
                }
                cursor_y += 40.0;
                r.draw_line(px, r.snap(cursor_y - 6.0), px + pw, r.snap(cursor_y - 6.0), 1.0, pal.border);

                // 6. Notch Size
                self.draw_row_header(r, px, cursor_y, pw - 184.0, s.set_notch_size(), s.set_notch_size_desc(), &pal);
                let sz_opts = [
                    (NotchSize::Small, s.size_small()),
                    (NotchSize::Medium, s.size_medium()),
                    (NotchSize::Large, s.size_large()),
                ];
                let sx0 = px + pw - 176.0;
                for (i, (sz, lbl)) in sz_opts.iter().enumerate() {
                    let rect = RectF::new(sx0 + (i as f32) * 60.0, cursor_y + 8.0, 56.0, 28.0);
                    self.draw_seg(r, rect, lbl, app.config.notch_size == *sz, &pal);
                    self.hits.push(SettingHit { rect, action: SettingAction::SetNotchSize(*sz), scrollable: true });
                }
                cursor_y += 50.0;
            }
            SettingsSection::Behavior => {
                self.draw_row_header(r, px, cursor_y, pw - 140.0, s.set_open_mode(), s.set_open_mode_desc(), &pal);
                let m_hover = RectF::new(px + pw - 134.0, cursor_y + 6.0, 64.0, 28.0);
                let m_click = RectF::new(px + pw - 66.0, cursor_y + 6.0, 64.0, 28.0);
                self.draw_seg(r, m_hover, s.mode_hover(), app.config.open_mode == OpenMode::Hover, &pal);
                self.draw_seg(r, m_click, s.mode_click(), app.config.open_mode == OpenMode::Click, &pal);
                self.hits.push(SettingHit { rect: m_hover, action: SettingAction::SetOpenMode(OpenMode::Hover), scrollable: true });
                self.hits.push(SettingHit { rect: m_click, action: SettingAction::SetOpenMode(OpenMode::Click), scrollable: true });
                cursor_y += 56.0;

                r.draw_line(px, r.snap(cursor_y - 8.0), px + pw, r.snap(cursor_y - 8.0), 1.0, pal.border);
                self.draw_row_header(r, px, cursor_y, pw - 186.0, s.set_notch_pos(), s.set_notch_pos_desc(), &pal);
                let pos_opts = [
                    (NotchPosition::Left, s.pos_left()),
                    (NotchPosition::Center, s.pos_center()),
                    (NotchPosition::Right, s.pos_right()),
                ];
                let px0 = px + pw - 178.0;
                for (i, (pos, lbl)) in pos_opts.iter().enumerate() {
                    let rect = RectF::new(px0 + (i as f32) * 60.0, cursor_y + 8.0, 56.0, 28.0);
                    self.draw_seg(r, rect, lbl, app.config.notch_position == *pos, &pal);
                    self.hits.push(SettingHit { rect, action: SettingAction::SetNotchPosition(*pos), scrollable: true });
                }
                cursor_y += 58.0;

                let rows = [
                    (s.set_split_island(), s.set_split_island_desc(), app.config.split_island, SettingAction::ToggleSplitIsland),
                    (s.set_adaptive_morph(), s.set_adaptive_morph_desc(), app.config.adaptive_morph, SettingAction::ToggleAdaptiveMorph),
                    (s.set_iridescent_rim(), s.set_iridescent_rim_desc(), app.config.iridescent_rim, SettingAction::ToggleIridescentRim),
                    (s.set_bot_accessories(), s.set_bot_accessories_desc(), app.config.bot_accessories, SettingAction::ToggleBotAccessories),
                    (s.set_auto_hide_strip(), s.set_auto_hide_strip_desc(), app.config.auto_hide_strip, SettingAction::ToggleAutoHideStrip),
                    (s.set_fullscreen_hide(), s.set_fullscreen_hide_desc(), app.config.fullscreen_auto_hide, SettingAction::ToggleFullscreenHide),
                    (s.set_auto_lyrics(), s.set_auto_lyrics_desc(), app.config.auto_lyrics, SettingAction::ToggleAutoLyrics),
                    (s.set_follow_monitor(), s.set_follow_monitor_desc(), app.config.follow_active_monitor, SettingAction::ToggleFollowMonitor),
                    (s.set_idle_eyes(), s.set_idle_eyes_desc(), app.config.idle_eyes, SettingAction::ToggleIdleEyes),
                    (s.set_autostart(), s.set_autostart_desc(), app.config.start_with_windows, SettingAction::ToggleAutostart),
                ];
                for (title, desc, on, act) in rows {
                    r.draw_line(px, r.snap(cursor_y - 8.0), px + pw, r.snap(cursor_y - 8.0), 1.0, pal.border);
                    self.draw_switch_row(r, px, cursor_y, pw, title, desc, on, act, &pal);
                    cursor_y += 58.0;
                }
            }
            SettingsSection::Location => {
                self.draw_row_header(r, px, cursor_y, pw - 134.0, s.set_city(), s.set_city_desc(), &pal);
                let c_btn = RectF::new(px + pw - 126.0, cursor_y + 6.0, 126.0, 30.0);
                self.draw_seg(r, c_btn, &app.config.city.name, true, &pal);
                self.hits.push(SettingHit { rect: c_btn, action: SettingAction::CycleCity, scrollable: true });
                cursor_y += 48.0;

                // Quick City Grid (3 columns so users can pick any Indonesian/global city in 1 click)
                let cities = preset_cities();
                let c_cols = 3usize;
                let c_gap = 6.0;
                let cw = (pw - c_gap * (c_cols as f32 - 1.0)) / c_cols as f32;
                let ch = 28.0;
                for (idx, city) in cities.iter().enumerate() {
                    let col = idx % c_cols;
                    let row = idx / c_cols;
                    let rect = RectF::new(
                        px + col as f32 * (cw + c_gap),
                        cursor_y + row as f32 * (ch + 5.0),
                        cw,
                        ch,
                    );
                    let active = city.name.eq_ignore_ascii_case(&app.config.city.name);
                    self.draw_seg(r, rect, &city.name, active, &pal);
                    self.hits.push(SettingHit {
                        rect,
                        action: SettingAction::SelectCityIndex(idx),
                        scrollable: true,
                    });
                }
                let city_rows = (cities.len() + c_cols - 1) / c_cols;
                cursor_y += city_rows as f32 * (ch + 5.0) + 14.0;

                r.draw_line(px, r.snap(cursor_y - 8.0), px + pw, r.snap(cursor_y - 8.0), 1.0, pal.border);
                self.draw_row_header(r, px, cursor_y, pw - 134.0, s.set_prayer_method(), s.set_prayer_method_desc(), &pal);
                let m_btn = RectF::new(px + pw - 126.0, cursor_y + 6.0, 126.0, 30.0);
                self.draw_seg(r, m_btn, app.config.prayer_method.label(), false, &pal);
                self.hits.push(SettingHit { rect: m_btn, action: SettingAction::CyclePrayerMethod, scrollable: true });
                cursor_y += 62.0;

                r.draw_line(px, r.snap(cursor_y - 8.0), px + pw, r.snap(cursor_y - 8.0), 1.0, pal.border);
                self.draw_switch_row(
                    r,
                    px,
                    cursor_y,
                    pw,
                    s.set_prayer_sound(),
                    s.set_prayer_sound_desc(),
                    app.config.prayer_sound,
                    SettingAction::TogglePrayerSound,
                    &pal,
                );
                cursor_y += 58.0;
            }
            SettingsSection::Shortcuts => {
                r.draw_text(s.shortcuts_heading(), px, cursor_y, pw, 22.0, 13.0, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
                cursor_y += 28.0;

                let shortcuts: [(&str, &str); 10] = if s.id {
                    [
                        ("Buka / Tutup Notch", "Ctrl + Alt + N"),
                        ("Pencarian Cepat / Kalkulator / Terjemah", "Ctrl + Alt + Space"),
                        ("Smart OCR Offline", "Ctrl + Alt + O"),
                        ("Tangkapan Layar (Tekan P = Sematkan)", "Ctrl + Alt + S"),
                        ("Color Picker Loupe (Tab = HEX/HSL/OKLCH)", "Ctrl + Alt + C"),
                        ("Play / Pause Musik di Notch Tertutup", "Klik Tengah (Middle Click)"),
                        ("Lagu Sebelumnya / Berikutnya", "Ctrl + Scroll di Notch"),
                        ("Atur Volume / Kecerahan Cepat", "Scroll / Shift + Scroll"),
                        ("Pindah Tab saat Notch Terbuka", "Shift + Scroll"),
                        ("Mode Tembus Klik (Ghost Dodge)", "Tahan Alt / Klik Kanan"),
                    ]
                } else {
                    [
                        ("Toggle Notch", "Ctrl + Alt + N"),
                        ("Quick Search / Math / Translate", "Ctrl + Alt + Space"),
                        ("Smart Offline OCR", "Ctrl + Alt + O"),
                        ("Screen Snip (Press P = Pin to Screen)", "Ctrl + Alt + S"),
                        ("Color Picker Loupe (Tab = HEX/HSL/OKLCH)", "Ctrl + Alt + C"),
                        ("Play / Pause on Collapsed Notch", "Middle Click"),
                        ("Previous / Next Track", "Ctrl + Scroll on Notch"),
                        ("Quick Volume / Brightness", "Scroll / Shift + Scroll"),
                        ("Switch Tabs While Expanded", "Shift + Scroll"),
                        ("Ghost Click-Through Mode", "Hold Alt / Right Click"),
                    ]
                };
                for (name, keys) in shortcuts {
                    r.fill_rounded_rect(px, cursor_y, pw, 31.0, 8.0, pal.surface);
                    r.draw_text(name, px + 12.0, cursor_y, pw - 166.0, 31.0, 11.5, FontWeight::Medium, TextAlign::Left, false, pal.text_primary);
                    r.draw_text(keys, px + pw - 156.0, cursor_y, 144.0, 31.0, 11.0, FontWeight::SemiBold, TextAlign::Right, false, pal.accent);
                    cursor_y += 36.0;
                }

                cursor_y += 12.0;
                r.draw_line(px, r.snap(cursor_y - 8.0), px + pw, r.snap(cursor_y - 8.0), 1.0, pal.border);
                r.draw_text(s.tips_heading(), px, cursor_y, pw, 22.0, 13.0, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
                r.draw_text(s.tips_body(), px, cursor_y + 24.0, pw, 64.0, 11.5, FontWeight::Regular, TextAlign::Left, true, pal.text_secondary);
                cursor_y += 92.0;
            }
        }

        let content_h = (cursor_y - start_y).max(0.0);
        self.max_scroll = (content_h - clip_h + 12.0).max(0.0);
        if self.scroll_y > self.max_scroll {
            self.scroll_y = self.max_scroll;
        }

        r.pop_clip();

        // Sleek scrollbar thumb when content exceeds viewport
        if self.max_scroll > 4.0 {
            let track_x = wx + ww - 9.0;
            let track_y = clip_top + 4.0;
            let track_h = clip_h - 8.0;
            let thumb_h = ((clip_h / (content_h + 12.0)) * track_h).clamp(28.0, track_h);
            let thumb_y = track_y + (self.scroll_y / self.max_scroll) * (track_h - thumb_h);
            r.fill_rounded_rect(track_x, track_y, 3.5, track_h, 1.8, rgba(128, 135, 150, 0.14));
            r.fill_rounded_rect(track_x, thumb_y, 3.5, thumb_h, 1.8, pal.accent);
        }

        r.end_frame();
    }

    fn draw_row_header(&self, r: &D2DRenderer, x: f32, y: f32, w: f32, title: &str, desc: &str, pal: &Palette) {
        r.draw_text(title, x, y, w, 20.0, 13.0, FontWeight::SemiBold, TextAlign::Left, false, pal.text_primary);
        r.draw_text(desc, x, y + 20.0, w, 30.0, 11.0, FontWeight::Regular, TextAlign::Left, true, pal.text_muted);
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
        pal: &Palette,
    ) {
        let hit_rect = RectF::new(x - 4.0, y - 3.0, w + 8.0, 48.0);
        let hovered = self.content_clip.contains(self.mouse_x, self.mouse_y)
            && hit_rect.contains(self.mouse_x, self.mouse_y);
        if hovered {
            r.fill_rounded_rect(hit_rect.x, hit_rect.y, hit_rect.w, hit_rect.h, 10.0, pal.surface_hover);
        }
        self.draw_row_header(r, x, y, w - 54.0, title, desc, pal);
        let sw_rect = RectF::new(x + w - 42.0, y + 9.0, 40.0, 24.0);
        let t = if on {
            if hovered { 0.94 } else { 1.0 }
        } else if hovered {
            0.06
        } else {
            0.0
        };
        r.draw_ios_switch_anim(sw_rect.x, sw_rect.y, t, pal);
        self.hits.push(SettingHit { rect: hit_rect, action, scrollable: true });
    }

    fn draw_seg(&self, r: &D2DRenderer, rect: RectF, label: &str, active: bool, pal: &Palette) {
        let hovered = self.content_clip.contains(self.mouse_x, self.mouse_y)
            && rect.contains(self.mouse_x, self.mouse_y);
        let bg = if active { pal.surface_active } else if hovered { pal.surface_hover } else { pal.surface };
        r.fill_rounded_rect(rect.x, rect.y, rect.w, rect.h, 9.0, bg);
        if active {
            r.stroke_rounded_rect(rect.x, rect.y, rect.w, rect.h, 9.0, 1.15, pal.accent);
        }
        r.draw_text(label, rect.x + 5.0, rect.y, rect.w - 10.0, rect.h, 11.2, if active { FontWeight::SemiBold } else { FontWeight::Medium }, TextAlign::Center, false, if active { pal.text_primary } else { pal.text_secondary });
    }
}
