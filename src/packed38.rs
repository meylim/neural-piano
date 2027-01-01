//! Borrow the immutable instrument bytes. Validate all row boundaries before play.
const N: usize = 88 * 127;
pub struct Packed<'a, const S: usize> {
    anchors: &'a [u8],
    index: &'a [u8],
    data: &'a [u8],
}
impl<'a, const S: usize> Packed<'a, S> {
    pub fn load(bytes: &'a [u8]) -> Option<Self> {
        if !matches!(S, 4 | 8 | 16) || bytes.get(..4)? != [71, 51, 56, S as u8] {
            return None;
        }
        let (anchors, tail) = bytes[4..].split_at_checked(88 * (128 / S + 1) * 24)?;
        let (index, data) = tail.split_at_checked((N + 1) * 2)?;
        let p = Self {
            anchors,
            index,
            data,
        };
        if p.offset(0) != 0 || p.offset(N) != data.len() {
            return None;
        }
        for i in 0..N {
            if !matches!(p.offset(i + 1).checked_sub(p.offset(i))?, 0 | 6 | 12 | 24) {
                return None;
            }
        }
        Some(p)
    }
    #[inline]
    fn offset(&self, i: usize) -> usize {
        6 * u16::from_le_bytes([self.index[2 * i], self.index[2 * i + 1]]) as usize
    }
    #[inline]
    pub fn row(&self, i: usize) -> Option<[u8; 24]> {
        if i >= N {
            return None;
        }
        let r = &self.data[self.offset(i)..self.offset(i + 1)];
        if r.len() == 24 {
            return r.try_into().ok();
        }
        let v = i % 127;
        let pos = (i / 127 * (128 / S + 1) + v / S) * 24;
        let a = &self.anchors[pos..pos + 48];
        let t = (v % S) as u16;
        let mut y: [u8; 24] = std::array::from_fn(|j| {
            ((a[j] as u16 * (S as u16 - t) + a[j + 24] as u16 * t + (S / 2) as u16) / S as u16)
                as u8
        });
        // Corrections are differences between bytes. Addition modulo 256
        // recovers every valid row, including both endpoints of the range.
        if r.len() == 6 {
            for j in 0..24 {
                y[j] = y[j]
                    .wrapping_add((r[j / 4] >> (2 * (j % 4))) & 3)
                    .wrapping_sub(2)
            }
        } else if r.len() == 12 {
            for j in 0..24 {
                y[j] = y[j]
                    .wrapping_add((r[j / 2] >> (4 * (j % 2))) & 15)
                    .wrapping_sub(8)
            }
        }
        Some(y)
    }
}
