use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BEZIER_SEGMENT, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN,
    D2D_POINT_2F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Factory, D2D1_CAP_STYLE_ROUND, D2D1_LINE_JOIN_ROUND, D2D1_STROKE_STYLE_PROPERTIES,
};

use crate::render::{D2DRenderer, FontWeight, TextAlign};
use crate::theme::{rgba, BongoStyle, BotColor, BotEyeStyle, MascotHat, Palette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MascotMood {
    Normal,
    Happy,
    Startled,
    Charging,
    Grooving,
    Focused,
    Thinking,
    LowBattery,
    Drowsy,
    Sleeping,
}

/// Interactive "Xure Bot" — luminous 3D-shaded rounded AI orb head with minimalist pure-white
/// vertical pill eyes (`| |`), audio-reactive bass bounce, cursor-shake startled reaction,
/// and contextual accessories (mini headphones, focus glasses, rain umbrella, pet sparkles).
pub struct MascotState {
    pub gaze_x: f32,
    pub gaze_y: f32,
    pub target_x: f32,
    pub target_y: f32,

    /// Smooth 0.0 (calm Normal) -> 1.0 (vibrant volumetric Active glow) transition.
    pub active_blend: f32,

    /// Blink openness in [0.08, 1.0].
    pub openness: f32,
    blink_timer: f32,
    blink_phase: f32,
    double_blink_queued: bool,
    rng_state: u32,

    /// Last raw screen cursor position to detect idle vs movement & fast cursor shake.
    last_cursor: (i32, i32),
    last_dx_sign: i32,
    shake_energy: f32,
    cursor_still_secs: f32,
    curious_x: f32,
    curious_y: f32,

    /// Smoothed live WASAPI bass energy [0.0, 1.0] for real kick-drum head-bobbing.
    pub bass_smooth: f32,
    pub is_raining: bool,
    pub low_battery: bool,
    pub show_accessories: bool,
    /// `#18` Bongo Cat typing pulse state (zero keylogging).
    pub bongo_timer: f32,
    pub bongo_side: bool,
    pub bongo_sweat: bool,
    pub bongo_style: BongoStyle,
    /// `#19` Active cosmetic hat resolved from Auto/Override + level.
    pub active_hat: MascotHat,
    /// `#20` Drag-to-feed hungry mouth & idle peek-a-boo flag.
    pub drag_feeding: bool,
    pub peek_a_boo: bool,

    /// Happy / Startled / Charging timers & bounce spring.
    pub happy_until: Option<Instant>,
    pub startled_until: Option<Instant>,
    pub charging_until: Option<Instant>,
    pub pet_energy: f32,
    last_pet_x: f32,
    pub bounce: f32,
    was_sleeping: bool,
    pub mood: MascotMood,
}

impl MascotState {
    pub fn new() -> Self {
        Self {
            gaze_x: 0.0,
            gaze_y: 0.0,
            target_x: 0.0,
            target_y: 0.0,
            active_blend: 0.0,
            openness: 1.0,
            blink_timer: 2.6,
            blink_phase: 0.0,
            double_blink_queued: false,
            rng_state: 0x5855_5245,
            last_cursor: (0, 0),
            last_dx_sign: 0,
            shake_energy: 0.0,
            cursor_still_secs: 0.0,
            curious_x: 0.0,
            curious_y: 0.0,
            bass_smooth: 0.0,
            is_raining: false,
            low_battery: false,
            show_accessories: true,
            bongo_timer: 0.0,
            bongo_side: false,
            bongo_sweat: false,
            bongo_style: BongoStyle::Paws,
            active_hat: MascotHat::None,
            drag_feeding: false,
            peek_a_boo: false,
            happy_until: None,
            startled_until: None,
            charging_until: None,
            pet_energy: 0.0,
            last_pet_x: -1000.0,
            bounce: 0.0,
            was_sleeping: false,
            mood: MascotMood::Normal,
        }
    }

    fn next_rand01(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x & 0x00FF_FFFF) as f32 / 16_777_215.0
    }

    /// Triggers an immediate cheerful `^ ^` + vibrant Active orb bloom + floating sparkles!
    pub fn pet(&mut self) {
        self.happy_until = Some(Instant::now() + Duration::from_millis(2200));
        self.startled_until = None;
        self.bounce = 1.0;
        self.pet_energy = 0.0;
        self.active_blend = 1.0;
        self.mood = MascotMood::Happy;
    }

    /// Triggers an electric charger-connected reaction!
    pub fn on_charger_plugged(&mut self) {
        self.charging_until = Some(Instant::now() + Duration::from_millis(3000));
        self.bounce = 0.9;
        self.active_blend = 1.0;
        self.mood = MascotMood::Charging;
    }

    /// `#18` Triggers a single alternating Bongo Cat paw/drum/spark tap (count-only, zero keylog).
    pub fn on_key_pulse(&mut self, style: BongoStyle, sweat: bool) {
        self.bongo_timer = 0.22;
        self.bongo_side = !self.bongo_side;
        self.bongo_style = style;
        self.bongo_sweat = sweat;
        self.bounce = 0.35;
    }

    pub fn set_context(&mut self, bass_level: f32, is_raining: bool, low_battery: bool, show_accessories: bool) {
        let target = bass_level.clamp(0.0, 1.0);
        // Fast attack, smooth release for punchy kick-drum sync
        let k = if target > self.bass_smooth { 0.55 } else { 0.18 };
        self.bass_smooth += (target - self.bass_smooth) * k;
        self.is_raining = is_raining;
        self.low_battery = low_battery;
        self.show_accessories = show_accessories;
    }

    /// Gentle rubbing back-and-forth over the bot head triggers Happy!
    pub fn on_hover_rub(&mut self, local_x: f32) -> bool {
        if self.last_pet_x > -500.0 {
            let delta = (local_x - self.last_pet_x).abs();
            if delta > 1.5 && delta < 40.0 {
                self.pet_energy += delta;
                if self.pet_energy >= 48.0 {
                    self.pet();
                    self.last_pet_x = local_x;
                    return true;
                }
            }
        }
        self.last_pet_x = local_x;
        false
    }

    pub fn reset_rub(&mut self) {
        self.last_pet_x = -1000.0;
        self.pet_energy *= 0.5;
    }

    /// Updates gaze, active glow blend, blinks, mood, and bounce. Returns true if appearance changed.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        dt: f32,
        cursor_screen: (i32, i32),
        anchor_screen: (f32, f32),
        elapsed_secs: f32,
        idle_secs: u64,
        expanded: bool,
        music_playing: bool,
        pomodoro_running: bool,
        ai_loading: bool,
    ) -> bool {
        let dt = dt.clamp(0.004, 0.20);
        let prev_gx = self.gaze_x;
        let prev_gy = self.gaze_y;
        let prev_open = self.openness;
        let prev_mood = self.mood;
        let prev_bounce = self.bounce;
        let prev_blend = self.active_blend;

        let raw_dx = cursor_screen.0 - self.last_cursor.0;
        let raw_dy = cursor_screen.1 - self.last_cursor.1;
        let cursor_moved = raw_dx.abs() > 2 || raw_dy.abs() > 2;
        if cursor_moved {
            // Detect rapid cursor shaking near the notch to trigger Startled `O O` reaction!
            let dist_anchor = ((cursor_screen.0 as f32 - anchor_screen.0).powi(2)
                + (cursor_screen.1 as f32 - anchor_screen.1).powi(2))
            .sqrt();
            if dist_anchor < 320.0 && raw_dx.abs() > 22 {
                let sign = raw_dx.signum();
                if self.last_dx_sign != 0 && sign != self.last_dx_sign {
                    self.shake_energy += (raw_dx.abs() as f32).min(95.0);
                    if self.shake_energy >= 240.0 {
                        self.startled_until = Some(Instant::now() + Duration::from_millis(1600));
                        self.bounce = 0.88;
                        self.shake_energy = 0.0;
                    }
                }
                self.last_dx_sign = sign;
            }
            self.last_cursor = cursor_screen;
            self.cursor_still_secs = 0.0;
        } else {
            self.cursor_still_secs += dt;
        }
        self.shake_energy = (self.shake_energy - 140.0 * dt).max(0.0);

        let happy_active = self.happy_until.map(|t| Instant::now() < t).unwrap_or(false);
        if !happy_active {
            self.happy_until = None;
        }
        let startled_active = self.startled_until.map(|t| Instant::now() < t).unwrap_or(false);
        if !startled_active {
            self.startled_until = None;
        }
        let charging_active = self.charging_until.map(|t| Instant::now() < t).unwrap_or(false);
        if !charging_active {
            self.charging_until = None;
        }

        self.mood = if happy_active {
            MascotMood::Happy
        } else if charging_active {
            MascotMood::Charging
        } else if startled_active {
            MascotMood::Startled
        } else if ai_loading {
            MascotMood::Thinking
        } else if self.low_battery && !music_playing {
            MascotMood::LowBattery
        } else if !music_playing && !pomodoro_running && idle_secs >= 75 {
            MascotMood::Sleeping
        } else if !music_playing && !pomodoro_running && idle_secs >= 40 {
            MascotMood::Drowsy
        } else if music_playing {
            MascotMood::Grooving
        } else if pomodoro_running {
            MascotMood::Focused
        } else {
            MascotMood::Normal
        };

        if self.was_sleeping && !matches!(self.mood, MascotMood::Sleeping | MascotMood::Drowsy) {
            self.blink_phase = 0.001;
            self.bounce = 0.65;
        }
        self.was_sleeping = matches!(self.mood, MascotMood::Sleeping | MascotMood::Drowsy);

        // Smooth NORMAL <-> ACTIVE volumetric bloom transition
        let target_active = match self.mood {
            MascotMood::Happy
            | MascotMood::Startled
            | MascotMood::Charging
            | MascotMood::Grooving
            | MascotMood::Focused
            | MascotMood::Thinking => 1.0,
            MascotMood::LowBattery => 0.42,
            MascotMood::Sleeping => 0.12,
            MascotMood::Drowsy => 0.30,
            MascotMood::Normal => if expanded { 1.0 } else { 0.68 },
        };
        let blend_k = 1.0 - (-7.5 * dt).exp();
        self.active_blend += (target_active - self.active_blend) * blend_k;

        // Compute gaze target
        if self.mood == MascotMood::Thinking {
            self.target_x = (elapsed_secs * 3.1).cos() * 0.85;
            self.target_y = -0.25 + (elapsed_secs * 3.1).sin() * 0.45;
        } else if self.mood == MascotMood::Startled {
            self.target_x = (elapsed_secs * 24.0).sin() * 0.35;
            self.target_y = -0.15;
        } else if self.cursor_still_secs < 4.5 {
            let dx = cursor_screen.0 as f32 - anchor_screen.0;
            let dy = cursor_screen.1 as f32 - anchor_screen.1;
            let dist = (dx * dx + dy * dy).sqrt().max(1.0);
            let mag = (dist / 260.0).min(1.0);
            self.target_x = (dx / dist) * mag;
            self.target_y = (dy / dist) * mag;
        } else {
            self.target_x = self.curious_x;
            self.target_y = self.curious_y;
        }

        let follow = 1.0 - (-13.0 * dt).exp();
        self.gaze_x += (self.target_x - self.gaze_x) * follow;
        self.gaze_y += (self.target_y - self.gaze_y) * follow;

        self.bounce *= (-9.0 * dt).exp();
        if self.bounce < 0.01 {
            self.bounce = 0.0;
        }
        self.bongo_timer = (self.bongo_timer - dt).max(0.0);
        self.pet_energy = (self.pet_energy - 22.0 * dt).max(0.0);

        // Natural organic blinking with occasional double-blink
        if matches!(
            self.mood,
            MascotMood::Happy | MascotMood::Sleeping | MascotMood::Startled | MascotMood::Charging
        ) {
            self.blink_phase = 0.0;
            self.openness = 1.0;
        } else if self.blink_phase > 0.0 {
            self.blink_phase += dt / 0.145;
            if self.blink_phase >= 1.0 {
                self.blink_phase = 0.0;
                self.openness = 1.0;
                if self.double_blink_queued {
                    self.double_blink_queued = false;
                    self.blink_timer = 0.14;
                } else {
                    self.blink_timer = 2.6 + self.next_rand01() * 3.4;
                    if self.cursor_still_secs >= 4.5 {
                        let r1 = self.next_rand01();
                        let r2 = self.next_rand01();
                        if r1 < 0.45 {
                            self.curious_x = 0.0;
                            self.curious_y = 0.05;
                        } else {
                            self.curious_x = (r1 - 0.5) * 1.1;
                            self.curious_y = (r2 - 0.35) * 0.6;
                        }
                    }
                }
            } else {
                let s = (self.blink_phase * std::f32::consts::PI).sin();
                self.openness = (1.0 - s * 0.90).max(0.10);
            }
        } else {
            self.blink_timer -= dt;
            if self.blink_timer <= 0.0 {
                self.blink_phase = 0.001;
                self.double_blink_queued = self.next_rand01() < 0.18;
            }
            self.openness = 1.0;
        }

        (self.gaze_x - prev_gx).abs() > 0.004
            || (self.gaze_y - prev_gy).abs() > 0.004
            || (self.openness - prev_open).abs() > 0.01
            || (self.active_blend - prev_blend).abs() > 0.01
            || self.mood != prev_mood
            || (self.bounce - prev_bounce).abs() > 0.01
            || matches!(
                self.mood,
                MascotMood::Happy
                    | MascotMood::Startled
                    | MascotMood::Charging
                    | MascotMood::Grooving
                    | MascotMood::Thinking
                    | MascotMood::Sleeping
            )
    }

    pub fn needs_fast_frames(&self) -> bool {
        let gaze_moving = (self.target_x - self.gaze_x).abs() > 0.025
            || (self.target_y - self.gaze_y).abs() > 0.025;
        gaze_moving
            || self.blink_phase > 0.0
            || self.bounce > 0.03
            || self.bongo_timer > 0.01
            || self.drag_feeding
            || matches!(
                self.mood,
                MascotMood::Happy
                    | MascotMood::Startled
                    | MascotMood::Charging
                    | MascotMood::Grooving
                    | MascotMood::Thinking
            )
    }

    /// Renders the mascot **fused directly into the Notch surface** (no separate floating orb circle!).
    /// The notch glass itself becomes the living creature's face: soft internal breathing biogel glow,
    /// luminous cursor-tracking eyes with neon halo & catchlights, cheek blushes, micro-expressions,
    /// and live WASAPI bass bounce.
    #[allow(clippy::too_many_arguments)]
    pub fn render_integrated(
        &self,
        r: &D2DRenderer,
        cx: f32,
        cy: f32,
        size_r: f32,
        elapsed_secs: f32,
        pal: &Palette,
        bot_color: BotColor,
        eye_style: BotEyeStyle,
        accent_override: Option<D2D1_COLOR_F>,
    ) {
        let (col_top, col_bot, col_glow) = match self.mood {
            MascotMood::Thinking => (
                rgba(148, 128, 255, 1.0),
                rgba(76, 58, 212, 1.0),
                rgba(132, 108, 255, 1.0),
            ),
            MascotMood::Focused => (
                rgba(255, 204, 78, 1.0),
                rgba(218, 126, 22, 1.0),
                rgba(255, 184, 48, 1.0),
            ),
            MascotMood::Charging => (
                rgba(92, 250, 174, 1.0),
                rgba(22, 178, 114, 1.0),
                rgba(72, 255, 176, 1.0),
            ),
            MascotMood::LowBattery => (
                rgba(255, 116, 100, 1.0),
                rgba(192, 46, 38, 1.0),
                rgba(255, 88, 76, 1.0),
            ),
            MascotMood::Startled => (
                rgba(112, 224, 255, 1.0),
                rgba(42, 134, 232, 1.0),
                rgba(92, 212, 255, 1.0),
            ),
            MascotMood::Grooving => {
                if let Some(a) = accent_override {
                    let top = D2D1_COLOR_F {
                        r: (a.r * 1.22).min(1.0),
                        g: (a.g * 1.22).min(1.0),
                        b: (a.b * 1.22).min(1.0),
                        a: 1.0,
                    };
                    let bot = D2D1_COLOR_F {
                        r: a.r * 0.62,
                        g: a.g * 0.62,
                        b: a.b * 0.62,
                        a: 1.0,
                    };
                    (top, bot, a)
                } else {
                    bot_color.colors(pal.accent)
                }
            }
            MascotMood::Sleeping => {
                let (t, b, g) = bot_color.colors(pal.accent);
                (
                    D2D1_COLOR_F { r: t.r * 0.72, g: t.g * 0.72, b: t.b * 0.72, a: 1.0 },
                    D2D1_COLOR_F { r: b.r * 0.62, g: b.g * 0.62, b: b.b * 0.62, a: 1.0 },
                    g,
                )
            }
            _ => bot_color.colors(pal.accent),
        };

        // Organic breathing & living motion directly inside the notch!
        let breath = (elapsed_secs * 2.1).sin();
        let (mut sx, mut sy, mut dy) = (1.0f32, 1.0f32, breath * (size_r * 0.055));
        match self.mood {
            MascotMood::Grooving => {
                if self.bass_smooth > 0.05 {
                    let punch = self.bass_smooth.clamp(0.0, 1.0);
                    sx = 1.0 + punch * 0.12;
                    sy = 1.0 - punch * 0.09;
                    dy = -punch * (size_r * 0.24);
                } else {
                    let beat = (elapsed_secs * 7.6).sin();
                    sx = 1.0 + beat * 0.05;
                    sy = 1.0 - beat * 0.05;
                    dy = beat.abs() * -(size_r * 0.14);
                }
            }
            MascotMood::Happy | MascotMood::Charging => {
                let hop = (elapsed_secs * 13.0).sin().abs();
                sx = 1.0 + hop * 0.07;
                sy = 1.0 - hop * 0.05;
                dy = -hop * (size_r * 0.18) - self.bounce * (size_r * 0.20);
            }
            MascotMood::Startled => {
                let jitter = (elapsed_secs * 34.0).sin() * 0.05;
                sx = 0.94 + jitter;
                sy = 1.10 - jitter;
                dy = -self.bounce * (size_r * 0.25);
            }
            MascotMood::Thinking => {
                let pulse = (elapsed_secs * 4.8).sin() * 0.05;
                sx = 1.0 + pulse;
                sy = 1.0 + pulse;
            }
            MascotMood::Sleeping | MascotMood::LowBattery => {
                dy = (elapsed_secs * 1.5).sin() * (size_r * 0.08);
            }
            _ => {
                dy -= self.bounce * (size_r * 0.18);
            }
        }

        let lean_x = if matches!(self.mood, MascotMood::Happy | MascotMood::Sleeping | MascotMood::Charging) {
            0.0
        } else {
            self.gaze_x * (size_r * 0.42)
        };
        let lean_y = if matches!(self.mood, MascotMood::Happy | MascotMood::Sleeping | MascotMood::Charging) {
            0.0
        } else {
            self.gaze_y * (size_r * 0.24)
        };

        let ox = cx + lean_x;
        let oy = cy + dy + lean_y;
        let blend = self.active_blend.clamp(0.20, 1.0);

        // 1. Soft internal breathing aura radiating seamlessly INSIDE the notch glass (no hard orb border!)
        let bass_boost = if self.mood == MascotMood::Grooving { self.bass_smooth * 0.22 } else { 0.0 };
        let breath_a = 0.04 * (breath * 0.5 + 0.5);
        let aura_a = (if pal.is_light { 0.20 * blend } else { 0.28 * blend }) + breath_a + bass_boost;
        r.draw_ambient_glow(
            ox,
            oy,
            size_r * (2.65 + bass_boost * 1.2),
            size_r * (1.55 + bass_boost * 0.6),
            col_glow,
            aura_a.min(0.52),
        );

        // 2. Expressive eyes fused directly into the notch face
        let eye_sep = size_r * 0.76 * sx;
        let ex_l = ox - eye_sep;
        let ex_r = ox + eye_sep;
        let ey = oy - size_r * 0.04;

        let pill_w = (size_r * 0.44 * sx).max(2.6);
        let pill_h = (size_r * 0.86 * sy).max(5.0);

        // Eye core color: pure luminous white-tinted on dark glass, rich colored on light glass
        let eye_col = if pal.is_light {
            D2D1_COLOR_F {
                r: col_bot.r * 0.75,
                g: col_bot.g * 0.75,
                b: col_bot.b * 0.75,
                a: if self.mood == MascotMood::Sleeping { 0.72 } else { 0.96 },
            }
        } else {
            D2D1_COLOR_F {
                r: (0.86 + col_top.r * 0.14).min(1.0),
                g: (0.88 + col_top.g * 0.12).min(1.0),
                b: (0.90 + col_top.b * 0.10).min(1.0),
                a: if self.mood == MascotMood::Sleeping { 0.72 } else { 0.98 },
            }
        };

        // Subtle per-eye halo glow onto the notch surface
        if !pal.is_light && self.mood != MascotMood::Sleeping {
            let halo_a = (0.28 * blend + bass_boost * 0.35).min(0.50);
            r.draw_ambient_glow(ex_l, ey, pill_w * 2.1, pill_h * 1.4, col_top, halo_a);
            r.draw_ambient_glow(ex_r, ey, pill_w * 2.1, pill_h * 1.4, col_top, halo_a);
        }

        // Soft cheek blush glows when Happy, Charging, or cursor hovers near
        if matches!(self.mood, MascotMood::Happy | MascotMood::Charging) || (self.mood == MascotMood::Normal && blend > 0.82) {
            let blush_col = if self.mood == MascotMood::Charging {
                rgba(82, 248, 174, 1.0)
            } else {
                rgba(255, 128, 176, 1.0)
            };
            let ba = if self.mood == MascotMood::Happy { 0.36 } else { 0.18 };
            r.draw_ambient_glow(ex_l - pill_w * 0.55, ey + pill_h * 0.56, pill_w * 1.35, pill_w * 0.85, blush_col, ba);
            r.draw_ambient_glow(ex_r + pill_w * 0.55, ey + pill_h * 0.56, pill_w * 1.35, pill_w * 0.85, blush_col, ba);
        }

        match self.mood {
            MascotMood::Happy | MascotMood::Charging => {
                let sw = (pill_w * 0.52).clamp(1.7, 2.5);
                let hw = pill_w * 0.95;
                draw_arc_curve(r, ex_l, ey + pill_h * 0.15, hw, -pill_h * 0.58, sw, eye_col);
                draw_arc_curve(r, ex_r, ey + pill_h * 0.15, hw, -pill_h * 0.58, sw, eye_col);
                // Tiny joyful micro-smile
                draw_arc_curve(r, ox, ey + pill_h * 0.44, pill_w * 0.65, pill_h * 0.28, (sw * 0.72).max(1.2), col_top);
            }
            MascotMood::Startled => {
                let rad = (pill_w * 0.85).max(2.4);
                let sw = (pill_w * 0.42).clamp(1.3, 2.1);
                r.stroke_circle(ex_l, ey, rad, sw, eye_col);
                r.stroke_circle(ex_r, ey, rad, sw, eye_col);
                r.stroke_circle(ox, ey + pill_h * 0.52, (pill_w * 0.34).max(1.2), 1.1, col_top);
            }
            MascotMood::Sleeping => {
                let sw = (pill_w * 0.48).clamp(1.4, 2.1);
                let hw = pill_w * 0.88;
                draw_arc_curve(r, ex_l, ey - pill_h * 0.04, hw, pill_h * 0.42, sw, eye_col);
                draw_arc_curve(r, ex_r, ey - pill_h * 0.04, hw, pill_h * 0.42, sw, eye_col);
            }
            _ => {
                let drowsy_mul = if matches!(self.mood, MascotMood::Drowsy | MascotMood::LowBattery) {
                    0.46
                } else {
                    1.0
                };
                let focused_mul = if self.mood == MascotMood::Focused { 0.76 } else { 1.0 };
                let h_cur = (pill_h * self.openness * drowsy_mul * focused_mul).max(1.6);
                let y_off = if matches!(self.mood, MascotMood::Drowsy | MascotMood::LowBattery) {
                    (pill_h - h_cur) * 0.32
                } else {
                    0.0
                };
                let l_s = 1.0 - self.gaze_x * 0.07;
                let r_s = 1.0 + self.gaze_x * 0.07;

                let draw_eye = |px: f32, sc: f32| match eye_style {
                    BotEyeStyle::Pill => {
                        let pw = pill_w * sc;
                        let ph = h_cur * sc;
                        let pr = (pw.min(ph) * 0.5).max(0.8);
                        r.fill_rounded_rect(px - pw * 0.5, ey + y_off - ph * 0.5, pw, ph, pr, eye_col);
                        if ph >= 4.2 && !pal.is_light {
                            r.fill_circle(px - pw * 0.16, ey + y_off - ph * 0.22, (pw * 0.20).clamp(0.7, 1.3), rgba(255, 255, 255, 0.95));
                        }
                    }
                    BotEyeStyle::Round => {
                        let d = (pill_w * 1.24) * sc;
                        let ph = (d * self.openness * drowsy_mul * focused_mul).max(1.6);
                        let pr = (d.min(ph) * 0.5).max(0.8);
                        r.fill_rounded_rect(px - d * 0.5, ey + y_off - ph * 0.5, d, ph, pr, eye_col);
                        if ph >= 4.0 && !pal.is_light {
                            r.fill_circle(px - d * 0.18, ey + y_off - ph * 0.20, (d * 0.18).clamp(0.7, 1.3), rgba(255, 255, 255, 0.95));
                        }
                    }
                    BotEyeStyle::Visor => {
                        let vw = (pill_w * 1.72) * sc;
                        let vh = (pill_w * 0.58 * self.openness * drowsy_mul).max(1.5);
                        r.fill_rounded_rect(px - vw * 0.5, ey + y_off - vh * 0.5, vw, vh, vh * 0.5, eye_col);
                    }
                };
                draw_eye(ex_l, l_s);
                draw_eye(ex_r, r_s);

                // Subtle friendly micro-smile when cursor approaches the Living Notch
                if self.mood == MascotMood::Normal && blend > 0.72 && size_r >= 7.8 {
                    let sm_a = ((blend - 0.72) / 0.28).clamp(0.0, 1.0) * 0.65;
                    draw_arc_curve(
                        r,
                        ox,
                        ey + pill_h * 0.44,
                        pill_w * 0.52,
                        pill_h * 0.20,
                        1.15,
                        D2D1_COLOR_F { a: sm_a, ..col_top },
                    );
                }

                // Focus rim glasses when Pomodoro is running
                if self.show_accessories && self.mood == MascotMood::Focused {
                    let gw = pill_w * 1.95;
                    let gh = pill_h * 0.96;
                    let gcol = D2D1_COLOR_F { a: 0.72, ..col_top };
                    r.stroke_rounded_rect(ex_l - gw * 0.5, ey - gh * 0.5, gw, gh, 2.4, 0.95, gcol);
                    r.stroke_rounded_rect(ex_r - gw * 0.5, ey - gh * 0.5, gw, gh, 2.4, 0.95, gcol);
                    r.draw_line(ex_l + gw * 0.5, ey, ex_r - gw * 0.5, ey, 0.95, gcol);
                }
            }
        }

        // Grooving subtle acoustic soundwave pulses on left/right of the eyes (instead of bulky headphones)
        if self.show_accessories && self.mood == MascotMood::Grooving {
            let w_a = (0.35 + self.bass_smooth * 0.55).clamp(0.25, 0.92);
            let w_col = D2D1_COLOR_F { a: w_a, ..col_top };
            let bh = (pill_h * (0.45 + self.bass_smooth * 0.55)).max(3.5);
            let offset_x = eye_sep + pill_w * 1.25;
            r.fill_rounded_rect(ox - offset_x - 1.4, ey - bh * 0.5, 2.0, bh, 1.0, w_col);
            r.fill_rounded_rect(ox + offset_x - 0.6, ey - bh * 0.5, 2.0, bh, 1.0, w_col);
        }

        // Joyful floating sparkle particles when petted or charging
        if self.show_accessories && matches!(self.mood, MascotMood::Happy | MascotMood::Charging) {
            for i in 0..3 {
                let ph = (elapsed_secs * 1.9 + i as f32 * 0.33) % 1.0;
                let ang = -1.1 + i as f32 * 1.1;
                let px = ox + ang.sin() * (eye_sep * 1.55 + ph * 5.0);
                let py = oy - size_r * 0.4 - ph * (size_r * 0.75);
                let pa = (1.0 - ph).clamp(0.0, 1.0) * 0.92;
                let rad = (1.1 + (1.0 - ph) * 1.1).max(0.75);
                let sp_col = if self.mood == MascotMood::Charging {
                    rgba(255, 232, 92, pa)
                } else {
                    rgba(255, 162, 212, pa)
                };
                r.fill_circle(px, py, rad, sp_col);
            }
        }

        // Low-battery or high-WPM sweat drop
        if self.mood == MascotMood::LowBattery || (self.bongo_timer > 0.0 && self.bongo_sweat) {
            r.fill_circle(ex_r + pill_w * 1.05, ey - pill_h * 0.18, (size_r * 0.16).max(1.3), rgba(82, 206, 255, 0.88));
        }

        // `#20` Drag-to-feed hungry open mouth when files hover over Notch
        if self.drag_feeding {
            r.fill_circle(ox, ey + pill_h * 0.56, (pill_w * 0.55).max(2.2), rgba(255, 118, 152, 0.92));
            r.fill_circle(ox, ey + pill_h * 0.54, (pill_w * 0.28).max(1.2), rgba(40, 12, 24, 0.85));
        }

        // `#18` Bongo Cat reactive typing paws / drums / sparks (count-only, zero keylog)
        if self.bongo_timer > 0.01 {
            let active_x = if self.bongo_side { ex_l - pill_w * 0.5 } else { ex_r + pill_w * 0.5 };
            let tap_y = ey + pill_h * 0.52 + (self.bongo_timer * 18.0).sin() * 2.0;
            match self.bongo_style {
                BongoStyle::Paws => {
                    r.fill_rounded_rect(active_x - 3.2, tap_y - 2.0, 6.4, 4.0, 2.0, eye_col);
                }
                BongoStyle::Drums => {
                    r.stroke_circle(active_x, tap_y, 3.6, 1.2, rgba(255, 204, 72, 0.92));
                    r.fill_circle(active_x, tap_y, 1.6, col_top);
                }
                BongoStyle::Sparks => {
                    r.fill_circle(active_x, tap_y - 1.5, 2.0, rgba(255, 232, 92, 0.95));
                    r.fill_circle(active_x + 2.8, tap_y - 3.2, 1.2, col_top);
                }
            }
        }

        // `#19` Tamagotchi cosmetic hats & accessories (auto-unlocked by level or context)
        if self.show_accessories && self.active_hat != MascotHat::None && size_r >= 7.0 {
            let hy = ey - pill_h * 0.62;
            match self.active_hat {
                MascotHat::CoderGlasses => {
                    let gw = pill_w * 1.9;
                    let gh = pill_h * 0.92;
                    let gc = rgba(74, 255, 168, 0.80);
                    r.stroke_rounded_rect(ex_l - gw * 0.5, ey - gh * 0.5, gw, gh, 2.0, 0.95, gc);
                    r.stroke_rounded_rect(ex_r - gw * 0.5, ey - gh * 0.5, gw, gh, 2.0, 0.95, gc);
                    r.draw_line(ex_l + gw * 0.5, ey, ex_r - gw * 0.5, ey, 0.9, gc);
                }
                MascotHat::GamingHeadset => {
                    draw_arc_curve(r, ox, hy + 1.5, eye_sep * 1.38, -size_r * 0.45, 1.6, col_top);
                    r.fill_rounded_rect(ex_l - pill_w * 1.55, ey - 3.0, 2.6, 6.0, 1.3, col_top);
                    r.fill_rounded_rect(ex_r + pill_w * 1.15, ey - 3.0, 2.6, 6.0, 1.3, col_top);
                }
                MascotHat::Wizard => {
                    r.fill_rounded_rect(ox - size_r * 0.85, hy, size_r * 1.7, 2.0, 1.0, rgba(168, 118, 255, 0.95));
                    r.draw_line(ox - size_r * 0.55, hy, ox, hy - size_r * 0.72, 2.2, rgba(148, 92, 255, 0.95));
                    r.draw_line(ox + size_r * 0.55, hy, ox, hy - size_r * 0.72, 2.2, rgba(148, 92, 255, 0.95));
                    r.fill_circle(ox, hy - size_r * 0.76, 1.2, rgba(255, 224, 92, 0.98));
                }
                MascotHat::Nightcap => {
                    draw_arc_curve(r, ox, hy + 1.5, size_r * 0.82, -size_r * 0.45, 2.2, rgba(128, 178, 255, 0.92));
                    r.fill_circle(ox + size_r * 0.88, hy + 0.5, 1.7, rgba(242, 248, 255, 0.95));
                }
                MascotHat::Raincoat => {
                    draw_arc_curve(r, ox, hy + 2.0, eye_sep * 1.35, -size_r * 0.42, 2.0, rgba(255, 214, 48, 0.92));
                }
                MascotHat::Auto | MascotHat::None => {}
            }
        }

        // Tiny floating `z` beside sleeping eyes (or subtle idle peek dot)
        if self.mood == MascotMood::Sleeping {
            let z_phase = (elapsed_secs * 0.65) % 1.0;
            let zx = ex_r + pill_w * 1.1 + z_phase * 4.0;
            let zy = ey - size_r * 0.35 - z_phase * 5.0;
            let za = (1.0 - (z_phase - 0.45).abs() * 1.8).clamp(0.0, 0.85);
            r.draw_text(
                "z",
                zx,
                zy - 4.0,
                12.0,
                12.0,
                9.0,
                FontWeight::Bold,
                TextAlign::Left,
                false,
                D2D1_COLOR_F { a: za, ..col_top },
            );
        }
    }
}

