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
}
