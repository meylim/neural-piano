//! Experimental nonlinear impact. Dimensionless relative mode, no force in newtons.
//! A Cayley rotation conserves x²+u². Releasing the unilateral constraint
//! and subsequent velocity losses cannot increase that energy.
use crate::field26::*;
#[inline]
fn advance(x: f32, u: f32, rate: f32) -> (f32, f32) {
    let h = rate * (1. + 0.54 * x.max(0.));
    let f = 2. * h / (1. + h * h);
    let c = 1. - h * f;
    (
        (c * x + f * u).max(0.),
        (c * u - f * x) * if u > 0. { 0.994 } else { 0.959 },
    )
}
fn infer(s: [f32; 16]) -> [f32; 2] {
    let mut z = [
        2. * s[0] - 1.,
        2. * s[1] - 1.,
        4. * s[1] * (1. - s[1]),
        s[0] * s[1],
        0.,
        0.,
        0.,
        0.,
    ];
    for i in 0..4 {
        z[i + 4] = ((s[i + 2] - MU[i]) / SD[i]).clamp(-4., 4.);
    }
    let mut a = C;
    for i in 0..8 {
        let mut f = B[i];
        for j in 0..8 {
            f += z[j] * W[i * 8 + j];
        }
        let val = f.tanh();
        a[0] += U[i] * val;
        a[1] += U[i + 8] * val;
    }
    a.map(f32::tanh)
}
pub fn envelope(mode: u8, s: [f32; 16], soft: f32, motion: f32) -> [f32; 13] {
    if mode == 10 {
        let a = ((96. - (21. + s[0] * 87.)) / 24.).clamp(0., 1.);
        return WIN.map(|z| 1. + 0.56 * a * z);
    }
    if mode == 7 {
        return WIN.map(|a| 1. + 0.64 * a);
    }
    if mode != 9 && mode != 6 {
        return [1.; 13];
    }
    let m = s[0];
    let v = s[1];
    let [gain, offset] = if mode == 9 { infer(s) } else { [1., 0.] };
    let rate = (0.09 + 0.033 * v + 0.027 * m) * (1. + 0.18 * offset) * (1. - 0.08 * soft);
    let mut u = ((0.38 + 0.62 * v) * (1. - 0.16 * soft) - 0.07 * motion).clamp(0., 1.);
    let mut x = 0.;
    let mut out = [1.; 13];
    let alpha = if mode == 9 { 0.58 } else { 0.75 };
    for i in 1..12 {
        (x, u) = advance(x, u, rate);
        out[i] = 1. + 0.64 * gain * (alpha * x * x + (1. - alpha) * WIN[i]);
    }
    out
}
#[test]
fn passive_contact_and_fixed_endpoints() {
    for key in 21..=108 {
        for vel in 1..=127 {
            let mut s = [0.; 16];
            s[0] = (key - 21) as f32 / 87.;
            s[1] = vel as f32 / 127.;
            for mode in [0, 6, 7, 9, 10] {
                for soft in [0., 1.] {
                    let y = envelope(mode, s, soft, 2. * soft - 1.);
                    assert_eq!((y[0], y[12]), (1., 1.));
                    assert!(y.iter().all(|a| (0.359..=1.641).contains(a)));
                }
            }
            let (mut x, mut u) = (0., s[1]);
            for _ in 0..64 {
                let e = x * x + u * u;
                (x, u) = advance(x, u, 0.07 + 0.16 * s[0]);
                assert!(x * x + u * u <= e + 0.000001);
            }
        }
    }
}
