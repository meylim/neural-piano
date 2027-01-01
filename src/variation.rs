//! Conditional field estimated from paired VCSL takes. Degrees of freedom
//! are deliberately shared across outputs. The independent model is an
//! offline statistical control and is never part of the production signal.
use crate::{cov24::L, hammer};
#[derive(Clone, Copy, Default)]
pub struct Memory([f32; 6]);
impl Memory {
    pub fn hit(&mut self, seed: u32, m: usize, n: u32, v: f32, gap: f32, mode: u8) -> [f32; 6] {
        if n == 0 || mode == 0 {
            self.0 = [0.; 6];
            return [0.; 6];
        }
        let proximity = ((3. - gap) * 0.5).clamp(0., 1.);
        if proximity == 0. {
            self.0 = [0.; 6];
            return [0.; 6];
        }
        // Independent latent coordinates, not independent timbre changes.
        // Four uniforms per coordinate approximate a bounded normal.
        let rho = if mode == 1 {
            0.
        } else {
            0.44 * (-gap / 0.38).exp()
        };
        let white = (1. - rho * rho).sqrt();
        for j in 0..6 {
            let k = seed.wrapping_add((j as u32 + 1).wrapping_mul(0x632be5ab));
            let [a, b] = hammer::latent(k, m, n);
            let [c, d] = hammer::latent(k ^ 0xb72435a1, m, n);
            self.0[j] = rho * self.0[j] + white * 0.8660254 * (a + b + c + d);
        }
        let u = ((m as f32 - 32.) / 32.).clamp(0., 2.);
        let w = ((v - 0.14) / 0.38).clamp(0., 2.);
        let i = (u as usize).min(1);
        let k = (w as usize).min(1);
        let (u, w) = (u - i as f32, w - k as f32);
        let mut out = [0.; 6];
        let mut l = 0;
        for (r, value) in out.iter_mut().enumerate() {
            for j in 0..=r {
                let base = 21 * (3 * i + k) + l;
                let lo = L[base] + w * (L[base + 21] - L[base]);
                let hi = L[base + 63] + w * (L[base + 84] - L[base + 63]);
                *value += (lo + u * (hi - lo)) * self.0[j];
                l += 1;
            }
        }
        let strength = match mode {
            3 => 0.5,
            4 => 1.5,
            _ => 1.,
        } * proximity;
        let scale = [0.13, 0.42, 0.11, 0.52, 0.25, 0.15];
        let cap = [0.85, 0.7, 1., 0.12, 0.55, 0.52];
        std::array::from_fn(|j| (out[j] * scale[j] * strength).clamp(-cap[j], cap[j]))
    }
}
