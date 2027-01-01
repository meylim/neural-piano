//! Relative force width and six relative band levels, estimated once per strike.
//! These outputs describe a synthetic contact model, not measured pedal data.
use crate::felt_weights::*;
#[inline]
fn dense<const I: usize, const O: usize>(
    x: &[f32; I],
    weights: &[f32],
    bias: &[f32; O],
) -> [f32; O] {
    let mut y = *bias;
    for (dst, row) in y.iter_mut().zip(weights.chunks_exact(I)) {
        for (a, b) in row.iter().zip(x) {
            *dst = a.mul_add(*b, *dst);
        }
    }
    y
}
pub fn predict(v: f32, n: usize, p: f32, lost: f32) -> [f32; 7] {
    let x = [v, (n - 1) as f32 * 0.5, p, lost].map(|u| 2. * u - 1.);
    let a = dense(&x, &P0, &P1).map(f32::tanh);
    let b = dense(&a, &P2, &P3).map(f32::tanh);
    dense(&b, &P4, &P5).map(|u| p * u)
}
pub fn apply(control: &mut [f32; 24], z: &[f32; 7]) {
    for (row, w) in control.chunks_exact_mut(6).zip([1., 0.8, 0.5, 0.2]) {
        for (gain, level) in row.iter_mut().zip(&z[1..]) {
            let db = level.clamp(-1., 1.) * 2.1 * w;
            *gain = (1. + *gain) * 10f32.powf(db * 0.05) - 1.;
        }
    }
}