/// Draws a smooth curved Bezier arc (`peak_dy < 0` for `^`, `peak_dy > 0` for `u`).
fn draw_arc_curve(
    r: &D2DRenderer,
    cx: f32,
    cy: f32,
    half_w: f32,
    peak_dy: f32,
    stroke_w: f32,
    color: D2D1_COLOR_F,
) {
    unsafe {
        let Ok(geo) = r.d2d_factory.CreatePathGeometry() else { return };
        let Ok(sink) = geo.Open() else { return };
        sink.BeginFigure(D2D_POINT_2F { x: cx - half_w, y: cy }, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: D2D_POINT_2F { x: cx - half_w * 0.45, y: cy + peak_dy },
            point2: D2D_POINT_2F { x: cx + half_w * 0.45, y: cy + peak_dy },
            point3: D2D_POINT_2F { x: cx + half_w, y: cy },
        });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        let _ = sink.Close();

        let props = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            ..Default::default()
        };
        let st = ID2D1Factory::CreateStrokeStyle(&r.d2d_factory, &props, None).ok();
        if let Some(br) = r.solid_brush(color) {
            r.ctx.DrawGeometry(&geo, &br, stroke_w, st.as_ref());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mascot_tracks_cursor_and_pets_cleanly() {
        let mut m = MascotState::new();
        assert_eq!(m.mood, MascotMood::Normal);

        for _ in 0..20 {
            m.update(0.016, (2000, 800), (1280.0, 18.0), 1.0, 0, false, false, false, false);
        }
        assert!(m.gaze_x > 0.35, "gaze_x={}", m.gaze_x);
        assert!(m.gaze_y > 0.35, "gaze_y={}", m.gaze_y);

        m.pet();
        assert_eq!(m.mood, MascotMood::Happy);
        assert!(m.needs_fast_frames());
    }

    #[test]
    fn mascot_transitions_to_sleep_when_idle() {
        let mut m = MascotState::new();
        m.update(0.05, (500, 500), (1280.0, 18.0), 10.0, 80, false, false, false, false);
        assert_eq!(m.mood, MascotMood::Sleeping);
    }
}
