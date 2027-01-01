use super::*;
pub(crate) struct Read<'a>(pub &'a [u8]);
impl Read<'_> {
    pub fn bytes<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let (a, b) = self.0.split_at_checked(N).ok_or("truncated bank")?;
        self.0 = b;
        Ok(a.try_into().unwrap())
    }
    fn skip(&mut self, n: usize) -> Result<(), String> {
        self.0 = self.0.get(n..).ok_or("truncated bank")?;
        Ok(())
    }
    pub fn int(&mut self) -> Result<usize, String> {
        Ok(u32::from_le_bytes(self.bytes()?) as usize)
    }
    pub fn float(&mut self) -> Result<f32, String> {
        let x = f32::from_le_bytes(self.bytes()?);
        if !x.is_finite() {
            return Err("non finite".into());
        }
        Ok(x)
    }
    pub fn half(&mut self) -> Result<f32, String> {
        let v = u16::from_le_bytes(self.bytes()?) as u32;
        let mag = v & 32767;
        if mag >= 31744 {
            return Err("invalid half".into());
        }
        let x = if mag < 1024 {
            mag as f32 / 16777216.
        } else {
            f32::from_bits((mag << 13) + (112 << 23))
        };
        Ok(if v >= 32768 { -x } else { x })
    }
    pub fn floats<const N: usize>(&mut self) -> Result<[f32; N], String> {
        let mut a = [0.; N];
        for x in &mut a {
            *x = self.float()?
        }
        Ok(a)
    }
}
#[repr(align(32))]
pub struct Key {
    pub group: [u8; 40],
    pub sustain: [i8; 8],
    pub c: [f32; 40],
    pub cc: [f32; 40],
    pub ss: [f32; 40],
    pub s: [f32; 40],
    pub color: [f32; 40],
    pub k: usize,
    pub rms: [f32; 5],
    pub level: [f32; 5],
    pub corr: [f32; 4],
    pub trim: [[f32; 127]; 2],
    pub grid: std::borrow::Cow<'static, [u16]>,
    pub uniform: bool,
    pub response: Vec<f32>,
    pub take: Vec<f32>,
    pub tail: [f32; 40],
    pub rr: [[f32; 5]; 2],
    pub indices: [[u8; 6]; 5],
    pub late: Vec<f32>,
    pub damper: [f32; 3],
}
pub struct Bank {
    pub brake: [f32; 193],
    pub keys: Vec<Key>,
    pub times: [usize; 149],
    pub filters: [[f32; 3]; 2],
}
pub fn load<const V: u8>(data: &[u8], extra: &[u8]) -> Result<(Bank, Fdn), String> {
    parse::<V>(data, extra, None)
}
pub(super) fn parse<const V: u8>(
    data: &[u8],
    extra: &[u8],
    backing: Option<&'static [u8]>,
) -> Result<(Bank, Fdn), String> {
    if let Some(full) = backing {
        if full.as_ptr() != data.as_ptr() || full.len() < data.len() {
            return Err("bank origin".into());
        }
    }
    let compact = data.starts_with(b"PN11");
    let solo = compact || data.starts_with(b"PNR7");
    let (data, extra) = if solo {
        if V != 6 || !extra.is_empty() || data.len() != if compact { 9071536 } else { 9596016 } {
            return Err("solo size or version".into());
        }
        data.split_at(data.len() - 242164)
    } else {
        (data, extra)
    };
    let packed = data.starts_with(b"PNR6");
    let mut r = Read(data);
    let modern = V != 4;
    if !(4..=6).contains(&V)
        || r.bytes::<4>()?
            != if compact {
                *b"PN11"
            } else if solo {
                *b"PNR7"
            } else if packed {
                *b"PNR6"
            } else if modern {
                *b"PNH5"
            } else {
                *b"PNH4"
            }
        || r.int()? != 48000
        || r.int()? != 149
    {
        return Err("format".into());
    }
    let mut times = [0; 149];
    for t in &mut times {
        *t = r.int()?
    }
    if times[0] != 0 || times[148] != 432000 || times.windows(2).any(|w| w[1] <= w[0]) {
        return Err("grid".into());
    }
    let fdn = Fdn::load(&mut r)?;
    let mut keys = Vec::with_capacity(88);
    for _ in 0..88 {
        let k = r.int()?;
        if !matches!(k, 24 | 32 | 40) {
            return Err("modes".into());
        }
        let (mut c, mut s, mut color) = ([0.; 40], [0.; 40], [0.; 40]);
        let mut cc = [0.; 40];
        let mut ss = [0.; 40];
        for j in 0..k {
            let f = r.float()?;
            if !(f > 0. && f <= 15000.) {
                return Err("frequency".into());
            }
            color[j] = ((f - 450.) / 1850.).clamp(0., 1.);
            let w = TAU * f / FS;
            c[j] = w.cos();
            cc[j] = (3. * w as f64).cos() as f32;
            ss[j] = (3. * w as f64).sin() as f32;
            s[j] = w.sin()
        }
        let rms = r.floats::<5>()?;
        let corr = r.floats::<4>()?;
        if rms.iter().any(|&v| v <= 1e-8 || v >= 1.)
            || corr.iter().any(|&v| !(-0.86..=1.).contains(&v))
        {
            return Err("rms".into());
        }
        let mut level = [0.; 5];
        for j in 0usize..5 {
            let x = rms[j];
            let sm = x * (rms[j.saturating_sub(1)] * rms[(j + 1).min(4)] / (x * x)).powf(0.035);
            level[j] = if j == 0 {
                sm
            } else {
                sm.max(1.08 * level[j - 1])
            }
        }
        let stride = 2 * k + 2;
        let bytes = 2 * 745 * stride;
        let view = backing
            .filter(|_| compact && cfg!(target_endian = "little"))
            .and_then(|full| {
                let offset = data.len().checked_sub(r.0.len())?;
                let slice = full.get(offset..offset.checked_add(bytes)?)?;
                // SAFETY: slice is an initialized immutable subrange of a single
                // static bank, and u16 accepts every bit pattern. align_to splits
                // off any unaligned prefix and incomplete suffix. Neither the
                // bank nor this shared view can be mutated or freed during play.
                let (prefix, words, suffix) = unsafe { slice.align_to::<u16>() };
                (prefix.is_empty() && suffix.is_empty()).then_some(words)
            });
        let grid = if let Some(words) = view {
            r.skip(bytes)?;
            // Reject invalid exponents and nonzero initial magnitudes. OR
            // reductions let SIMD validate contiguous runs without branch chains.
            let mut invalid = 0u16;
            for velocity in words.chunks_exact(149 * stride) {
                invalid |= velocity[..stride].iter().fold(0u16, |a, &x| a | x) & 0x7fff;
                invalid |= velocity.iter().fold(0u16, |a, &x| a | x) & 0x4000;
            }
            if invalid != 0 {
                return Err("grid value".into());
            }
            std::borrow::Cow::Borrowed(words)
        } else {
            let mut grid = Vec::with_capacity(745 * stride);
            for row in 0..745 {
                let frame = row % 149;
                let words = if compact {
                    stride
                } else if packed {
                    2 * k + if frame <= 44 { 2 } else { 0 }
                } else {
                    2 * k + 6
                };
                if packed && frame <= 57 && modern {
                    r.skip(2 * words)?
                }
                for h in 0..words {
                    let bits = u16::from_le_bytes(r.bytes()?);
                    if (bits & 32767) >= 0x4000 || (frame == 0 && bits & 32767 != 0) {
                        return Err("grid value".into());
                    }
                    if compact || packed || h < 2 * k || h >= 2 * k + 4 {
                        grid.push(bits)
                    }
                }
                if packed && frame > 44 {
                    grid.extend([0, 0]);
                }
                if packed && frame <= 57 && !modern {
                    r.skip(2 * words)?
                }
            }
            std::borrow::Cow::Owned(grid)
        };
        // Preserve the phase reconstruction and rounding of the 37E voice.
        let mut group = [0u8; 40];
        for j in 0..k {
            let f = s[j].atan2(c[j]).abs() * FS / TAU;
            group[j] = [250., 500., 1000., 2000., 4000.].partition_point(|&b| b <= f) as u8;
        }
        keys.push(Key {
            sustain: [0; 8],
            group,
            cc,
            ss,
            c,
            s,
            color,
            k,
            rms,
            corr,
            level,
            trim: [[0.; 127]; 2],
            grid,
            uniform: false,
            response: Vec::with_capacity(30 * k),
            take: Vec::new(),
            tail: [0.; 40],
            rr: [[0.; 5]; 2],
            indices: [[0; 6]; 5],
            late: Vec::new(),
            damper: [0.; 3],
        });
    }
    for key in &mut keys {
        for _ in 0..30 * key.k {
            let v = r.half()?;
            if v.abs() > 9. {
                return Err("response".into());
            }
            key.response.push(10f32.powf(0.68 * v / 20.))
        }
        key.uniform = key
            .response
            .chunks_exact(key.k)
            .all(|row| row.iter().all(|v| *v == row[0]));
    }
    if packed && modern {
        r.skip(89408)?
    }
    if modern {
        for key in &mut keys {
            for j in 0..key.k {
                let a = r.float()?;
                if a <= 0. || a > 5. {
                    return Err("tail".into());
                }
                key.tail[j] = (-a * 0.005).exp()
            }
            key.take.reserve_exact(20 * key.k);
            for _ in 0..20 * key.k {
                let v = r.half()?;
                if v.abs() > 6. {
                    return Err("take".into());
                }
                key.take.push(v)
            }
        }
    }
    for p in 0..2 {
        for key in &mut keys {
            key.trim[p] = r.floats()?;
            if key.trim[p].iter().any(|&v| v <= 0.05 || v >= 20.) {
                return Err("trim".into());
            }
        }
    }
    if packed && !modern {
        r.skip(120736 + 89408)?
    }
    let extra = if packed {
        let ext = r.0;
        r.skip(152756)?;
        if r.0.len() == 89408 {
            r.skip(89408)?
        }
        ext
    } else {
        extra
    };
    if !r.0.is_empty() {
        return Err("bank size".into());
    }
    if V == 6 {
        let mut e = Read(extra);
        if e.bytes::<4>()? != *b"PNX6" {
            return Err("extra".into());
        }
        for (i, key) in keys.iter_mut().enumerate() {
            key.rr = [e.floats()?, e.floats()?];
            if i <= 43 {
                for row in &mut key.indices {
                    *row = e.bytes()?;
                    if row.iter().any(|&j| j as usize >= key.k) {
                        return Err("index".into());
                    }
                }
                key.late.reserve_exact(1680);
                for _ in 0..1680 {
                    key.late.push(e.half()? / 256.)
                }
            }
        }
        let mut curves = [[0.; 3]; 6];
        for a in &mut curves {
            *a = e.floats()?
        }
        let pitches = [24, 33, 43, 55, 62, 69];
        for (i, key) in keys.iter_mut().enumerate() {
            let m = (21 + i).clamp(24, 69);
            let j = pitches.partition_point(|&x| x < m).max(1);
            let w = (m - pitches[j - 1]) as f32 / (pitches[j] - pitches[j - 1]) as f32;
            key.damper = std::array::from_fn(|h| curves[j - 1][h] * (1. - w) + curves[j][h] * w)
        }
        if e.0.len() == 89408 {
            for p in 0..2 {
                for key in &mut keys {
                    key.trim[p] = e.floats()?;
                    if key.trim[p].iter().any(|&v| v <= 0.05 || v >= 20.) {
                        return Err("trim6".into());
                    }
                }
            }
        }
        if !e.0.is_empty() {
            return Err("extra size".into());
        }
    }
    let filters = [6100., 11300.].map(|f| {
        let w = TAU * f / FS;
        let a = w.sin() * 0.19;
        [
            (3. * a / (1. + a)).sqrt(),
            -2. * w.cos() / (1. + a),
            (1. - a) / (1. + a),
        ]
    });
    Ok((
        Bank {
            brake: std::array::from_fn(|i| 10f32.powf(-3. * (i as f32 / 128.).powf(1.65))),
            keys,
            times,
            filters,
        },
        fdn,
    ))
}
