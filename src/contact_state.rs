//! [HAMMER-001] [HAMMER-002] motivate testing a finite impact.
//! This is an analytic control, not a reconstruction of felt force.
//! The bank's first 4 ms segment starts at zero. Multiply by a C1 pulse
//! whose support shortens with speed, leaving the measured second knot intact.
#[derive(Clone, Copy)]
pub struct Contact {
    pub(super) rise: f32,
    pub(super) inv: f32,
    pub(super) colour: f32,
    pub(super) residual: f32,
    pub(super) prev: f32,
    pub(super) last: f32,
    pub slope: f32,
    pub delayed: bool,
    pub gain: [f32; 26],
    pub percept: u8,
    pub(super) post: f32,
    pub pulse: [f32; 13],
}
impl Contact {
    pub const OFF: Self = Self {
        rise: 0.,
        inv: 0.,
        colour: 0.,
        residual: 0.,
        prev: 0.,
        last: 0.,
        slope: 0.,
        delayed: false,
        gain: [1.; 26],
        percept: 0,
        post: 0.,
        pulse: [1.; 13],
    };
    pub fn stretch(&mut self, ratio: f32) {
        self.inv /= ratio;
    }
    pub fn strike(flags: u8, v: f32, soft: f32, midi: usize) -> Self {
        // Alternative 8 tapers the differentiator above the middle register.
        let focus = if flags & 8 != 0 {
            ((84. - midi as f32) / 36.).clamp(0., 1.)
        } else {
            1.
        };
        let top = if flags & 16 != 0 {
            ((midi as f32 - 68.) / 28.).clamp(0., 1.)
        } else {
            0.
        };
        let v = v.clamp(0., 1.);
        let felt = 1. - 0.42 * soft;
        Self {
            rise: if flags & 1 != 0 {
                1.12 * felt * (1. - 0.28 * top)
            } else {
                0.
            },
            inv: 1. / (192. - 48. * v),
            colour: if flags & 2 != 0 {
                0.52 * felt * focus
            } else {
                0.
            },
            residual: if flags & 4 != 0 {
                0.86 * felt * (1. - 0.45 * top)
            } else {
                0.
            },
            prev: 0.,
            last: 0.,
            slope: 0.,
            delayed: false,
            gain: [1.; 26],
            percept: 0,
            post: 0.,
            pulse: [1.; 13],
        }
    }
    #[inline(always)]
    pub fn tint(&mut self, a: f32, b: f32, c: f32, d: f32) {
        self.colour = (self.colour + 0.20 * a + 0.15 * b).clamp(-0.15, 0.82);
        self.residual = (self.residual + 0.50 * c + 0.35 * d).clamp(0., 1.4);
    }
    #[inline(always)]
    pub fn apply<const V: u8>(&mut self, t: usize, tone: f32, noise: f32) -> f32 {
        if t >= 2400 {
            return tone + noise;
        }
        let u = t as f32;
        let s = (1. - u * self.inv).max(0.);
        let envelope = 1. + self.rise * s * s * (3. - 2. * s);
        let fade = (1. - u / 2400.).min(0.75) * (1. / 0.75);
        let tilt = (tone - self.prev) * self.colour;
        self.prev = tone;
        let y = envelope * (tone + noise + fade * (tilt + self.residual * noise));
        if V < 22 {
            return y;
        }
        let diff = y - self.last;
        if self.delayed {
            self.last = y;
            // Preserve first 4 ms and fade the event filter in over 2 ms.
            let ramp = ((u - 192.) * (1. / 96.)).clamp(0., 1.);
            if V >= 26 && t < 192 {
                let j = t >> 4;
                let w = (t & 15) as f32 * (1. / 16.);
                return y * (self.pulse[j] + w * (self.pulse[j + 1] - self.pulse[j]));
            }
            let z = y + ramp * (self.slope * (1. - u / 2400.) * diff);
            if V >= 28 && self.percept != 0 && t < 1152 {
                let d = z - self.post;
                self.post = z;
                let a = (u - 192.) * (1. / 960.);
                let w = 4. * a * (1. - a);
                let delta = match self.percept {
                    2 => -0.11 * d,
                    3 => -0.24 * z - 0.22 * d,
                    _ => -0.22 * d,
                };
                return z + w * w * delta;
            }
            return z;
        }
        let z = y + self.slope * (1. - u / 2400.) * diff;
        self.last = y;
        let i = t / 96;
        let w = (t % 96) as f32 * (1. / 96.);
        z * (self.gain[i] + w * (self.gain[i + 1] - self.gain[i]))
    }
}
