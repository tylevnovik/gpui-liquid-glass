//! A moving mass carrying a deformable surface. Dragging, retargeting and
//! release all share the same velocity. The label and hit target never move.
use gpui_kit::{App, SpringConfig, SpringState, Window};
use std::time::Instant;

// The contact point tracks quickly. Once released it is free to overshoot.
// The two surface modes (length and front/back asymmetry) settle separately.
const DRAG: SpringConfig = SpringConfig::new(6400., 114., 1.);
const SNAP: SpringConfig = SpringConfig::new(990., 21., 1.);
const RESIZE: SpringConfig = SpringConfig::new(1764., 61., 1.);
const LIFT: SpringConfig = SpringConfig::new(980., 17., 1.);
const STRAIN: SpringConfig = SpringConfig::new(1444., 19., 1.);
const WAVE: SpringConfig = SpringConfig::new(1089., 17., 1.);
const CLARITY: SpringConfig = SpringConfig::new(625., 50., 1.);

#[derive(Clone, Copy, PartialEq)]
pub struct Target {
    pub center: f32,
    pub length: f32,
    pub sideways: f32,
    pub held: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Surface {
    pub center: f32,
    pub length: f32,
    pub sideways: f32,
    pub lift: f32,
    pub glass: f32,
    pub strain: f32,
    pub wave: f32,
    pub pulse: f32,
}

#[derive(Default)]
pub struct Liquid {
    body: Option<Body>,
    dynamics: crate::Dynamics,
    impulse: bool,
    release: Option<f32>,
}

struct Body {
    time: Instant,
    target: Target,
    settled: bool,
    center: SpringState,
    length: SpringState,
    sideways: SpringState,
    lift: SpringState,
    clarity: SpringState,
    strain: SpringState,
    wave: SpringState,
}

fn still(position: f32) -> SpringState {
    SpringState {
        position,
        velocity: 0.,
    }
}

fn settle(s: &mut SpringState, k: SpringConfig, target: f32, epsilon: f32) -> bool {
    if k.is_settled(*s, target, epsilon) {
        *s = still(target);
        false
    } else {
        true
    }
}

impl Body {
    fn new(time: Instant, target: Target) -> Self {
        let lift = still(if target.held { 1. } else { 0. });
        Self {
            time,
            target,
            settled: true,
            center: still(target.center),
            length: still(target.length),
            sideways: still(target.sideways),
            lift,
            clarity: lift,
            strain: still(0.),
            wave: still(0.),
        }
    }

    fn advance(
        &mut self,
        now: Instant,
        next: Target,
        impulse: bool,
        release: Option<f32>,
        tuning: crate::Dynamics,
    ) {
        let dt = now.duration_since(self.time).as_secs_f32();
        self.time = now;
        let goal = self.target;
        let held = if goal.held { 1. } else { 0. };
        // Integrate the measured path between successive pointer samples.
        // A tap, a seek to another tab or waking from idle is a step, not a
        // swipe across the entire rail during the preceding idle interval.
        if dt > 0.75 {
            *self = Self::new(now, goal);
        } else if dt > 0. {
            // Mouse-up may contain the last movement, especially when input
            // is coalesced. Integrate that distance before changing springs.
            // The final pointer coordinate is independent of the snap point.
            let tracking = goal.held
                && (next.held || release.is_some())
                && (0.0005..=0.080).contains(&dt)
                && !impulse;
            let speed = if tracking {
                ((release.unwrap_or(next.center) - goal.center) / dt).clamp(-4000., 4000.)
            } else {
                0.
            };
            let spring = if goal.held { DRAG } else { tuning.spring(SNAP) };
            // Short, fixed upper bound for coupling the surface to acceleration.
            // Each individual damped spring uses GPUI's analytic solution.
            let steps = (dt * 240.).ceil() as usize;
            let h = dt / steps as f32;
            for i in 0..steps {
                let last = self.center.velocity;
                self.center =
                    spring.step_ramp(self.center, goal.center + speed * (i as f32 * h), speed, h);
                let v = self.center.velocity;
                let scale = goal.length.clamp(28., 90.);
                // Translate acceleration into a travelling bulge. Braking or
                // reversing creates an opposite wave even before coming to rest.
                self.wave.velocity =
                    (self.wave.velocity + (v - last) * 2.7 / scale).clamp(-48., 48.);
                self.wave = tuning.spring(WAVE).step(self.wave, 0., h);
                let extension = 0.34 * (v.abs() / (scale * 7.5)).tanh();
                self.strain = tuning.spring(STRAIN).step(self.strain, extension, h);
            }
            self.length = tuning.spring(RESIZE).step(self.length, goal.length, dt);
            self.sideways = tuning.spring(SNAP).step(self.sideways, goal.sideways, dt);
            self.lift = tuning.spring(LIFT).step(self.lift, held, dt);
            self.clarity = CLARITY.step(self.clarity, held, dt);
        }
        if impulse {
            // A down/up pair can arrive between paints. Give even that very
            // short contact a finite push without resetting ongoing momentum.
            self.clarity.position = self.clarity.position.max(0.63);
            self.clarity.velocity = self.clarity.velocity.max(0.);
            self.strain.velocity = (self.strain.velocity + 9.).min(14.);
            self.lift.velocity = (self.lift.velocity + if next.held { 6. } else { 38. }).min(40.);
        }
        if goal.held && !next.held {
            // Surface tension shortens the ends as the thumb leaves the finger.
            self.strain.velocity = (self.strain.velocity - 6.).max(-12.);
            self.lift.velocity = (self.lift.velocity - 5.).max(-24.);
        }
        self.target = next;
    }

