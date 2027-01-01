//! Immutable contiguous modal commands for integer MIDI. No shared mutable state.
use super::{bank::Bank, voice::Voice};
#[cfg(feature = "packed")]
type Pair = [[u8; 3]; 2];
#[cfg(not(feature = "packed"))]
type Pair = [f32; 2];

#[cfg(feature = "packed")]
fn decode(x: [u8; 3]) -> f32 {
    i32::from_le_bytes([0, x[0], x[1], x[2]]) as f32 * (1.0 / 4294967296.0)
}
#[cfg(feature = "packed")]
fn encode(x: f32) -> [u8; 3] {
    let [a, b, c, _] = ((x * 16777216.) as i32).to_le_bytes();
    let code = [a, b, c];
    assert_eq!(decode(code).to_bits(), x.to_bits());
    code
}
pub(crate) struct Modal {
    base: [usize; 88],
    rows: Vec<Pair>,
}
impl Modal {
    pub fn new(bank: &Bank, enabled: bool) -> Self {
        let mut s = Self {
            base: [0; 88],
            rows: Vec::new(),
        };
        if !enabled {
            return s;
        }
        let count = bank.keys.iter().map(|k| k.k * 127).sum();
        s.rows.reserve_exact(count);
        for (i, key) in bank.keys.iter().enumerate() {
            s.base[i] = s.rows.len();
            for v in 1..=127 {
                let mut a = Voice::EMPTY;
                a.prepare_modal(key, i + 21, v as f32 / 127.);
                for &pair in a.modal_row(key.k) {
                    #[cfg(feature = "packed")]
                    let pair = pair.map(encode);
                    s.rows.push(pair)
                }
            }
        }
        assert_eq!(s.rows.len(), count);
        s
    }
    #[inline]
    pub fn fetch(&self, m: usize, v: f32, out: &mut [[f32; 2]]) -> bool {
        let n = (v * 127. + 0.5) as usize;
        if self.rows.is_empty() || !(1..=127).contains(&n) || v != n as f32 / 127. {
            return false;
        }
        let start = self.base[m - 21] + (n - 1) * out.len();
        let data = &self.rows[start..start + out.len()];
        #[cfg(feature = "packed")]
        for (dst, src) in out.iter_mut().zip(data) {
            *dst = src.map(decode)
        }
        #[cfg(not(feature = "packed"))]
        out.copy_from_slice(data);
        true
    }
    pub fn bytes(&self) -> usize {
        self.rows.capacity() * std::mem::size_of::<Pair>() + std::mem::size_of::<Self>()
    }
}
