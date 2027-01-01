pub struct Observer {
    history: bool,
    w: [f32; 136],
}
impl Observer {
    pub fn parse(b: &[u8]) -> Result<(Option<Self>, &[u8]), String> {
        let Some(data) = b.strip_prefix(b"TCL1") else {
            return Ok((None, b));
        };
        let mut r = bank::Read(data);
        let [mode, 76, 15, 8] = r.bytes::<4>()? else {
            return Err("shape".into());
        };
        if mode > 1 {
            return Err("mode".into());
        }
        let mut w = [0.; 136];
        for v in &mut w {
            *v = r.half()?;
            if !v.is_finite() {
                return Err("weight".into());
            }
        }
        if !r.0.starts_with(b"TCF1") {
            return Err("core".into());
        }
        Ok((
            Some(Self {
                history: mode == 1,
                w,
            }),
            r.0,
        ))
    }
    #[inline]
    pub fn apply(&self, x: &[f32; 24], past: &[f32; 5]) -> f32 {
        if x[3] <= 0.8 || x[4] <= 0.76 {
            return x[6];
        }
        let smooth = |z: f32| {
            let a = z.min(1.);
            a * a * (3. - 2. * a)
        };
        let gain = smooth((x[3] - 0.8) * 8.) * smooth((x[4] - 0.76) / 0.24);
        let p = if self.history { *past } else { [0.; 5] };
        let input = [
            x[0], x[1], x[3], x[4], x[5], x[6], x[7], x[9], x[10], x[22], p[0], p[1], p[2], p[3],
            p[4], 1.,
        ];
        let mut h = [0.; 8];
        for (u, row) in input.iter().zip(self.w.chunks_exact(8)) {
            for i in 0..8 {
                h[i] += u * row[i]
            }
        }
        let mut sum = 0.;
        for i in 0..8 {
            sum += h[i].tanh() * self.w[128 + i]
        }
        (x[6] + sum.clamp(-1., 1.) * 0.015 * gain).clamp(-1., 1.)
    }
}