    fn sample(&mut self, tuning: crate::Dynamics) -> (Surface, bool) {
        let goal = self.target;
        let held = if goal.held { 1. } else { 0. };
        let spring = if goal.held { DRAG } else { tuning.spring(SNAP) };
        // Settle every mode. No permanent timer or redraw once at equilibrium.
        let moving = settle(&mut self.center, spring, goal.center, 0.06)
            | settle(&mut self.length, tuning.spring(RESIZE), goal.length, 0.04)
            | settle(&mut self.sideways, tuning.spring(SNAP), goal.sideways, 0.04)
            | settle(&mut self.lift, tuning.spring(LIFT), held, 0.003)
            | settle(&mut self.clarity, CLARITY, held, 0.003)
            | settle(&mut self.strain, tuning.spring(STRAIN), 0., 0.002)
            | settle(&mut self.wave, tuning.spring(WAVE), 0., 0.004);
        self.settled = !moving;
        (self.surface(), moving)
    }

    fn surface(&self) -> Surface {
        let speed = self.center.velocity / self.length.position.max(28.);
        Surface {
            center: self.center.position,
            length: self.length.position.max(1.),
            sideways: self.sideways.position,
            lift: self.lift.position.clamp(-0.36, 1.32),
            glass: self.clarity.position.clamp(0., 1.),
            strain: self.strain.position.clamp(-0.16, 0.39),
            wave: (self.wave.position + 0.48 * (speed / 6.).tanh()).tanh(),
            pulse: (self.lift.velocity / 19.).tanh(),
        }
    }
}

impl Liquid {
    pub(crate) fn resting(&self) -> bool {
        self.body
            .as_ref()
            .is_none_or(|body| body.settled && !body.target.held)
    }

    pub fn press(&mut self) {
        self.impulse = true;
        self.release = None;
    }

    pub fn release(&mut self, contact: f32) {
        self.release = Some(contact);
    }

    fn advance(&mut self, target: Target, now: Instant, reduced: bool) -> (Surface, bool) {
        let push = std::mem::take(&mut self.impulse);
        let release = self.release.take();
        let target = if reduced {
            Target {
                sideways: 0.,
                ..target
            }
        } else {
            target
        };
        let body = self.body.get_or_insert_with(|| Body::new(now, target));
        // A sibling can keep repainting this rail. Preserve the timestamp of
        // the last contact sample even on an idle frame. Never lose down/up
        // impulses or the last coalesced pointer position.
        if body.settled && body.target == target && !push && release.is_none() {
            body.time = now;
            return (body.surface(), false);
        }
        if reduced {
            *body = Body::new(now, target);
        } else {
            body.advance(now, target, push, release, self.dynamics);
        }
        body.sample(self.dynamics)
    }

