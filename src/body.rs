//! Feed-forward radiation. No output is fed back to strings or FDN.
use super::{FS, TAU};
pub struct Body {
    x: [f32; 8],
    y: [f32; 8],
    c: [f32; 8],
    s: [f32; 8],
    drive: [f32; 8],
    events: [f32; 3],
    seed: u32,
    lp: f32,
    prev: f32,
}
impl Body {
    pub fn new() -> Self {
        let hz = [93., 149., 224., 346., 529., 811., 62., 1280.];
        let seconds = [0.13, 0.10, 0.09, 0.07, 0.058, 0.045, 0.16, 0.04];
        let r = seconds.map(|t| (-1. / (FS * t)).exp());
        Self {
            x: [0.; 8],
            y: [0.; 8],
            c: std::array::from_fn(|j| r[j] * (TAU * hz[j] / FS).cos()),
            s: std::array::from_fn(|j| r[j] * (TAU * hz[j] / FS).sin()),
            drive: r.map(|a| (1. - a) * 0.072),
            events: [0.; 3],
            seed: 951729,
            lp: 0.,
            prev: 0.,
        }
    }
    pub fn touch(&mut self, which: usize, power: f32, mask: u16) {
        if mask & (256 << which) == 0 {
            self.events[which] = (self.events[which] + power).min(0.008)
        }
    }
    pub fn render(&mut self, y: &mut f32, mask: u16) -> f32 {
        let mut mech = 0.;
        if self.events != [0.; 3] {
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 17;
            self.seed ^= self.seed << 5;
            let source = self.seed as i32 as f32 * (1. / 2147483648.);
            self.lp += 0.18 * (source - self.lp);
            mech = self.events[0] * (source - self.lp) * 0.22
                + self.lp * (self.events[1] + self.events[2]);
            for (v, r) in self.events.iter_mut().zip([0.996, 0.9983, 0.9991]) {
                *v *= r;
                if *v < 1.0e-8 {
                    *v = 0.
                }
            }
        }
        let board = if mask & 64 == 0 { *y } else { 0. };
        let frame = if mask & 128 == 0 { *y * 0.68 } else { 0. };
        let input = [board, board, board, board, board, board, frame, frame];
        let mut sum = 0.;
        let mut side = 0.;
        for j in 0..8 {
            let u = self.x[j];
            self.x[j] =
                u * self.c[j] - self.y[j] * self.s[j] + self.drive[j] * (input[j] + mech * 12.);
            self.y[j] = u * self.s[j] + self.y[j] * self.c[j];
            sum += self.x[j];
            side += if j % 2 == 0 { self.y[j] } else { -self.y[j] };
        }
        let slope = *y - self.prev;
        self.prev = *y;
        *y += sum + 0.40 * mech;
        if mask & 2048 == 0 {
            side * 0.75 + slope * 0.057
        } else {
            0.
        }
    }
}
#[test]
fn ringdown() {
    let mut b = Body::new();
    b.touch(0, 0.01, 0);
    b.touch(1, 0.01, 0);
    b.touch(2, 0.01, 0);
    let mut last = 1.;
    for i in 0..192000 {
        let mut x = if i == 0 { 1. } else { 0. };
        let side = b.render(&mut x, 0);
        assert!(x.is_finite() && side.is_finite());
        last = x.abs() + side.abs()
    }
    assert!(last < 1.0e-9);
}
