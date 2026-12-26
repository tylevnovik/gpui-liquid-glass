//! A pop-up and its source button share a surface. The width starts to
//! spread first, the long edge catches up, and the optics follow the mass.
use super::{App, Instant, SpringConfig, SpringState, Window};

// Independent analytic modes preserve position AND velocity on interruption.
// Lengths are normalized so that short lists don't bounce like long ones.
const EXPAND: [SpringConfig; 3] = [
    SpringConfig::new(940., 37., 1.),
    SpringConfig::new(594., 32., 1.),
    SpringConfig::new(504., 34., 1.),
];
const RETURN: [SpringConfig; 3] = [
    SpringConfig::new(1130., 55., 1.),
    SpringConfig::new(1260., 55., 1.),
    SpringConfig::new(1089., 55., 1.),
];

#[derive(Default)]
pub struct Motion {
    modes: [SpringState; 3],
    last: Option<Instant>,
    open: bool,
    dynamics: crate::Dynamics,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Frame {
    pub width: f32,
    pub height: f32,
    pub depth: f32,
    pub speed: f32,
    pub strain: f32,
}

impl Motion {
    pub fn toward(&mut self, open: bool) {
        self.target(open, crate::motion::now());
    }

    fn target(&mut self, open: bool, now: Instant) {
        if self.open != open {
            self.advance(now, false);
            self.open = open;
        }
    }

    fn advance(&mut self, now: Instant, reduce: bool) -> bool {
        let dt = now.duration_since(self.last.replace(now).unwrap_or(now));
        let springs = if self.open { EXPAND } else { RETURN };
        let target = if self.open { 1. } else { 0. };
        let mut moving = false;
        for (state, spring) in self.modes.iter_mut().zip(springs) {
            if state.position == target && state.velocity == 0. {
                continue;
            }
            let spring = self.dynamics.spring(spring);
            if !dt.is_zero() && !reduce {
                *state = spring.step(*state, target, dt.as_secs_f32());
            }
            if reduce || spring.is_settled(*state, target, 0.0009) {
                *state = SpringState {
                    position: target,
                    velocity: 0.,
                };
            } else {
                moving = true;
            }
        }
        moving
    }

    fn frame(&self) -> Frame {
        let [x, y, weight] = self.modes;
        Frame {
            width: x.position,
            height: y.position,
            depth: weight.position.clamp(0., 1.),
            speed: ((0.3 * x.velocity + 0.7 * y.velocity) / 13.).clamp(-1., 1.),
            strain: ((x.position - y.position) * 3. + (x.velocity - y.velocity) / 24.)
                .clamp(-1., 1.),
        }
    }

    pub fn draw(&mut self, w: &Window, cx: &App) -> Option<Frame> {
        if !self.open && self.last.is_none() {
            return None;
        }
        self.dynamics = crate::Tuning::current(cx).dynamics;
        let moving = self.advance(crate::motion::now(), cx.reduce_motion());
        if moving {
            w.request_animation_frame();
        } else if !self.open {
            self.last = None;
            return None;
        }
        Some(self.frame())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn an_interruption_preserves_all_three_velocities_and_settles() {
        let mut m = Motion::default();
        let mut now = Instant::now();
        for (open, dt) in [(true, 58), (false, 43), (true, 35), (false, 70)] {
            let before = m.modes;
            m.target(open, now);
            assert_eq!(before, m.modes);
            now += Duration::from_millis(dt);
            assert!(m.advance(now, false));
            assert!(m.modes.iter().all(|s| s.velocity.abs() > 0.1));
        }
        assert!(!m.advance(now + Duration::from_millis(300), false));
        assert_eq!(m.modes, [SpringState::default(); 3]);
    }

    #[test]
    fn release_clears_all_three_modes_even_without_intermediate_paints() {
        let start = Instant::now();
        for delay_ms in [40, 90, 155, 250, 500] {
            let mut m = Motion::default();
            m.target(true, start);
            let release = start + Duration::from_millis(delay_ms);
            m.target(false, release);
            assert!(!m.advance(release + Duration::from_millis(320), false));
            assert_eq!(m.modes, [SpringState::default(); 3]);
        }
    }

    #[test]
    fn opening_spreads_then_lifts_and_recoils_at_any_frame_rate() {
        let start = Instant::now();
        let mut m = Motion::default();
        m.target(true, start);
        m.advance(start + Duration::from_millis(50), false);
        let frame = m.frame();
        assert!(frame.width > frame.height && frame.height > frame.depth && frame.speed > 0.);
        m.advance(start + Duration::from_millis(200), false);
        let crest = m.frame();
        assert!(crest.height > 1. && crest.height < 1.09 && crest.speed < 0.);
        for hz in [60, 120, 240] {
            let mut fast = Motion::default();
            fast.target(true, start);
            for i in 1..=hz / 5 {
                fast.advance(start + Duration::from_secs_f64(i as f64 / hz as f64), false);
            }
            for (a, b) in m.modes.iter().zip(fast.modes) {
                assert!((a.position - b.position).abs() < 0.0001);
                assert!((a.velocity - b.velocity).abs() < 0.001);
            }
        }
        assert!(!m.advance(start + Duration::from_millis(500), false));
        m.target(false, start + Duration::from_millis(510));
        assert!(!m.advance(start + Duration::from_millis(510), true));
        assert_eq!(m.modes, [SpringState::default(); 3]);
    }
}
