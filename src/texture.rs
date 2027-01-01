//! Offline calibration output for two existing residual bands.
//! 88 keys x 9 velocity knots. The hash detects accidental bank mix-ups.
pub struct Texture {
    tag: u64,
    gains: [[[u8; 2]; 9]; 88],
    enabled: bool,
}
impl Texture {
    pub fn new(bank: &[u8]) -> Self {
        let tag = bank.iter().fold(0xcbf29ce484222325u64, |h, &v| {
            (h ^ v as u64).wrapping_mul(0x100000001b3)
        });
        Self {
            tag,
            gains: [[[128; 2]; 9]; 88],
            enabled: false,
        }
    }
    pub fn load(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        if bytes.len() != 1596 || &bytes[..4] != b"TX09" || bytes[4..12] != self.tag.to_le_bytes() {
            return Err("texture bank or format mismatch");
        }
        if bytes[12..].iter().any(|&v| v < 8) {
            return Err("texture gain out of range");
        }
        for (x, y) in self
            .gains
            .iter_mut()
            .flatten()
            .zip(bytes[12..].chunks_exact(2))
        {
            *x = [y[0], y[1]];
        }
        self.enabled = true;
        Ok(())
    }
    #[inline]
    pub fn get(&self, key: usize, v: f32) -> [f32; 2] {
        if !self.enabled {
            return [1.; 2];
        }
        let q = &self.gains[key - 21];
        let x = v * 8.;
        let i = (x as usize).min(7);
        std::array::from_fn(|b| {
            let decode = |x: u8| x as f32 + 2. * x.saturating_sub(128) as f32;
            let a = decode(q[i][b]);
            (a + (decode(q[i + 1][b]) - a) * (x - i as f32)) / 128.
        })
    }
    pub fn tag(&self) -> u64 {
        self.tag
    }
    #[cfg(debug_assertions)]
    pub fn enabled(&self) -> bool {
        self.enabled
    }
}
#[test]
fn rejects_partial_invalid_and_foreign() {
    let mut a = Texture::new(b"A");
    let mut bytes = [128; 1596];
    bytes[..4].copy_from_slice(b"TX09");
    bytes[4..12].copy_from_slice(&a.tag.to_le_bytes());
    assert!(a.load(&bytes[..100]).is_err());
    assert!(Texture::new(b"B").load(&bytes).is_err());
    bytes[12] = 64;
    a.load(&bytes).unwrap();
    assert_eq!(a.get(21, 0.), [0.5, 1.]);
    assert_eq!(a.get(21, 0.0625), [0.75, 1.]);
    bytes[12] = 0;
    assert!(a.load(&bytes).is_err());
    assert_eq!(a.get(21, 0.), [0.5, 1.]);
    assert_eq!(a.get(108, 1.), [1., 1.]);
}
