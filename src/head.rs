pub struct TouchHead {
    lo: f32,
    accent: Option<[[f32; 6]; 5]>,
    timing: bool,
    w: [f32; 96],
    local: Option<[[f32; 6]; 5]>,
}
impl TouchHead {
    pub fn parse(data: &[u8]) -> Result<(Option<Self>, &[u8]), String> {
        let (accent, timing, data) = if let Some(extra) = data.strip_prefix(b"TCQ1") {
            let mut r = bank::Read(extra);
            let [mode, 103, 5, 6] = r.bytes::<4>()? else {
                return Err("gesture table shape".into());
            };
            if mode > 1 {
                return Err("gesture mode".into());
            }
            let mut weights = [[0.; 6]; 5];
            for v in weights.iter_mut().flatten() {
                *v = r.half()?;
                if !v.is_finite() {
                    return Err("nonfinite accent weight".into());
                }
            }
            if !r.0.starts_with(b"TCO1") {
                return Err("missing regular table".into());
            }
            (Some(weights), mode == 1, r.0)
        } else {
            (None, false, data)
        };
        let (local, data) = if let Some(extra) = data.strip_prefix(b"TCO1") {
            let mut r = bank::Read(extra);
            if r.bytes::<4>()? != [103, 5, 6, 0] {
                return Err("key table shape".into());
            }
            let mut weights = [[0.; 6]; 5];
            for v in weights.iter_mut().flatten() {
                *v = r.half()?;
                if !v.is_finite() {
                    return Err("nonfinite key weight".into());
                }
            }
            if !r.0.starts_with(b"TCF1") {
                return Err("missing touch head".into());
            }
            (Some(weights), r.0)
        } else {
            (None, data)
        };
        let Some(data) = data.strip_prefix(b"TCF1") else {
            return Ok((None, data));
        };
        let mut r = bank::Read(data);
        let [lo, 100, 14, 6] = r.bytes::<4>()? else {
            return Err("shape".into());
        };
        if !matches!(lo, 76 | 90) {
            return Err("threshold".into());
        }
        let mut w = [0.; 96];
        for v in &mut w {
            *v = r.half()?;
            if !v.is_finite() {
                return Err("weight".into());
            }
        }
        if !r.0.starts_with(b"PK22") {
            return Err("base".into());
        }
        Ok((
            Some(Self {
                lo: lo as f32 / 100.,
                w,
                local,
                accent,
                timing,
            }),
            r.0,
        ))
    }
    #[inline]
    pub fn apply(&self, x: &[f32; 24], touch: f32, key: usize, gap_delta: f32) -> f32 {
        if x[3] <= 0.8 || x[4] <= self.lo {
            return touch;
        }
        let smooth = |z: f32| {
            let a = z.min(1.);
            a * a * (3. - 2. * a)
        };
        let g = smooth((x[3] - 0.8) * 8.) * smooth((x[4] - self.lo) / (1. - self.lo));
        let input = [
            x[0], x[1], x[3], x[4], x[5], x[6], x[7], x[8], x[9], x[10], x[20], x[21], x[22],
            touch, 1.,
        ];
        let mut h = [0.; 6];
        for (u, row) in input.iter().zip(self.w.chunks_exact(6)) {
            for i in 0..6 {
                h[i] += u * row[i]
            }
        }
        let mut mixed = [0.; 6];
        let weights = match &self.local {
            Some(rows) if (103..=107).contains(&key) => {
                let regular = &rows[key - 103];
                if let Some(accents) = &self.accent {
                    let ramp = |d: f32| smooth(((d - 4.) * 0.0625).max(0.));
                    let velocity = ramp((x[1] - x[2]).abs() * 127.);
                    let amount = if self.timing {
                        velocity + (1. - velocity) * ramp(gap_delta * 1000.)
                    } else {
                        velocity
                    };
                    let alt = &accents[key - 103];
                    if amount <= 0. {
                        &regular[..]
                    } else if amount >= 1. {
                        &alt[..]
                    } else {
                        for i in 0..6 {
                            mixed[i] = regular[i] + amount * (alt[i] - regular[i]);
                        }
                        &mixed[..]
                    }
                } else {
                    &regular[..]
                }
            }
            _ => &self.w[90..],
        };
        let mut sum = 0.;
        for i in 0..6 {
            sum += h[i].tanh() * weights[i]
        }
        (touch + sum.clamp(-1., 1.) * 0.02 * g).clamp(-1., 1.)
    }
}
