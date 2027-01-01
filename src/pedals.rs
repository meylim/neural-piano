//! Grand action. Parameters are provisional mechanical hypotheses.
//! Sostenuto latches damper positions, not individual voice slots.
use super::smooth;
#[derive(Clone, Copy, Default)]
pub struct Action {
    pub sustain: f32,
    pub shift: f32,
    pub middle: bool,
    pub captured: u128,
    pub moving: bool,
}
impl Action {
    pub fn latched(&self, m: usize) -> bool {
        (21..90).contains(&m) && self.captured & (1u128 << (m - 21)) != 0
    }
    pub fn latch(&mut self, down: bool, pressed: &[bool; 80], lift: f32) {
        if down == self.middle {
            return;
        }
        self.middle = down;
        self.captured = 0;
        if down {
            for (i, key) in pressed[..69].iter().enumerate() {
                if *key || lift >= 0.88 {
                    self.captured |= 1u128 << i;
                }
            }
        }
    }
    pub fn step(&mut self, lift: &mut f32, shift: &mut f32, n: usize) {
        let move_to = |v: &mut f32, d: f32, ms: f32| {
            let step = n as f32 / (48. * ms);
            *v = if (d - *v).abs() <= step {
                d
            } else {
                *v + step.copysign(d - *v)
            };
        };
        move_to(
            lift,
            self.sustain,
            if self.sustain > *lift { 21. } else { 32. },
        );
        move_to(shift, self.shift, 46.);
        self.moving = *lift != self.sustain || *shift != self.shift;
    }
}
pub fn depth(m: usize, p: f32) -> f32 {
    if m >= 90 {
        return 1.;
    }
    let r = ((m as f32 - 55.) / 35.).clamp(-1., 1.);
    let x = (p + 0.035 * r * 4. * p * (1. - p)).clamp(0., 1.);
    0.6 * x + 0.4 * smooth(x)
}
#[derive(Clone, Copy)]
pub struct Shift {
    pub felt: f32,
    pub imbalance: f32,
    pub energy: [f32; 3],
}
impl Shift {
    pub const ZERO: Self = Self {
        felt: 0.,
        imbalance: 0.,
        energy: [1., 0., 0.],
    };
    pub fn new(m: usize, p: f32) -> Self {
        Self::edge(m, p, 1.)
    }
    pub fn edge(m: usize, p: f32, limit: f32) -> Self {
        let n = if m < 30 {
            1
        } else if m < 45 {
            2
        } else {
            3
        };
        let felt = smooth(p);
        let miss = if n == 1 {
            0.
        } else {
            limit * smooth(((p - 0.31) / 0.67).clamp(0., 1.))
        };
        let mut energy = [0.; 3];
        for e in &mut energy[..n] {
            *e = 1. / n as f32
        }
        let transfer = energy[0] * miss;
        energy[0] -= transfer;
        if n > 1 {
            for e in &mut energy[1..n] {
                *e += 0.57 * transfer / (n - 1) as f32
            }
        }
        Self {
            felt,
            imbalance: miss,
            energy,
        }
    }
    pub fn shape(self, color: f32, mode: usize, seconds: f32) -> f32 {
        if self.felt == 0. && self.imbalance == 0. {
            return 1.;
        }
        let color = color.clamp(-1., 1.);
        let beat = if mode < 4 && self.imbalance > 0. {
            let w = std::f32::consts::TAU * (0.62 + mode as f32 * 0.19);
            1. - 0.051 * self.imbalance * (1. - (w * seconds).cos())
        } else {
            1.
        };
        (1. - self.felt * (0.14 + 0.34 * color)) * beat
    }
}
