//! Inference per strike. The acoustic grid remains immutable while playing.
use crate::bank::Read;
pub const DEFAULT_SEED: u32 = 710203;
pub type Features = [f32; 24];
pub type Controls = [f32; 8];
pub struct Hammer {
    kind: u8,
    first: Vec<f32>,
    middle: Vec<f32>,
    last: Vec<f32>,
}
fn unpack(r: &mut Read, bit: u8, n: usize) -> Result<Vec<f32>, String> {
    let scale = if bit == 8 { r.float()? } else { 1. };
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let x = match bit {
            32 => r.float()?,
            16 => r.half()?,
            8 => r.bytes::<1>()?[0] as i8 as f32 * scale,
            _ => return Err("precision".into()),
        };
        if x.abs() > 64. {
            return Err("coefficient".into());
        }
        out.push(x)
    }
    Ok(out)
}
fn layer(r: &mut Read, bit: u8, i: usize, o: usize) -> Result<Vec<f32>, String> {
    let mut v = unpack(r, bit, i * o)?;
    v.extend(unpack(r, bit, o)?);
    Ok(v)
}
#[inline]
fn dense<const O: usize>(x: &[f32], weights: &[f32]) -> [f32; O] {
    let (matrix, bias) = weights.split_at(x.len() * O);
    let mut y = [0.; O];
    y.copy_from_slice(bias);
    for (row, &a) in matrix.chunks_exact(O).zip(x) {
        for j in 0..O {
            y[j] += a * row[j]
        }
    }
    y.map(f32::tanh)
}
pub fn prior(x: &Features) -> Controls {
    let m = 0.34 * x[7] - 0.22 * x[8] + 0.08 * x[11] + 0.10 * x[6] * x[1];
    [
        m,
        0.5 * m - 0.25 * x[13],
        0.24 * x[6],
        -0.3 * m + 0.2 * x[13],
        0.12 * (1. - x[1]) - 0.13 * x[0] - 0.16 * x[7],
        0.25 * m - 0.20 * x[13],
        0.2 * x[11] + 0.1 * x[12] * x[5],
        0.18 * x[6] - 0.12 * x[7],
    ]
}
impl Hammer {
    pub fn load(src: &[u8]) -> Result<Self, String> {
        let mut r = Read(src);
        let tag = r.bytes::<4>()?;
        let aux = tag == *b"NHP1"
            || tag == *b"NHP2"
            || tag == *b"NHP3"
            || tag == *b"NHP4"
            || tag == *b"NHP5";
        let wide = tag == *b"NHW1";
        if wide || aux || tag == *b"NHR1" || tag == *b"NHR2" {
            let dual = tag == *b"NHR2";
            if r.bytes::<4>()? != [3, 16, 0, 0] {
                return Err("transition header".into());
            }
            let net = Self {
                kind: if wide {
                    15
                } else if aux {
                    if tag == *b"NHP5" {
                        14
                    } else if tag == *b"NHP4" {
                        13
                    } else if tag == *b"NHP1" {
                        10
                    } else if tag == *b"NHP3" {
                        12
                    } else {
                        11
                    }
                } else if dual {
                    9
                } else {
                    8
                },
                first: layer(&mut r, 16, 24, 8)?,
                last: layer(&mut r, 16, 8, 8)?,
                middle: unpack(
                    &mut r,
                    16,
                    if tag == *b"NHP4" || tag == *b"NHP5" {
                        485
                    } else if aux {
                        509
                    } else if wide {
                        505
                    } else if dual {
                        427
                    } else {
                        218
                    },
                )?,
            };
            if !r.0.is_empty() {
                return Err("transition size".into());
            }
            return Ok(net);
        }
        if tag == *b"NHZ1" || tag == *b"NHA1" {
            let small = tag == *b"NHA1";
            if r.bytes::<4>()? != [3, 16, 0, 0] {
                return Err("solo format".into());
            }
            let net = Self {
                kind: if small { 7 } else { 6 },
                first: layer(&mut r, 16, 24, 8)?,
                last: layer(&mut r, 16, 8, 8)?,
                middle: unpack(&mut r, 16, if small { 209 } else { 417 })?,
            };
            if !r.0.is_empty() {
                return Err("solo size".into());
            }
            return Ok(net);
        }
        if tag == *b"NH08" || tag == *b"NH16" {
            let width = if tag == *b"NH16" { 16 } else { 8 };
            if r.bytes::<4>()? != [3, 16, 0, 0] {
                return Err("student format".into());
            }
            let net = Self {
                kind: if width == 16 { 5 } else { 4 },
                first: layer(&mut r, 16, 24, width)?,
                middle: Vec::new(),
                last: layer(&mut r, 16, width, 8)?,
            };
            if !r.0.is_empty() {
                return Err("student size".into());
            }
            return Ok(net);
        }
        if tag == *b"NHD2" {
            let [version, bits, lo, hi] = r.bytes()?;
            if version != 3 || bits != 15 || lo >= hi || hi > 100 {
                return Err("density range".into());
            }
            let mut plain = [0u8; 1560];
            let mut word = 0u32;
            let mut n = 0;
            for dst in plain.chunks_exact_mut(2) {
                while n < 15 {
                    word |= (r.bytes::<1>()?[0] as u32) << n;
                    n += 8;
                }
                let bits = (word & 0x3fff) | ((word & 0x4000) << 1);
                dst.copy_from_slice(&(bits as u16).to_le_bytes());
                word >>= 15;
                n -= 15;
            }
            if word != 0 {
                return Err("density padding".into());
            }
            let mut p = Read(&plain);
            let first = layer(&mut p, 16, 24, 8)?;
            let last = layer(&mut p, 16, 8, 8)?;
            let mut middle = Vec::with_capacity(558);
            for _ in 0..508 {
                middle.push(p.half()?);
            }
            for _ in 0..48 {
                let v = r.half()?;
                if v.abs() > 64. {
                    return Err("density coefficient".into());
                }
                middle.push(v);
            }
            middle.push(lo as f32 / 100.);
            middle.push((hi - lo) as f32 / 100.);
            if !r.0.is_empty() || !p.0.is_empty() {
                return Err("density length".into());
            }
            return Ok(Self {
                kind: 18,
                first,
                middle,
                last,
            });
        }
        if tag == *b"NHJ2" {
            if r.bytes::<4>()? != [3, 16, 0, 0] {
                return Err("joint header".into());
            }
            let net = Self {
                kind: 17,
                first: layer(&mut r, 16, 24, 8)?,
                last: layer(&mut r, 16, 8, 8)?,
                middle: unpack(&mut r, 16, 209 + 275 + 24)?,
            };
            if !r.0.is_empty() {
                return Err("joint size".into());
            }
            return Ok(net);
        }
        if tag != *b"NH07" {
            return Err("hammer magic".into());
        }
        let [kind, bit, _, _] = r.bytes()?;
        if kind > 3 {
            return Err("hammer type".into());
        }
        let net = Self {
            kind,
            first: layer(&mut r, bit, if kind == 1 { 32 } else { 24 }, 32)?,
            middle: layer(&mut r, bit, 32, 16)?,
            last: layer(&mut r, bit, 16, 8)?,
        };
        if !r.0.is_empty() {
            return Err("hammer size".into());
        }
        Ok(net)
    }
    pub fn infer(&self, x: &Features, memory: &mut Controls) -> Controls {
        if self.kind == 17 || self.kind == 18 {
            let a = dense::<8>(x, &self.first);
            let mut y = dense::<8>(&a, &self.last);
            let (slow, fast) = self.middle.split_at(209);
            let u = ((x[3] - 0.8) * 8.).clamp(0., 1.);
            let weight = u * u * (3. - 2. * u);
            if weight < 1. {
                let (hidden, out) = slow.split_at(200);
                y[0] = dense::<1>(&dense::<8>(x, hidden), out)[0];
            }
            if weight > 0. {
                let (hidden, out) = fast[..299].split_at(275);
                let h = dense::<11>(x, hidden);
                let mut quick = dense::<2>(&h, out);
                if self.kind == 18 && x[4] > fast[347] {
                    let u = ((x[4] - fast[347]) / fast[348]).min(1.);
                    let gain = u * u * (3. - 2. * u);
                    let mut f = [0.; 23];
                    f[..11].copy_from_slice(&h);
                    for (dst, k) in f[11..]
                        .iter_mut()
                        .zip([0, 1, 3, 4, 5, 6, 7, 9, 10, 20, 21, 22])
                    {
                        *dst = x[k];
                    }
                    let adjust = dense::<2>(&f, &fast[299..347]);
                    quick[0] += adjust[0] * gain * 0.01;
                    quick[1] += adjust[1] * gain * 0.03;
                }
                for (i, c) in [0, 4].into_iter().zip(quick) {
                    y[i] = if weight == 1. {
                        c
                    } else {
                        y[i] + weight * (c - y[i])
                    };
                }
            }
            for (r, base) in y.iter_mut().zip(prior(x)) {
                *r = (*r + base).clamp(-1., 1.);
            }
            return y;
        }
        if self.kind == 5 {
            let a = dense::<16>(x, &self.first);
            let mut y = dense::<8>(&a, &self.last);
            for (r, base) in y.iter_mut().zip(prior(x)) {
                *r = (*r + base).clamp(-1., 1.)
            }
            return y;
        }
        if (8..=15).contains(&self.kind) {
            let a = dense::<8>(x, &self.first);
            let mut y = dense::<8>(&a, &self.last);
            let (main, aux) = self.middle.split_at(if (10..=14).contains(&self.kind) {
                427
            } else {
                self.middle.len()
            });
            let (phase, heads) = main.split_at(9);
            let u = ((x[3] - 0.8) * 8.).clamp(0., 1.);
            let weight = u * u * (3. - 2. * u);
            let touch = |w: &[f32]| {
                if self.kind == 15 && w.len() == 287 {
                    // The loader validated 275 first-layer coefficients and 12 output coefficients.
                    let (hidden, out) = w.split_at(275);
                    return dense::<1>(&dense::<11>(x, hidden), out)[0];
                }
                let (hidden, out) = w.split_at(200);
                dense::<1>(&dense::<8>(x, hidden), out)[0]
            };
            if weight > 0. {
                let quick = dense::<1>(&a, phase)[0];
                y[4] = if weight == 1. {
                    quick
                } else {
                    y[4] + weight * (quick - y[4])
                };
            }
            y[0] = if self.kind == 8 {
                touch(heads)
            } else if weight == 0. {
                touch(&heads[..209])
            } else if weight == 1. {
                touch(&heads[209..])
            } else {
                let slow = touch(&heads[..209]);
                slow + weight * (touch(&heads[209..]) - slow)
            };
            if !aux.is_empty() && weight > 0. {
                let v = ((x[1] - 0.6) / 0.3).clamp(0., 1.);
                let gain = if self.kind == 10 {
                    weight
                } else {
                    weight * v * v * (3. - 2. * v)
                };
                if gain > 0. {
                    let d = if self.kind == 14 {
                        let features = [
                            x[0], x[1], x[4], x[5], x[6], x[7], x[21], x[20], x[3], y[2], y[7],
                        ];
                        let (hidden, last) = aux.split_at(48);
                        dense::<2>(&dense::<4>(&features, hidden), last)
                    } else if self.kind == 13 {
                        let features = [
                            x[0], x[1], x[4], x[5], x[6], x[7], x[21], x[20], x[3], x[2], x[10],
                        ];
                        let (hidden, last) = aux.split_at(48);
                        dense::<2>(&dense::<4>(&features, hidden), last)
                    } else if self.kind == 12 {
                        let features = [
                            x[0], x[1], x[4], x[5], x[6], x[7], x[21], x[14], x[15], x[16], x[17],
                            x[18], x[19], x[20], x[3], x[2], x[10],
                        ];
                        let (hidden, last) = aux.split_at(72);
                        dense::<2>(&dense::<4>(&features, hidden), last)
                    } else {
                        let features = [x[0], x[1], x[4], x[5], x[6], x[7], x[21]];
                        let (hidden, last) = aux.split_at(64);
                        dense::<2>(&dense::<8>(&features, hidden), last)
                    };
                    y[0] += d[0] * 0.01 * gain;
                    y[4] += d[1] * 0.05 * gain;
                }
            }
            for (r, base) in y.iter_mut().zip(prior(x)) {
                *r = (*r + base).clamp(-1., 1.);
            }
            return y;
        }
        if self.kind == 4 || self.kind == 6 || self.kind == 7 {
            let a = dense::<8>(x, &self.first);
            let mut y = dense::<8>(&a, &self.last);
            if self.kind == 7 {
                let (hidden, out) = self.middle.split_at(200);
                let features = dense::<8>(x, hidden);
                y[0] = dense::<1>(&features, out)[0];
            } else if self.kind == 6 {
                // Both read-only slices were validated at load time. Fixed arrays
                // stay on the stack. Preserve the seven shared outputs verbatim.
                let (hidden, out) = self.middle.split_at(400);
                let features = dense::<16>(x, hidden);
                y[0] = dense::<1>(&features, out)[0];
            }
            for (r, base) in y.iter_mut().zip(prior(x)) {
                *r = (*r + base).clamp(-1., 1.)
            }
            return y;
        }
        let mut input = [0.; 32];
        input[..24].copy_from_slice(x);
        if self.kind == 1 {
            input[24..].copy_from_slice(memory)
        }
        if self.kind == 0 {
            input[20..22].fill(0.)
        }
        let a = dense::<32>(&input[..if self.kind == 1 { 32 } else { 24 }], &self.first);
        let b = dense::<16>(&a, &self.middle);
        let mut res = dense::<8>(&b, &self.last);
        if self.kind == 3 {
            for (r, base) in res.iter_mut().zip(prior(x)) {
                *r = (*r + base).clamp(-1., 1.)
            }
        }
        if self.kind == 1 {
            *memory = res
        }
        res
    }
}
pub fn latent(seed: u32, pitch: usize, count: u32) -> [f32; 2] {
    // Counter-based sampling per key. A simultaneous chord never consumes
    // the sequence belonging to another pitch.
    let mut s = seed ^ (pitch as u32).wrapping_mul(0x9e3779b9) ^ count.wrapping_mul(0x85ebca6b);
    std::array::from_fn(|_| {
        s ^= s >> 16;
        s = s.wrapping_mul(0x7feb352d);
        s ^= s >> 15;
        s = s.wrapping_mul(0x846ca68b);
        s ^= s >> 16;
        (s >> 8) as f32 / 8388608. - 1.
    })
}

#[cfg(feature = "trace")]
impl Hammer {
    pub fn same_core(&self, other: &Self) -> bool {
        self.first == other.first
            && self.last == other.last
            && self.middle[..508] == other.middle[..508]
    }
}
