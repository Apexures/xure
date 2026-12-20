use serde::{Deserialize, Serialize};

/// Preset feel for notch morphing springs, selectable in Settings → Motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpringPreset {
    Calm,
    Balanced,
    Snappy,
    Bouncy,
}

impl Default for SpringPreset {
    fn default() -> Self {
        Self::Balanced
    }
}

impl SpringPreset {
    pub const ALL: [SpringPreset; 4] = [
        SpringPreset::Calm,
        SpringPreset::Balanced,
        SpringPreset::Snappy,
        SpringPreset::Bouncy,
    ];

    /// Returns `(size_stiffness, size_damping)` tuned for 60Hz–240Hz organic motion.
    pub fn size_params(self) -> (f32, f32) {
        match self {
            Self::Calm => (175.0, 26.0),
            Self::Balanced => (260.0, 25.0),
            Self::Snappy => (360.0, 30.0),
            Self::Bouncy => (310.0, 17.0),
        }
    }

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Calm, true) => "Tenang",
            (Self::Calm, false) => "Calm",
            (Self::Balanced, true) => "Seimbang",
            (Self::Balanced, false) => "Balanced",
            (Self::Snappy, true) => "Sigap",
            (Self::Snappy, false) => "Snappy",
            (Self::Bouncy, true) => "Membal",
            (Self::Bouncy, false) => "Bouncy",
        }
    }
}

/// Computes velocity-driven squash & stretch factors `(sx, sy)` with subtle mass preservation.
pub fn squash_stretch(vx: f32, vy: f32, intensity: f32) -> (f32, f32) {
    let k = intensity.clamp(0.0, 1.0);
    if k <= 0.001 {
        return (1.0, 1.0);
    }
    let sx_delta = (vx.abs() / 3200.0).min(0.055) * k;
    let sy_delta = (vy.abs() / 2200.0).min(0.065) * k;
    let sx = (1.0 + sx_delta - sy_delta * 0.42).clamp(0.94, 1.07);
    let sy = (1.0 + sy_delta - sx_delta * 0.35).clamp(0.94, 1.08);
    (sx, sy)
}

/// Damped spring physics for smooth, organic notch animations.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring {
    pub fn new(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// 2x sub-stepped semi-implicit Euler for mathematically smooth trajectories from 60Hz to 240Hz.
    pub fn step(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.001, 0.033);
        let sub = dt * 0.5;
        for _ in 0..2 {
            let force = -self.stiffness * (self.value - self.target);
            let damp = -self.damping * self.velocity;
            self.velocity += (force + damp) * sub;
            self.value += self.velocity * sub;
        }

        if (self.value - self.target).abs() < 0.04 && self.velocity.abs() < 0.20 {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }

    pub fn is_moving(&self) -> bool {
        (self.value - self.target).abs() >= 0.04 || self.velocity.abs() >= 0.20
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_to_target() {
        let mut s = Spring::new(0.0, 260.0, 26.0);
        s.set_target(100.0);
        for _ in 0..240 {
            if !s.step(1.0 / 60.0) {
                break;
            }
        }
        assert!((s.value - 100.0).abs() < 0.1);
        assert!(!s.is_moving());
    }

    #[test]
    fn squash_stretch_respects_zero_and_bounds() {
        assert_eq!(squash_stretch(5000.0, 5000.0, 0.0), (1.0, 1.0));
        let (sx, sy) = squash_stretch(9000.0, 0.0, 1.0);
        assert!(sx > 1.0 && sx <= 1.07);
        assert!(sy < 1.0 && sy >= 0.94);
    }
}
