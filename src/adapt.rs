//! PNC24. Robust fit to within-key velocity contrasts. See transfer25.py.
//! Freeze edge values to avoid steep gain changes in the tails.
#[inline]
pub fn gain(m: usize, v: f32, mode: u8) -> f32 {
    if mode == 0 || !(41..89).contains(&m) {
        return 1.;
    }
    if mode != 1 {
        return 1.;
    }
    // Projection of the fitted contrasts onto admissible velocity steps.
    // Interpolate linear gain for hosts sending fractional velocities.
    let z = (v * 127. - 36.).clamp(0., 54.);
    let i = (z as usize).min(53);
    let g = &crate::gain25::G[m - 41];
    let a = g[i] as f32;
    (a + (z - i as f32) * (g[i + 1] as f32 - a)) * (1. / 32768.)
}