    pub fn frame(&mut self, target: Target, w: &Window, cx: &App) -> Surface {
        self.dynamics = crate::Tuning::current(cx).dynamics;
        let (frame, moving) = self.advance(target, crate::motion::now(), cx.reduce_motion());
        if moving {
            w.request_animation_frame();
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn target(center: f32, held: bool) -> Target {
        Target {
            center,
            length: 68.,
            held,
            sideways: 0.,
        }
    }

    #[test]
    fn a_stationary_hold_can_resume_dragging_after_sibling_repaints() {
        let mut m = Liquid::default();
        let start = Instant::now();
        let held = target(15., true);
        for i in 0..=200 {
            let (s, busy) = m.advance(held, start + Duration::from_millis(i * 10), false);
            assert!(!busy);
            assert_eq!((s.center, s.glass, s.lift), (15., 1., 1.));
        }
        let end = start + Duration::from_millis(2016);
        let (s, busy) = m.advance(target(58., true), end, false);
        assert!(busy && s.center > 15. && s.strain > 0.);
        let (s, busy) = m.advance(held, end, true);
        assert!(!busy && s.center == 15. && s.strain == 0.);
    }

    #[test]
    fn a_tap_between_paints_still_flexes_then_every_mode_sleeps() {
        let mut motion = Liquid::default();
        let now = Instant::now();
        let goal = target(93., false);
        assert!(!motion.advance(goal, now, false).1);
        motion.press();
        assert!(motion.advance(goal, now, false).1);
        let mut at = |ms| motion.advance(goal, now + Duration::from_millis(ms), false);
        let peak = at(40).0;
        assert!(peak.lift > 0.65 && peak.strain > 0.13 && peak.glass > 0.3);
        let compression = at(146).0;
        assert!(compression.lift < -0.2);
        assert!(at(250).0.lift > 0.08);
        let (rest, busy) = at(750);
        assert!(!busy && rest.lift == 0. && rest.strain == 0. && rest.glass == 0.);
    }

    #[test]
    fn motion_survives_a_turn_and_fast_release_at_different_frame_rates() {
        let start = Instant::now();
        for fps in [30, 60, 120] {
            let mut motion = Liquid::default();
            let mut sample = |i: i32, center: f32, held| {
                let time = start + Duration::from_secs_f64(i as f64 / fps as f64);
                motion.advance(target(center, held), time, false).0
            };
            let n = fps / 5;
            sample(0, 10., true);
            let mut end = None;
            for i in 1..=n {
                end = Some(sample(i, 10. + 136. * i as f32 / n as f32, true));
            }
            let end = end.unwrap();
            assert!(
                (131.0..137.).contains(&end.center) && end.strain > 0.21 && end.wave > 0.2,
                "{fps} {end:?}"
            );
            for i in 1..=n {
                let turn = sample(n + i, 146. - 68. * i as f32 / n as f32, true);
                if i == n {
                    assert!(turn.wave < -0.1 && turn.strain < end.strain);
                }
            }
            let released = sample(2 * n, 78., false);
            let bounce = sample(2 * n + fps / 15, 78., false);
            assert!(
                released.center > 78. && bounce.center < 76.,
                "{fps} {bounce:?}"
            );
        }
    }

    #[test]
    fn final_coalesced_move_keeps_momentum_until_snap() {
        let start = Instant::now();
        for fps in [30, 60, 120] {
            let mut m = Liquid::default();
            let sample = |m: &mut Liquid, i: i32, held| {
                let secs = i as f32 / fps as f32;
                m.advance(
                    target(400. * secs, held),
                    start + Duration::from_secs_f32(secs),
                    false,
                )
                .0
            };
            for i in 0..fps / 5 {
                sample(&mut m, i, true);
            }
            m.release(80.);
            let end = sample(&mut m, fps / 5, false);
            assert!((72.0..75.0).contains(&end.center), "{end:?}");
            assert!(m.body.as_ref().unwrap().center.velocity > 370.);
            let rebound = m
                .advance(
                    target(80., false),
                    start + Duration::from_millis(260),
                    false,
                )
                .0;
            assert!(rebound.center > 85. && rebound.center < 90., "{rebound:?}");
        }
    }

    #[test]
    fn reduced_motion_stops_a_swipe_immediately_without_a_new_frame() {
        let mut motion = Liquid::default();
        let now = Instant::now();
        motion.advance(target(0., false), now, false);
        motion.press();
        let goal = Target {
            sideways: 3.,
            ..target(128., true)
        };
        let (s, busy) = motion.advance(goal, now, true);
        assert!(!busy && s.center == 128. && s.lift == 1. && s.glass == 1.);
        assert_eq!((s.wave, s.strain, s.sideways, s.pulse), (0., 0., 0., 0.));
        assert!(!motion.advance(target(128., false), now, true).1);
    }
}
