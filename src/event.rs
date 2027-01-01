//! Event-conditioned contact. [STN] motivates separating onset from sustain.
//! The basis spans log-RMS envelope residuals learned only on training pianos.
use crate::bank::Read;
pub struct Event {
    kind: usize,
    mu: [f32; 16],
    sd: [f32; 16],
    basis: [f32; 150],
    weights: Vec<f32>,
}
#[inline]
fn dense<const O: usize>(x: &[f32], w: &mut &[f32], activate: bool) -> [f32; O] {
    let (a, t) = w.split_at(x.len() * O);
    let (b, t) = t.split_at(O);
    *w = t;
    let mut y = [0.; O];
    y.copy_from_slice(b);
    for (&v, row) in x.iter().zip(a.chunks_exact(O)) {
        for j in 0..O {
            y[j] += v * row[j];
        }
    }
    if activate { y.map(f32::tanh) } else { y }
}
impl Event {
    pub fn load(data: &[u8]) -> Result<Self, String> {
        let mut r = Read(data);
        if r.bytes::<4>()? != *b"PN22" {
            return Err("event header".into());
        }
        let kind = r.int()?;
        let n = match kind {
            1 => 1468,
            2 => 9987,
            3 => 100072,
            4 => 1182,
            _ => return Err("architecture".into()),
        };
        let mu = r.floats::<16>()?;
        let sd = r.floats::<16>()?;
        let basis = if kind == 4 {
            [0.; 150]
        } else {
            r.floats::<150>()?
        };
        if sd.iter().any(|&v| v < 1e-6) || basis.iter().any(|v| v.abs() > 1.) {
            return Err("scale".into());
        }
        let mut weights = Vec::with_capacity(n);
        for _ in 0..n {
            let y = r.half()?;
            if y.abs() > 32. {
                return Err("weight".into());
            }
            weights.push(y);
        }
        if !r.0.is_empty() {
            return Err("excess data".into());
        }
        Ok(Self {
            kind,
            mu,
            sd,
            basis,
            weights,
        })
    }
    pub fn predict(&self, mut x: [f32; 16]) -> [f32; 24] {
        for i in 0..16 {
            x[i] = ((x[i] - self.mu[i]) / self.sd[i]).clamp(-4., 4.);
        }
        let w = &mut &self.weights[..];
        let v = match self.kind {
            1 | 4 => {
                let a = dense::<22>(&x, w, true);
                let b = dense::<22>(&a, w, true);
                let z = dense::<12>(&b, w, true);
                if self.kind == 1 {
                    dense::<24>(&z, w, true)
                } else {
                    let mut v = [0.; 24];
                    v[6..8].copy_from_slice(&dense::<2>(&z, w, true));
                    v
                }
            }
            2 => {
                let a = dense::<81>(&x, w, true);
                let b = dense::<81>(&a, w, true);
                dense::<24>(&b, w, true)
            }
            _ => {
                let a = dense::<296>(&x, w, true);
                let b = dense::<296>(&a, w, true);
                let mut y = dense::<24>(&b, w, false);
                let v = 1. / (1. + (-x[1]).exp());
                let a = 0.24 + 0.08 * v;
                y[0] += a;
                y[1] += a * (0.28 - 0.12 * v);
                y.map(f32::tanh)
            }
        };
        debug_assert!(w.is_empty());
        v
    }
    pub fn envelope(&self, y: &[f32; 24], mode: u8) -> [f32; 26] {
        let mut gains = [1.; 26];
        for i in 0..25 {
            let k = match i {
                0 => 0,
                1 => 1,
                2..=4 => 2,
                5..=9 => 3,
                _ => 4,
            };
            let a = 0.8 * y[k];
            let b = (0..6)
                .map(|j| 2. * y[18 + j] * self.basis[j * 25 + i])
                .sum::<f32>();
            let shape = match mode & 3 {
                1 => a,
                2 => b,
                3 => 0.5 * (a + b),
                _ => 0.,
            };
            let taper = ((25 - i) as f32 / 8.).min(1.);
            gains[i] =
                ((if mode & 8 != 0 { 0.65 } else { 0.70 }) * shape.clamp(-0.55, 0.65) * taper).exp()
        }
        gains
    }
}
