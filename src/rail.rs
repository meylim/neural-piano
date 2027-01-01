//! Experimental curved lift, selective rail capture and hammer displacement.
//! Controller coordinates are not calibrated distance measurements.
pub fn lift(p: f32, mode: u8) -> f32 {
    if mode & 1 == 0 {
        return p;
    }
    let depth = if mode & 8 != 0 { 0.8 } else { 0.48 };
    p * (1. - depth * (1. - p).powi(4))
}
pub fn shift(p: f32, v: f32, mode: u8) -> f32 {
    if mode & 4 == 0 {
        return p;
    }
    // Strong blows deform the felt further. Keep the two endpoints fixed.
    p + p * (1. - p) * (0.48 - 0.64 * v)
}
