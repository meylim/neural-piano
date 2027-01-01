//! Measured partials with stochastic residual, 48 kHz. No allocation after loading.
use crate::bank::Read;
use std::f32::consts::TAU;
const K: usize = 24;
const N: usize = 28;
const T: usize = 41;
const POLY: usize = 48;
struct Region {
    key: u8,
    vel: u8,
    take: u16,
    hz: [f32; K],
    phase: [f32; K],
    grid: [[f32; N]; T],
}
#[derive(Clone, Copy)]
struct Sound {
    active: bool,
    key: u8,
    down: bool,
    idx: usize,
    pos: usize,
    knot: usize,
    x: [f32; K],
    y: [f32; K],
    c: [f32; K],
    s: [f32; K],
    amp: [f32; N],
    inc: [f32; N],
    gain: f32,
    pan: f32,
    pole: [f32; 3],
    seed: u32,
    release: f32,
}
impl Sound {
    const ZERO: Self = Self {
        active: false,
        key: 0,
        down: false,
        idx: 0,
        pos: 0,
        knot: 0,
        x: [0.; K],
        y: [0.; K],
        c: [0.; K],
        s: [0.; K],
        amp: [0.; N],
        inc: [0.; N],
        gain: 0.,
        pan: 0.,
        pole: [0.; 3],
        seed: 1,
        release: 1.,
    };
}
pub struct Instrument {
    kind: usize,
    times: [usize; T],
    regions: Vec<Region>,
    voices: [Sound; POLY],
    pedal: f32,
    serial: u32,
    trem: f32,
    soft: f32,
    pick: f32,
    mute: f32,
    bend: f32,
    legato: bool,
}
impl Instrument {
    pub fn load(data: &[u8]) -> Result<Self, String> {
        let mut r = Read(data);
        if &r.bytes::<4>()? != b"INS1" {
            return Err("magic".into());
        }
        let kind = r.int()?;
        let count = r.int()?;
        if kind > 9
            || !(1..=4096).contains(&count)
            || r.int()? != T
            || r.0.len() != 4 * T + count * (4 + 4 * (2 * K + N * T))
        {
            return Err("layout".into());
        }
        let mut times = [0; T];
        for t in &mut times {
            *t = r.int()?;
        }
        if times[0] != 0 || times[T - 1] > 480000 || times.windows(2).any(|w| w[1] <= w[0]) {
            return Err("time".into());
        }
        let mut regions = Vec::with_capacity(count);
        for _ in 0..count {
            let [key, vel] = r.bytes()?;
            let take = u16::from_le_bytes(r.bytes()?);
            let hz = r.floats::<K>()?;
            let phase = r.floats::<K>()?;
            if key > 127
                || !(1..=127).contains(&vel)
                || hz.iter().any(|&x| !(1.0..=20000.).contains(&x))
                || phase.iter().any(|&x| x.abs() > 5000.)
            {
                return Err("mode".into());
            }
            let mut grid = [[0.; N]; T];
            for g in &mut grid {
                *g = r.floats()?;
                if g.iter().any(|&x| !(0.0..=100.).contains(&x)) {
                    return Err("level".into());
                }
            }
            regions.push(Region {
                key,
                vel,
                take,
                hz,
                phase,
                grid,
            });
        }
        Ok(Self {
            kind,
            times,
            regions,
            voices: [Sound::ZERO; POLY],
            pedal: 0.,
            serial: 0,
            trem: 0.,
            soft: 0.,
            pick: 0.,
            mute: 0.,
            bend: 0.,
            legato: false,
        })
    }
    pub fn clear(&mut self) {
        for a in &mut self.voices {
            a.active = false;
        }
        self.serial = 0;
        self.trem = 0.;
        self.bend = 0.;
        self.pedal = 0.;
        self.legato = false;
        self.pick = 0.;
        self.mute = 0.;
        self.soft = 0.;
    }
    pub fn midi(&mut self, [st, key, val]: [u8; 3]) {
        if key > 127 || val > 127 {
            return;
        }
        match st & 240 {
            128 => self.off(key as usize),
            144 => self.on(key as usize, val as f32 / 127.),
            176 if key == 120 || key == 123 => self.clear(),
            176 => self.cc(key, val),
            224 => self.cc(119, val),
            _ => (),
        }
    }
    pub fn active(&self) -> usize {
        self.voices.iter().filter(|a| a.active).count()
    }
    pub fn pedal(&mut self, p: f32) {
        self.pedal = p.clamp(0., 1.);
    }
    pub fn cc(&mut self, c: u8, x: u8) {
        if self.kind >= 6 {
            if c == 74 {
                self.pick = x as f32 / 127.;
            }
            if c == 71 {
                self.mute = x as f32 / 127.;
            }
        }
        if (3..=5).contains(&self.kind) {
            match c {
                74 => self.pick = x as f32 / 127.,
                71 => self.mute = x as f32 / 127.,
                68 => self.legato = x >= 64,
                119 => {
                    self.bend = (x as f32 - 64.) / 32.;
                    for a in &mut self.voices {
                        if a.active {
                            let r = &self.regions[a.idx];
                            let ratio = 2f32.powf((a.key as f32 - r.key as f32 + self.bend) / 12.);
                            for j in 0..K {
                                let f = ratio * r.hz[j];
                                (a.s[j], a.c[j]) = (TAU * f / 48000.).sin_cos();
                                if f >= 22000. {
                                    a.x[j] = 0.;
                                    a.y[j] = 0.;
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if c == 67 {
            self.soft = x as f32 / 127.
        }
        if c == 64 {
            self.pedal(x as f32 / 127.)
        }
    }
    pub fn off(&mut self, m: usize) {
        for a in &mut self.voices {
            if a.key as usize == m {
                a.down = false
            }
        }
    }
    pub fn on(&mut self, m: usize, v: f32) {
        if m > 127 || !v.is_finite() {
            return;
        }
        if v <= 0. {
            self.off(m);
            return;
        }
        let v = v.min(1.);
        let serial = self.serial;
        self.serial = serial.wrapping_add(1);
        let mut best = u32::MAX;
        let mut idx = 0;
        let mut n = 0;
        for (i, r) in self.regions.iter().enumerate() {
            let score = 256 * r.key.abs_diff(m as u8) as u32
                + r.vel.abs_diff((127. * v).round() as u8) as u32;
            if score < best {
                idx = i;
                best = score;
                n = 1;
            } else if score == best
                && r.key == self.regions[idx].key
                && r.vel == self.regions[idx].vel
            {
                n += 1;
            }
        }
        if n > 1 {
            let b = &self.regions[idx];
            idx = self
                .regions
                .iter()
                .enumerate()
                .filter(|(_, r)| r.key == b.key && r.vel == b.vel)
                .nth((serial % n) as usize)
                .unwrap()
                .0;
        }
        let linked = self.legato && self.voices.iter().any(|a| a.active && a.down);
        if linked {
            for a in &mut self.voices {
                a.down = false;
            }
        }
        let r = &self.regions[idx];
        let ratio = 2f32.powf((m as f32 - r.key as f32 + self.bend) / 12.);
        let i = self
            .voices
            .iter()
            .position(|a| !a.active)
            .unwrap_or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, a)| (!a.down, a.pos))
                    .unwrap()
                    .0
            });
        let a = &mut self.voices[i];
        *a = Sound::ZERO;
        a.active = true;
        a.key = m as u8;
        a.down = true;
        a.idx = idx;
        a.seed = (serial.wrapping_mul(747796405) ^ (m as u32 * 12347) ^ r.take as u32) | 1;
        a.gain = (0.004 + 0.050 * v * v.sqrt()) * (1. - 0.18 * self.soft);
        if linked {
            a.gain *= 0.81;
        }
        a.pan = ((m as f32 - 60.) / 180.).clamp(-0.25, 0.25);
        for j in 0..K {
            let f = ratio * r.hz[j];
            let (s, c) = (TAU * f / 48000.).sin_cos();
            a.c[j] = c;
            a.s[j] = s;
            if f < 21400. {
                let (y, x) = (r.phase[j] + 0.012 * ((a.seed >> 8) % 11) as f32).sin_cos();
                let g = 1. - self.soft * 0.35 * (f / 4000.).min(1.);
                let g = if self.kind >= 6 {
                    let radial = (j as f32 + 1.).sqrt() * self.pick;
                    g * (0.7 + 0.3 * (radial * 3.8317).cos())
                        * (1. + 0.2 * self.pick * (f / 2600.).min(1.))
                } else if (3..=5).contains(&self.kind) {
                    let order = r.hz[j] / (440. * 2f32.powf((r.key as f32 - 69.) / 12.));
                    let comb = (std::f32::consts::PI * order * (0.08 + 0.29 * self.pick))
                        .sin()
                        .abs();
                    let dull =
                        (0.60 * self.mute + if linked { 0.46 } else { 0. }) * (f / 3400.).min(1.);
                    g * (1. + self.pick * (comb - 0.7)) * (1. - dull).max(0.12)
                } else {
                    g
                };
                a.x[j] = x * g;
                a.y[j] = y * g;
            }
        }
    }
    pub fn render(&mut self, out: &mut [[f32; 2]]) {
        out.fill([0.; 2]);
        for a in &mut self.voices {
            if !a.active {
                continue;
            }
            let r = &self.regions[a.idx];
            let damp = if self.mute > 0. && self.kind >= 3 {
                (-1. / (48000. * (0.023 + 0.35 * (1. - self.mute)))).exp()
            } else if self.kind >= 6 {
                1.
            } else if !a.down && self.pedal < 0.98 {
                (-1. / (48000.
                    * ((if self.kind == 5 {
                        0.42
                    } else if self.kind == 4 {
                        0.029
                    } else {
                        0.048
                    }) + 0.68 * self.pedal.powi(3))))
                .exp()
            } else {
                1.
            };
            for frame in out.iter_mut() {
                if a.pos == self.times[a.knot] {
                    if a.knot == T - 1 {
                        a.active = false;
                        break;
                    }
                    a.amp = r.grid[a.knot];
                    a.knot += 1;
                    let step = 1. / (self.times[a.knot] - a.pos) as f32;
                    for j in 0..N {
                        a.inc[j] = (r.grid[a.knot][j] - a.amp[j]) * step;
                    }
                }
                let mut sums = [0.; 8];
                for j in 0..K {
                    sums[j % 8] = a.x[j].mul_add(a.amp[j], sums[j % 8]);
                    let x = a.x[j];
                    a.x[j] = x.mul_add(a.c[j], -a.y[j] * a.s[j]);
                    a.y[j] = x.mul_add(a.s[j], a.y[j] * a.c[j]);
                }
                let mut q = a.seed;
                q ^= q << 13;
                q ^= q >> 17;
                q ^= q << 5;
                a.seed = q;
                let white = q as i32 as f32 * 8.06549e-10;
                let mut prev = 0.;
                let mut z = sums.iter().sum::<f32>();
                let tone = z;
                for j in 0..3 {
                    let p = &mut a.pole[j];
                    *p += [0.0572, 0.1995, 0.5068][j] * (white - *p);
                    z += (*p - prev) * [5.83, 4.21, 2.65][j] * a.amp[K + j];
                    prev = *p;
                }
                z += (white - prev) * 1.77 * a.amp[K + 3];
                if self.kind >= 6 {
                    z = tone + (z - tone) * (1. + 0.55 * self.pick);
                }
                for j in 0..N {
                    a.amp[j] += a.inc[j];
                }
                a.pos += 1;
                a.release *= damp;
                if a.release < 0.0001 {
                    a.active = false;
                    break;
                }
                z *= a.release * a.gain;
                if self.kind == 0 {
                    z /= 1. + 0.48 * z.abs()
                } else if self.kind == 1 {
                    z += 0.42 * z * z / (1. + z.abs());
                    z /= 1. + 1.3 * z.abs()
                }
                frame[0] += z * (1. - a.pan);
                frame[1] += z * (1. + a.pan);
            }
        }
        if self.kind == 2 {
            for y in out {
                let v = 0.11 * self.trem.sin();
                self.trem += TAU * 4.7 / 48000.;
                if self.trem >= TAU {
                    self.trem -= TAU
                }
                y[0] *= 0.94 + v;
                y[1] *= 0.94 + 0.72 * v;
            }
        }
    }
}
