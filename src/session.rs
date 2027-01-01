//! One immutable instrument image shared by all sessions.
use crate::{Engine, packed38::Packed};
pub type E = Engine<30>;
#[cfg(feature = "k")]
pub const MODE: &str = "K / W stereo + key memory";
#[cfg(feature = "bt")]
pub const MODE: &str = "V39BT / calibrated sustain";
#[cfg(not(any(feature = "k", feature = "bt")))]
pub const MODE: &str = "CX-36H / reference";
#[repr(align(16))]
struct Image([u8; 9071892]);
static BANK: Image = Image(*include_bytes!("../assets/banks/Meta.pn11"));
#[cfg(feature = "bt")]
pub const SUSTAIN: &[u8; 704] = include_bytes!("../assets/profiles/Meta-time.bin");
pub fn open() -> Result<(E, Packed<'static, 8>), String> {
    let t = Packed::load(include_bytes!("../assets/packed/Meta-8.bin")).ok_or("Meta table")?;
    #[allow(unused_mut)]
    let mut e = E::embedded(&BANK.0, include_bytes!("../assets/selected.nh"))?;
    #[cfg(feature = "k")]
    {
        let bytes: &[u8; 352] = include_bytes!("../assets/profiles/W-Meta.bin");
        e.stereo = true;
        for (pair, src) in e.field.iter_mut().zip(bytes.chunks_exact(4)) {
            for (g, t) in pair.iter_mut().zip(src.chunks_exact(2)) {
                *g = i16::from_le_bytes([t[0], t[1]]) as f32 / (32767. * 0.5011872);
            }
        }
    }
    #[cfg(feature = "bt")]
    e.load_sustain(SUSTAIN);
    Ok((e, t))
}
#[inline]
pub fn hit(e: &mut E, t: &Packed<8>, m: usize, v: usize) {
    if !(21..=108).contains(&m) || !(1..=127).contains(&v) {
        return;
    }
    e.next_shape = Some(
        t.row((m - 21) * 127 + v - 1)
            .unwrap()
            .map(|u| (u as f32 - 85.) / 170.),
    );
    e.on(m, v as f32 / 127.);
}
#[inline]
pub fn message(e: &mut E, t: &Packed<8>, [s, m, v]: [u8; 3]) {
    if m > 127 || v > 127 {
        return;
    }
    match (s & 240, v) {
        (144, 0) | (128, _) if (21..=108).contains(&m) => e.off(m as usize),
        (144, _) => hit(e, t, m as usize, v as usize),
        (176, _) if matches!(m, 64 | 66 | 67 | 120 | 123) => e.midi([s, m, v]),
        _ => (),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_and_pedal() {
        let (mut e, t) = open().unwrap();
        for row in 0..88 * 127 {
            assert!(t.row(row).is_some());
        }
        for note in [20, 109] {
            message(&mut e, &t, [144, note, 100]);
        }
        assert_eq!(e.active(), 0);
        for note in [21, 60, 108] {
            message(&mut e, &t, [144, note, 74]);
        }
        let mut b = [[0.; 2]; 128];
        e.render(&mut b);
        assert!(b.iter().flatten().all(|x| x.is_finite()));
        assert!(b.iter().flatten().any(|x| x.abs() > 1e-6));
        for cc in [64, 66, 67] {
            message(&mut e, &t, [176, cc, 63]);
        }
        message(&mut e, &t, [176, 120, 0]);
        assert_eq!(e.active(), 0);
    }
}
