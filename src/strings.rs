//! Reduced-order unison, one complex state per string in a rotating frame.
//! The existing modal bank supplies the carriers and most of the decay.
use super::{FS, TAU, pedals, rates};
#[derive(Clone, Copy)]
pub struct Unison {
    x: [f32; 3],
    y: [f32; 3],
    n: usize,
    pub rate: f32,
    pub prev: f32,
    mask: u16,
    exc: f32,
}
impl Unison {
    pub const OFF: Self = Self {
        x: [0.; 3],
        y: [0.; 3],
        n: 0,
        rate: 0.,
        prev: 1.,
        mask: 0,
        exc: 0.,
    };
    pub fn start(m: usize, p: f32, mask: u16, velocity: f32) -> Self {
        Self::edge(m, p, mask, velocity, 1.)
    }
    pub fn edge(m: usize, p: f32, mask: u16, velocity: f32, limit: f32) -> Self {
        if mask & 1 != 0 {
            return Self::OFF;
        }
        let s = pedals::Shift::edge(m, p, limit);
        let n = if m < 30 {
            1
        } else if m < 45 {
            2
        } else {
            3
        };
        let mut x = s.energy.map(f32::sqrt);
        let power = x.iter().map(|u| u * u).sum::<f32>();
        for a in &mut x {
            *a /= power.sqrt()
        }
        Self {
            x,
            y: [0.; 3],
            n,
            rate: if mask & 2 == 0 { rates::HZ[m - 21] } else { 0. },
            prev: 1.,
            mask,
            exc: velocity,
        }
    }
    // Asymmetry redistributes excitation while conserving unit initial energy.
    pub fn excite(&mut self, strike: f32, phase: f32) {
        if self.n < 2 {
            return;
        }
        let mut power = 0.;
        for i in 0..self.n {
            let side = 2. * i as f32 / (self.n - 1) as f32 - 1.;
            self.x[i] *= 1. + side * (0.24 * strike + 0.035 * phase);
            power += self.x[i] * self.x[i];
        }
        let inv = power.sqrt().recip();
        for x in &mut self.x {
            *x *= inv;
        }
    }
    #[cfg(test)]
    pub fn energy(&self) -> f32 {
        (0..3)
            .map(|i| self.x[i] * self.x[i] + self.y[i] * self.y[i])
            .sum()
    }
    // P is the orthogonal projector onto the in-phase bridge direction.
    // Scale and rotate Pz and attenuate (I-P)z. The symmetric off-diagonal
    // entries allow either string to drive its neighbours, including an
    // initially unstruck one. Both eigenvalue magnitudes stay below unity.
    pub fn step(&mut self, frames: usize, end: usize) -> f32 {
        if self.n == 0 {
            return 1.;
        }
        let dt = frames as f32 / FS;
        let a = TAU * self.rate * dt * if self.n == 2 { 0.5 } else { 1. };
        let (s, c) = a.sin_cos();
        let mut mx = 0.;
        let mut my = 0.;
        for i in 0..self.n {
            let spin = if self.n == 1 {
                0.
            } else if i == 0 {
                -s
            } else if i == self.n - 1 {
                s
            } else {
                0.
            };
            let cos = if self.n == 1 || (self.n == 3 && i == 1) {
                1.
            } else {
                c
            };
            let u = self.x[i] * cos - self.y[i] * spin;
            let v = self.x[i] * spin + self.y[i] * cos;
            self.x[i] = u;
            self.y[i] = v;
            mx += u;
            my += v;
        }
        mx /= self.n as f32;
        my /= self.n as f32;
        let slow = (-0.16 * dt).exp();
        let fast = if self.mask & 8 == 0 {
            (-0.88 * dt).exp()
        } else {
            slow
        };
        let slow = if self.mask & 4 != 0 { fast } else { slow };
        let (s, c) = if self.mask & 4 == 0 {
            (dt * 1.35).sin_cos()
        } else {
            (0., 1.)
        };
        let ax = fast * (c * mx - s * my);
        let ay = fast * (s * mx + c * my);
        for i in 0..self.n {
            self.x[i] = slow * (self.x[i] - mx) + ax;
            self.y[i] = slow * (self.y[i] - my) + ay;
        }
        let coherent = ((ax * ax + ay * ay) * self.n as f32).sqrt().min(1.);
        let time = end as f32 / FS;
        let window = (time * 12.).min(1.) * ((5. - time) * 0.5).clamp(0., 1.);
        let ratio = 1. + window * (0.033 + 0.024 * self.exc) * (coherent - (-0.88 * time).exp());
        self.prev = ratio;
        ratio
    }
}

#[test]
fn neural_strike_preserves_energy() {
    for m in 21..=108 {
        for s in [0., 0.5, 1.] {
            for a in [-0.3, 0., 0.3] {
                let mut u = Unison::start(m, s, 0, 1.);
                u.excite(a, -1.);
                assert!((u.energy() - 1.).abs() < 1e-5);
                if m >= 30 && s == 1. {
                    assert!(u.x[0].abs() < 1e-6);
                }
            }
        }
    }
}
