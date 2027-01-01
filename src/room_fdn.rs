use super::*;
use bank::Read;
struct Line {
    a: Vec<f32>,
    i: usize,
    low: f32,
    dc: f32,
    ny: f32,
    off: f32,
    on: [f32; 2],
    l: f32,
    r: f32,
    f: f32,
    phase: f32,
}
pub struct Fdn {
    lines: Vec<Line>,
    fir: [f32; 257],
    hist: [f32; 514],
    pos: usize,
    d1: [f32; 253],
    d2: [f32; 431],
    clock: u64,
    wet: f32,
    alpha: f32,
}
fn random(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn allpass<const N: usize>(x: f32, b: &mut [f32; N], i: usize) -> f32 {
    let slot = &mut b[i % N];
    let y = -0.55 * x + *slot;
    *slot = x + 0.55 * y;
    y
}
impl Fdn {
    pub fn load(r: &mut Read) -> Result<Self, String> {
        if r.bytes::<4>()? != *b"1NDF" || r.int()? != 16 {
            return Err("fdn".into());
        }
        let mut delays = [0; 16];
        for d in &mut delays {
            *d = r.int()?;
            if !(8..=48000).contains(d) {
                return Err("delay".into());
            }
        }
        let [lo, hi, dry, smooth, db] = r.floats()?;
        if lo.min(hi).min(dry).min(smooth) <= 0. || db.abs() > 60. || r.int()? != 7 {
            return Err("decay".into());
        }
        let eq = r.floats::<7>()?;
        if eq.iter().any(|x| x.abs() > 80.) {
            return Err("eq".into());
        }
        let centers = [88.9, 176.8, 353.6, 707.1, 1414.2, 2828.4, 5656.9];
        let mag: [f32; 257] = std::array::from_fn(|b| {
            let f = b as f32 * FS / 512.;
            let j = centers.partition_point(|&c| c < f).clamp(1, 6);
            let t = ((f - centers[j - 1]) / (centers[j] - centers[j - 1])).clamp(0., 1.);
            10f32.powf((eq[j - 1] * (1. - t) + eq[j] * t) / 20.)
        });
        let fir = std::array::from_fn(|t| {
            let ph = 3.14159265358979 * (t as f64 - 128.);
            let mut sum = mag[0] as f64;
            for (j, &v) in mag.iter().enumerate().take(256).skip(1) {
                sum += 2.
                    * v as f64
                    * (2. * 3.14159265358979 * j as f64 * (t as f64 - 128.) / 512.).cos()
            }
            sum += mag[256] as f64 * ph.cos();
            (sum / 512.) as f32 * (0.5 - 0.5 * (2. * 3.1415926 * t as f32 / 256.).cos())
        });
        let (mut s, mut q) = (12345, 777);
        let lines = delays
            .into_iter()
            .enumerate()
            .map(|(j, d)| {
                let gain = |t: f32| 10f32.powf(-3. * d as f32 / (FS * t));
                let off = gain(dry);
                let l = if random(&mut s) & 65536 != 0 {
                    0.25
                } else {
                    -0.25
                };
                let f = 0.05 + 0.2 * ((random(&mut q) >> 8) & 65535) as f32 / 65535.;
                let phase = TAU * ((random(&mut q) >> 8) & 65535) as f32 / 65535.;
                Line {
                    a: vec![0.; d],
                    i: 0,
                    low: 0.,
                    dc: off,
                    ny: off,
                    off,
                    on: [gain(lo), gain(hi)],
                    l,
                    r: if j % 2 == 0 { l } else { -l },
                    f,
                    phase,
                }
            })
            .collect();
        Ok(Self {
            lines,
            fir,
            hist: [0.; 514],
            pos: 0,
            d1: [0.; 253],
            d2: [0.; 431],
            clock: 0,
            wet: 10f32.powf(db / 20.),
            alpha: 1. - (-1. / (smooth * 1e-3 * FS)).exp(),
        })
    }
    // The read head is at cursor+0..3, including the interpolation endpoint.
    // No sample in this batch can observe a write from an earlier frame if
    // len+3 <= delay. Retain the scalar path for short or nonstandard lines.
    pub fn batch(&mut self, input: &[f32], pedal: f32, room: &mut [[f32; 2]]) {
        let len = input.len();
        assert_eq!(room.len(), len);
        if len < 8 || self.lines.iter().any(|l| l.a.len() < len + 3) {
            for (dst, &x) in room.iter_mut().zip(input) {
                *dst = self.sample(x, pedal);
            }
            return;
        }
        let mut feed = [0.; 128];
        let mut time = [0.; 128];
        for (i, &sample) in input.iter().enumerate() {
            let (x, t) = self.excite(sample);
            feed[i] = x;
            time[i] = t;
        }
        let mut total = [0.; 128];
        let mut values = [[0.; 128]; 16];
        room.fill([0.; 2]);
        // Split the interpolator from the eight independent feedback filters.
        // Every input is read before the first write to the delay lines.
        for (group, lines) in self.lines.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            let mut rd = [[0f32; 8]; 128];
            let mut dc = lines.each_ref().map(|l| l.dc);
            let mut ny = lines.each_ref().map(|l| l.ny);
            let mut low = lines.each_ref().map(|l| l.low);
            let dc_target = lines.each_ref().map(|l| l.off + pedal * (l.on[0] - l.off));
            let ny_target = lines.each_ref().map(|l| l.off + pedal * (l.on[1] - l.off));
            for (j, line) in lines.iter().enumerate() {
                let hz = TAU * line.f;
                let n = line.a.len();
                for t in 0..len {
                    let offset = 2.5 * (0.5 + 0.5 * (hz * time[t] + line.phase).sin());
                    let i = offset as usize;
                    let frac = offset - i as f32;
                    let p = line.i + t + i;
                    let p = if p >= n { p - n } else { p };
                    let next = if p + 1 == n { 0 } else { p + 1 };
                    let sample = line.a[p] * (1. - frac) + line.a[next] * frac;
                    rd[t][j] = sample;
                    room[t][0] += line.l * sample;
                    room[t][1] += line.r * sample;
                }
            }
            for t in 0..len {
                let mut row = [0.; 8];
                for j in 0..8 {
                    dc[j] += self.alpha * (dc_target[j] - dc[j]);
                    ny[j] += self.alpha * (ny_target[j] - ny[j]);
                    let k = ny[j] / dc[j].max(1e-9);
                    let a = (1. - k) / (1. + k);
                    low[j] = (1. - a) * rd[t][j] + a * low[j];
                    row[j] = dc[j] * low[j];
                }
                for j in 0..8 {
                    values[group * 8 + j][t] = row[j];
                    total[t] += row[j];
                }
            }
            for j in 0..8 {
                lines[j].dc = dc[j];
                lines[j].ny = ny[j];
                lines[j].low = low[j];
            }
        }

        for (line, vs) in self.lines.iter_mut().zip(&values) {
            let cut = len.min(line.a.len() - line.i);
            let (head, tail) = line.a.split_at_mut(line.i);
            for (dst, t) in tail[..cut].iter_mut().zip(0..cut) {
                *dst = vs[t] - total[t] * 0.125 + feed[t] * 0.25
            }
            for (dst, t) in head[..len - cut].iter_mut().zip(cut..len) {
                *dst = vs[t] - total[t] * 0.125 + feed[t] * 0.25
            }
            line.i += len;
            if line.i >= line.a.len() {
                line.i -= line.a.len();
            }
        }
        for frame in room {
            *frame = [self.wet * frame[0], self.wet * frame[1]];
        }
    }

    #[inline]
    fn excite(&mut self, input: f32) -> (f32, f32) {
        let p = self.pos;
        self.hist[p] = input;
        self.hist[p + 257] = input;
        self.pos = if p == 0 { 256 } else { p - 1 };
        let history = &self.hist[p..p + 257];
        let mut sum = [0.; 8];
        for i in (0..256).step_by(8) {
            for j in 0..8 {
                sum[j] += history[i + j] * self.fir[i + j]
            }
        }
        let x = sum.into_iter().sum::<f32>() + history[256] * self.fir[256];
        let k = self.clock as usize;
        let x = allpass(allpass(x, &mut self.d1, k), &mut self.d2, k);
        let time = self.clock as f32 / FS;
        self.clock += 1;
        (x, time)
    }
    pub fn sample(&mut self, input: f32, pedal: f32) -> [f32; 2] {
        let (x, time) = self.excite(input);
        let (mut l, mut r, mut total) = (0., 0., 0.);
        let mut v = [0.; 16];
        for (line, val) in self.lines.iter_mut().zip(&mut v) {
            line.dc += self.alpha * (line.off + pedal * (line.on[0] - line.off) - line.dc);
            line.ny += self.alpha * (line.off + pedal * (line.on[1] - line.off) - line.ny);
            let offset = 2.5 * (0.5 + 0.5 * (TAU * line.f * time + line.phase).sin());
            let i = offset as usize;
            let frac = offset - i as f32;
            let n = line.a.len();
            let j = line.i + i;
            let j = if j >= n { j - n } else { j };
            let next = if j + 1 == n { 0 } else { j + 1 };
            let rd = line.a[j] * (1. - frac) + line.a[next] * frac;
            let k = line.ny / line.dc.max(1e-9);
            let a = (1. - k) / (1. + k);
            line.low = (1. - a) * rd + a * line.low;
            *val = line.dc * line.low;
            total += *val;
            l += line.l * rd;
            r += line.r * rd;
        }
        for (line, val) in self.lines.iter_mut().zip(v) {
            line.a[line.i] = val - total * 0.125 + x * 0.25;
            line.i += 1;
            if line.i == line.a.len() {
                line.i = 0
            }
        }
        [self.wet * l, self.wet * r]
    }
}
impl Fdn {
    pub fn clear(&mut self) {
        self.hist.fill(0.);
        self.pos = 0;
        self.d1.fill(0.);
        self.d2.fill(0.);
        self.clock = 0;
        for l in &mut self.lines {
            l.a.fill(0.);
            l.i = 0;
            l.low = 0.;
            l.dc = l.off;
            l.ny = l.off;
        }
    }
}
