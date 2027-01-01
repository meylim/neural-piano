use super::*;
#[derive(Clone)]
#[repr(align(32))]
pub struct Voice {
    pub contact_shape: contact::Contact,
    pub protect: bool,
    pub field: [f32; 2],
    pub texture: [f32; 2],
    pub variation: [f32; 2],
    attack: [[f32; 2]; 40],
    spectrum: [[f32; 6]; 4],
    shaped: bool,
    re: [f32; 40],
    ph: [[f32; 40]; 4],
    im: [f32; 40],
    env: [f32; 86],
    step: [f32; 86],
    z: [[f32; 2]; 2],
    g: [f32; 2],
    v: f32,
    open: f32,
    pub motion: u8,
    lift: f32,
    sampled: f32,
    history: f32,
    driven: bool,
    stopped: bool,
    ramp: f32,
    increment: f32,
    left: u16,
    area: f32,
    since: u32,
    mark: u32,
    blend: f32,
    repeat: f32,
    shift: pedals::Shift,
    lp: f32,
    bright: f32,
    edge: f32,
    noise_mem: [f32; 2],
    seed: u32,
    layer: usize,
    pub pitch: usize,
    pub down: bool,
    pub pos: usize,
    tick: usize,
    release: f64,
    pub speed: f64,
    hit: f32,
    ctl: [f32; 8],
    next: [f32; 80],
    pub strings: strings::Unison,
    treble_end: usize,
    brake: f32,
    soft_stop: f32,
    loss: f32,
    contact: usize,
    damper: f32,
    pub linear_rail: bool,
    pub gradual: u8,
    ratio: f32,
}
impl Voice {
    pub const EMPTY: Self = Self {
        contact_shape: contact::Contact::OFF,
        protect: true,
        field: [0., 1.],
        texture: [1.; 2],
        variation: [0.; 2],
        attack: [[0.; 2]; 40],
        spectrum: [[0.; 6]; 4],
        shaped: false,
        re: [1.; 40],
        ph: [[0.; 40]; 4],
        im: [0.; 40],
        env: [0.; 86],
        step: [0.; 86],
        z: [[0.; 2]; 2],
        g: [0.; 2],
        v: 0.,
        open: 0.,
        motion: 0,
        lift: 0.,
        sampled: 0.,
        history: 1.,
        driven: false,
        stopped: false,
        ramp: 1.,
        increment: 0.,
        left: 0,
        area: 0.,
        since: 0,
        mark: 0,
        blend: 0.,
        repeat: 0.,
        shift: pedals::Shift::ZERO,
        lp: 0.,
        bright: 0.,
        edge: 0.,
        noise_mem: [0.; 2],
        seed: 1,
        layer: 0,
        pitch: 0,
        down: false,
        pos: 0,
        tick: 0,
        release: 1.,
        speed: 0.,
        hit: 1.,
        ctl: [0.; 8],
        next: [0.; 80],
        strings: strings::Unison::OFF,
        treble_end: usize::MAX,
        brake: 1.,
        soft_stop: 0.,
        loss: 1.,
        contact: 0,
        damper: 0.,
        linear_rail: false,
        gradual: 0,
        ratio: 1.,
    };
    // Laboratory only. Values are additive deviations from a unit multiplier.
    pub fn shape(&mut self, _key: &Key, factors: &[f32; 24]) {
        self.shaped = factors.iter().any(|&v| v != 0.);
        for (row, src) in self.spectrum.iter_mut().zip(factors.chunks_exact(6)) {
            row.copy_from_slice(src);
        }
    }
    #[inline]
    fn delta(&self, pos: usize) -> [f32; 6] {
        let (i, t) = match pos {
            0..=192 => return self.spectrum[0],
            193..=576 => (0, (pos - 192) as f32 / 384.),
            577..=1344 => (1, (pos - 576) as f32 / 768.),
            1345..=3072 => (2, (pos - 1344) as f32 / 1728.),
            3073..=7199 => return self.spectrum[3].map(|a| a * ((7200 - pos) as f32 / 4128.)),
            _ => return [0.; 6],
        };
        std::array::from_fn(|b| {
            self.spectrum[i][b] + t * (self.spectrum[i + 1][b] - self.spectrum[i][b])
        })
    }
    #[cfg(feature = "modal")]
    pub fn prepare_modal(&mut self, key: &Key, m: usize, v: f32) {
        self.pitch = m;
        self.v = v;
        self.excite(key, true);
    }
    #[cfg(feature = "modal")]
    pub fn modal_row(&self, n: usize) -> &[[f32; 2]] {
        &self.attack[..n]
    }
    #[cfg(feature = "modal")]
    pub fn cached_excite(&mut self, key: &Key, on: bool, table: &crate::modal38::Modal) {
        if !on || !table.fetch(self.pitch, self.v, &mut self.attack[..key.k]) {
            self.excite(key, on);
            return;
        }
        let mut strike = 0.;
        for j in 0..4 {
            strike += self.attack[j][0] * 0.25
        }
        self.strings.excite(strike, self.ctl[2]);
    }
    pub fn excite(&mut self, key: &Key, on: bool) {
        use crate::weights::*;
        if !on {
            self.attack = [[0.; 2]; 40];
            // V31 ablation. Keep phase-driven unison redistribution with zero modal correction.
            self.strings.excite(0., self.ctl[2]);
            return;
        }
        let mut strike = 0.;
        for j in 0..key.k {
            let input = [
                (self.pitch - 21) as f32 / 87.,
                self.v,
                j as f32 / 40.,
                key.color[j],
                key.s[j],
                key.c[j],
                (key.rms[0] * 20.).min(1.),
                (key.rms[4] * 10.).min(1.),
            ];
            let mut q = D;
            for i in 0..8 {
                let mut h = B[i];
                for l in 0..8 {
                    h = W[8 * i + l].mul_add(input[l], h);
                }
                let h = h.tanh();
                q[0] += h * U[i];
                q[1] += h * U[i + 8];
            }
            self.attack[j] = q.map(|x| (0.24 * x.tanh()).exp() - 1.);
            if j < 4 {
                strike += self.attack[j][0] * 0.25;
            }
        }
        self.strings.excite(strike, self.ctl[2]);
    }
    pub fn transfer(&mut self, scale: f32) {
        self.g[0] *= scale;
        self.g[1] *= scale;
    }
    pub fn control(&mut self, c: [f32; 8], offset: f32, mask: u8) {
        let t = smooth(((self.pitch as f32 - 92.) / 13.).clamp(0., 1.));
        self.bright = if mask & 32 == 0 { t } else { 0. };
        self.lp = if mask & 64 == 0 { 0.45 * t } else { 0. };
        self.edge = if mask & 128 == 0 { t } else { 0. };
        self.repeat += offset;
        self.ctl = c;
    }
    pub fn shift(&mut self, m: usize, p: f32, mask: u8) {
        self.shift_edge(m, p, mask, 1.);
    }
    pub fn shift_edge(&mut self, m: usize, p: f32, mask: u8, limit: f32) {
        if m >= 90 && mask & 64 == 0 {
            // The undamped treble cannot be stopped by key release.
            // Suppress late room/noise-floor oscillations on the modal grid.
            self.treble_end = 48 * (5600 - 90 * (m - 90));
        }
        self.shift = pedals::Shift::edge(m, p, limit);
        let gain = if mask & 2 != 0 {
            1.
        } else {
            self.shift.energy.iter().sum::<f32>().sqrt()
        };
        if mask & 4 != 0 {
            self.shift.imbalance = 0.
        }
        if mask & 1 != 0 {
            self.shift.felt = 0.;
        }

        self.g[0] *= gain;
        self.g[1] *= gain;
    }
    pub fn state(&self, k: usize) -> (f32, f32, f32) {
        let mut re = 0.;
        let mut im = 0.;
        let mut e = 0.;
        let amp = self.brake.min(self.loss);
        for j in 0..4 {
            let a = self.env[j];
            let b = self.env[k + j];
            re += self.re[j] * a - self.im[j] * b;
            im += self.re[j] * b + self.im[j] * a;
            e += a * a + b * b;
        }
        (re * amp, im * amp, e.sqrt() * amp)
    }
    #[inline]
    pub fn feedback(&self, k: usize, mode: u8) -> f32 {
        if mode == 0 {
            return self.residual();
        }
        if self.pos == 0 {
            return 0.;
        }
        let y = self.re[0] * self.env[k] + self.im[0] * self.env[0];
        if mode == 1 {
            y * (self.release as f32).max(0.) * self.loss
        } else {
            y * self.brake.min(self.loss)
        }
    }
    pub fn residual(&self) -> f32 {
        // Vitesse signée approchée de la corde au prochain impact.
        let k = if self.pitch < 48 {
            40
        } else if self.pitch < 73 {
            32
        } else {
            24
        };
        if self.pos == 0 {
            return 0.;
        }
        (self.re[0] * self.env[k] + self.im[0] * self.env[0])
            * (self.release as f32).max(0.)
            * self.loss
    }
    pub fn start<const V: u8>(
        &mut self,
        key: &Key,
        m: usize,
        v: f32,
        serial: u32,
        p: f32,
        repeat: f32,
    ) {
        *self = Self::EMPTY;
        self.v = v;
        self.pitch = m;
        self.down = true;
        self.open = p;
        self.lift = p;
        self.sampled = p;
        self.repeat = repeat;
        self.seed = serial
            .wrapping_mul(2654435761)
            .wrapping_add(m as u32)
            .max(1);
        let z = ((v - 0.14) / 0.19).clamp(0., 4.);
        let j = (z as usize).min(3);
        self.layer = j;
        let w = z - j as f32;
        let q = smooth(smooth(w));
        let u = if V == 4 {
            q
        } else {
            q * (0.36 + 0.64 * q * (3. - 2. * q))
        };
        let u = if V >= 6 {
            0.38 * u + 0.62 * smooth(u)
        } else {
            u
        };
        self.blend = u;
        let lo = key.level[j];
        let hi = key.level[j + 1];
        let gain =
            lo * (hi / lo).powf(0.91 * u + 0.09 * w) * (v / 0.14).min(1.) * (v / 0.90).max(1.);
        let index = (127. * v - 1.).clamp(0., 126.);
        let i = (index as usize).min(125);
        let level = |a: &[f32; 127]| a[i] + (a[i + 1] - a[i]) * (index - i as f32);
        let trim = level(&key.trim[0]) * (1. - p) + level(&key.trim[1]) * p;
        let norm = trim * gain / (1. - 2. * u * (1. - u) * (1. - key.corr[j])).sqrt();
        self.g = [norm * (1. - u) / key.rms[j], norm * u / key.rms[j + 1]];
        if V >= 6 && repeat != 0. {
            let rr = |idx: usize| key.rr[idx][j] * (1. - u) + key.rr[idx][j + 1] * u;
            self.hit = 10f32.powf(
                (0.95 - 0.44 * rr(1))
                    * repeat
                    * ((1. - u) * key.rr[0][j].abs() + u * key.rr[0][j + 1].abs())
                    / 20.,
            );
            self.repeat *= 1. + 0.42 * (1. - rr(1)).clamp(0., 1.5);
        }
    }
    // Integrate the actual CC64 trajectory only at movement events.
    // Positions are relative to the voice, bounded by the bank lifetime.
    pub fn track(&mut self, p: f32) {
        if self.motion >= 4 {
            if !self.stopped && self.lift != p {
                self.lift = p;
                self.driven = true;
                self.left = 0;
            }
            return;
        }
        if self.motion >= 2 {
            self.area += (self.pos as u32 - self.since) as f32 * self.lift;
            self.since = self.pos as u32;
        }
        self.lift = p;
    }
    #[inline]
    fn advance_lift(&mut self) {
        if self.motion == 0 || self.motion >= 4 {
            return;
        }
        let now = self.pos as u32;
        let mut next = self.lift;
        if self.motion >= 2 {
            if self.since != self.mark && now > self.mark {
                let area = self.area + (now - self.since) as f32 * self.lift;
                next = (area / (now - self.mark) as f32).clamp(0., 1.);
            }
            self.area = 0.;
            self.mark = now;
            self.since = now;
        }
        self.open = next;
    }
    pub fn damp<const V: u8>(&mut self, p: f32) {
        // Once a released string meets its damper, retain the previous
        // coupling endpoint. Repedaling may arrest loss, not undo it.
        if V >= 30 && self.motion == 3 && !self.down && p < 1. {
            self.motion = 0;
        }
        if V >= 30 && self.motion >= 4 && !self.down && p < 1. {
            self.stopped = true;
        }
        let age = 72usize.saturating_sub(self.pitch);
        if V == 4 {
            if p == 0. && self.speed == 0. {
                self.speed = (1. / (FS * (0.12 + 0.0013 * age as f32))) as f64
            }
            return;
        }
        let loss = ((0.88 - self.release) / 0.53).clamp(0., 1.)
            * (self.speed * 48000. * 0.22).clamp(0., 1.);
        let contact = 1. - p as f64 * (1. - loss * loss * (3. - 2. * loss));
        if V >= 6 {
            // Au-dessus de la position partielle la vibration résiduelle reste libre.
            // En dessous, l'étouffoir finit par immobiliser la corde.
            let d = p * 127. / 64.;
            self.damper = if V >= 8 && d < 1. && !(V >= 27 && self.linear_rail) {
                1. + (1. - d).powi(2) * 3.2 * smooth((d * 3.).min(1.))
            } else if d <= 1. {
                1.
            } else {
                ((1. - p) * 127. / 63.).powi(2)
            };
            self.ratio = 0.;
            self.speed =
                ((1. - d).max(0.) as f64).powi(3) / (48000. * (0.12 + 0.0013 * age as f64));
            if V >= 8 {
                let pressure = (1. - d).max(0.) as f64;
                let scale = 48000. * (0.12 + 0.0013 * age as f64);
                // Continuous pressure-dependent brake. Full lift holds the
                // surviving vibration at its current level, never restores loss.
                self.speed = pressure.powi(3) * pressure.sqrt() / scale;
                self.soft_stop = smooth((6. * d).min(1.));
                if V >= 27 && self.gradual != 0 {
                    self.soft_stop = 0.;
                    self.speed = pressure * pressure / scale;
                    // Gain loss only. Neither released energy nor the contact clock is reset.
                    let q = 1. - p;
                    self.damper = match self.gradual {
                        2 => (2.6 * q * (1. - p * p)).min(1.),
                        // Factored 1 - 5p^4 + 4p^5 stays nonnegative close to full lift.
                        3 => (q * q * (1. + p * (2. + p * (3. + 4. * p)))).min(1.),
                        _ => q * (1. - p * p),
                    };
                }
            } else if p > 0. && self.release < 0.7 {
                self.speed = self
                    .speed
                    .max(contact.powi(3) / (48000. * (0.12 + 0.0013 * age as f64)))
            }
        } else {
            self.speed = contact * contact * contact / (48000. * (0.12 + 0.0013 * age as f64))
        }
    }
    #[inline]
    fn response_at(s: usize) -> (usize, f32) {
        let ms = s / 48;
        let marks = [40, 190, 550, 1300, 2800, 4900];
        let i = marks[1..5].partition_point(|&v| v < ms);
        (
            i,
            (ms.saturating_sub(marks[i]) as f32 / (marks[i + 1] - marks[i]) as f32).min(1.),
        )
    }
    #[inline(always)]
    fn coupling(&self, key: &Key, j: usize, (i, w): (usize, f32)) -> f32 {
        if self.open == 0. {
            return 1.;
        }
        let get = |layer: usize| {
            let a = (layer * 6 + i) * key.k + j;
            let x = &key.response;
            x[a] + w * (x[a + key.k] - x[a])
        };
        1. - self.open
            + self.open * ((1. - self.blend) * get(self.layer) + self.blend * get(self.layer + 1))
    }
    fn vary<const V: u8>(&self, key: &Key, j: usize, s: usize, x: f32, y: f32) -> (f32, f32) {
        if s >= 14400 {
            return (x, y);
        }
        let a = (s as f32 / 4800.).min(1.);
        let fade = ((14400 - s) as f32 / 9600.).min(1.);
        let f = self.repeat * fade;
        let interp = |i: usize| {
            let get = |l: usize| {
                let o = (4 * l + i) * key.k + j;
                let x = &key.take;
                x[o] + a * (x[o + 2 * key.k] - x[o])
            };
            (1. - self.blend) * get(self.layer) + self.blend * get(self.layer + 1)
        };
        let mut angle = f * interp(1) * 0.71;
        if V >= 7 {
            let c = self.ctl;
            // First-order fractional delay, sin(omega) approximates omega near DC.
            angle += fade * (0.23 * c[2] * interp(1) - 0.55 * c[4] * key.s[j]);
        }
        let g = if V >= 6 {
            (1. + 0.009 * f * interp(0)) * (1. + fade * (self.hit - 1.))
        } else {
            1. + 0.091 * f * interp(0)
        };
        let g = if V >= 7 {
            let c = self.ctl;
            let high = key.color[j];
            // Bounded contact pulse, 2 to 6 ms. The grid itself is unchanged.
            let contact = 192. + 96. * c[3];
            let pulse = (1. - (s as f32 - contact).abs() / (contact + 144.)).max(0.);
            let shape = (1. - s as f32 / 4800.).max(0.);
            g * (1.
                + fade * (0.048 * c[0] + 0.09 * c[1] * high + 0.022 * c[7] * interp(0))
                + pulse * (0.13 * c[3] - 0.08 * c[1] * high)
                + shape * 0.08 * c[6]
                + self.edge * 0.07 * (1. - s as f32 / 480.).max(0.))
        } else {
            g
        };
        if V >= 24 && j == 1 {
            angle += self.variation[0] * fade;
        }
        let g = if V >= 24 {
            g * (1. - self.variation[1] * 0.115129255 * fade)
        } else {
            g
        };
        let (sin, cos) = if V >= 7 && angle.abs() < 0.1 {
            let d = angle * angle;
            (
                angle * (1. - d * (1. / 6. - d / 120.)),
                1. - d * (0.5 - d / 24.),
            )
        } else {
            angle.sin_cos()
        };
        let g = if V >= 15 && s < 7200 {
            let g = if self.shaped {
                g * (1. + self.delta(s)[key.group[j] as usize])
            } else {
                g
            };
            let [u, v] = self.attack[j];
            g * (1.
                + (u + (v - u) * ((s as f32 - 960.) / 1344.).clamp(0., 1.))
                    * ((7200. - s as f32) / 3264.).min(1.))
        } else {
            g
        };
        let c = g * cos;
        let s = g * sin;
        (x * c - y * s, x * s + y * c)
    }
    // Batch the attack control calculation in groups of eight. Each lane
    // keeps the scalar order. No change to grid timing or oscillator phase.
    fn attack_grid<const N: usize>(&mut self, key: &Key, end: usize, span: f32, dt: f32) {
        let k = if N == 0 { key.k } else { N };
        debug_assert_eq!(k, key.k);
        debug_assert!(matches!(k, 24 | 32 | 40));
        let v = self.blend;
        let c = self.ctl;
        let a = (end as f32 / 4800.).min(1.);
        let fade = ((14400usize.saturating_sub(end)) as f32 / 9600.).min(1.);
        let f = self.repeat * fade;
        let contact = 192. + 96. * c[3];
        let pulse = (1. - (end as f32 - contact).abs() / (contact + 144.)).max(0.);
        let shape = (1. - end as f32 / 4800.).max(0.);
        let correction = if self.shaped {
            self.delta(end)
        } else {
            [0.; 6]
        };
        let t = ((end as f32 - 960.) / 1344.).clamp(0., 1.);
        let ramp = ((7200. - end as f32) / 3264.).min(1.);
        let base = 4 * self.layer * k;
        let take = &key.take[base..base + 8 * k];
        for start in (0..k).step_by(8) {
            let at = |row: usize| {
                let b = row * k + start;
                &take[b..b + 8]
            };
            let mut phase = [0.; 8];
            let mut gain = [0.; 8];
            let mut pairs = [[0.; 8]; 2];
            if end < 14400 {
                for (i, p) in pairs.iter_mut().enumerate() {
                    let (l, r, u, w) = (at(i), at(i + 2), at(i + 4), at(i + 6));
                    for j in 0..8 {
                        p[j] =
                            (1. - v) * (l[j] + a * (r[j] - l[j])) + v * (u[j] + a * (w[j] - u[j]));
                    }
                }
                let s = &key.s[start..start + 8];
                let high = &key.color[start..start + 8];
                let attack = &self.attack[start..start + 8];
                let mut spectrum = [0.; 8];
                if self.shaped {
                    for j in 0..8 {
                        spectrum[j] = correction[key.group[start + j] as usize];
                    }
                }
                for j in 0..8 {
                    let ip = pairs[1][j];
                    let ig = pairs[0][j];
                    phase[j] = f * ip * 0.71 + fade * (0.23 * c[2] * ip - 0.55 * c[4] * s[j]);
                    let g = (1. + 0.009 * f * ig) * (1. + fade * (self.hit - 1.));
                    let g = g
                        * (1.
                            + fade * (0.048 * c[0] + 0.09 * c[1] * high[j] + 0.022 * c[7] * ig)
                            + pulse * (0.13 * c[3] - 0.08 * c[1] * high[j])
                            + shape * 0.08 * c[6]
                            + self.edge * 0.07 * (1. - end as f32 / 480.).max(0.));
                    let g = g * (1. - self.variation[1] * 0.115129255 * fade);
                    let g = if self.shaped {
                        g * (1. + spectrum[j])
                    } else {
                        g
                    };
                    let [u, w] = attack[j];
                    gain[j] = if end < 7200 {
                        g * (1. + (u + (w - u) * t) * ramp)
                    } else {
                        g
                    };
                }
                if start == 0 {
                    phase[1] += self.variation[0] * fade;
                }
            }
            let mut sin = [0.; 8];
            let mut cos = [0.; 8];
            for j in 0..8 {
                let h = phase[j];
                let d = h * h;
                sin[j] = h * (1. - d * (1. / 6. - d / 120.));
                cos[j] = 1. - d * (0.5 - d / 24.);
            }
            for j in 0..8 {
                if !(phase[j].abs() < 0.1) {
                    (sin[j], cos[j]) = phase[j].sin_cos();
                }
            }
            let (left, right) = self.env.split_at_mut(k);
            let (dl, dr) = self.step.split_at_mut(k);
            let (nl, nr) = self.next.split_at_mut(k);
            let (l, r) = (&mut left[start..start + 8], &mut right[start..start + 8]);
            let (p, q) = (&mut dl[start..start + 8], &mut dr[start..start + 8]);
            let (u, w) = (&mut nl[start..start + 8], &mut nr[start..start + 8]);
            for j in 0..8 {
                let x = l[j] + p[j] * span;
                let y = r[j] + q[j] * span;
                let c = gain[j] * cos[j];
                let s = gain[j] * sin[j];
                let (h, i) = if end < 14400 {
                    (x * c - y * s, x * s + y * c)
                } else {
                    (x, y)
                };
                l[j] = u[j];
                r[j] = w[j];
                p[j] = (h - u[j]) * dt;
                q[j] = (i - w[j]) * dt;
                u[j] = h;
                w[j] = i;
            }
        }
    }

    // Interpolate the two endpoints independently. Each slice spans one
    // validated row of a single bank. The first four modes use beating.
    #[inline]
    fn gains<const K: usize>(
        &self,
        key: &Key,
        at: usize,
        response: usize,
        strings: f32,
    ) -> [f32; K] {
        let mut g = [0.; K];
        let tilt = ((self.v - 0.68) * 0.82).clamp(-0.29, 0.19);
        if self.open == 0. {
            for j in 0..K {
                g[j] = 1. + tilt * key.color[j];
            }
        } else {
            let (i, w) = Self::response_at(response);
            let row = |layer: usize| {
                let p = (layer * 6 + i) * K;
                key.response[p..p + 2 * K].split_at(K)
            };
            let (a, b) = row(self.layer);
            let (c, d) = row(self.layer + 1);
            for j in 0..K {
                let x = a[j] + w * (b[j] - a[j]);
                let y = c[j] + w * (d[j] - c[j]);
                let h = 1. - self.open + self.open * ((1. - self.blend) * x + self.blend * y);
                g[j] = (1. + tilt * key.color[j]) * h;
            }
        }
        for y in &mut g[..4] {
            *y *= strings;
        }
        if self.shift.felt != 0. || self.shift.imbalance != 0. {
            // Only partials 0..4 have an imbalance beat. Keeping the two
            // loops separate gives the vectorizer a uniform body for the rest.
            let seconds = at as f32 / FS;
            for j in 0..4 {
                g[j] *= self.shift.shape(key.color[j], j, seconds);
            }
            for j in 4..K {
                g[j] *= self.shift.shape(key.color[j], j, seconds);
            }
        }
        if self.treble_end != usize::MAX {
            let fade = smooth((self.treble_end.saturating_sub(at) as f32 / 96000.).min(1.));
            for y in &mut g {
                *y *= fade;
            }
        }
        g
    }
    fn blend_grid<const K: usize>(
        &mut self,
        key: &Key,
        end: usize,
        begin: f32,
        finish: f32,
        dt: f32,
    ) {
        // At the first grid point Voice::start set env and next to zero.
        // attack_grid copies the previous endpoint (next) to env. With finite
        // coefficients only the final gain contributes to this first ramp.
        if self.tick == 0 && self.pos == 0 {
            self.initial_gain::<K>(key, end, finish);
            return;
        }
        let first = self.gains::<K>(
            key,
            self.pos,
            if self.tick == 0 { end } else { self.pos },
            begin,
        );
        // Start from the preceding endpoint. Change only the next endpoint.
        self.advance_lift();
        let last = self.gains::<K>(key, end, end, finish);
        for offset in [0, K] {
            let e = &mut self.env[offset..offset + K];
            let d = &mut self.step[offset..offset + K];
            for j in 0..K {
                d[j] = d[j] * last[j] + e[j] * (last[j] - first[j]) * dt;
                e[j] *= first[j];
            }
        }
    }

    #[inline]
    fn initial_gain<const K: usize>(&mut self, key: &Key, end: usize, finish: f32) {
        self.advance_lift();
        let last = self.gains::<K>(key, end, end, finish);
        for offset in [0, K] {
            debug_assert!(self.env[offset..offset + K].iter().all(|x| *x == 0.));
            for (s, g) in self.step[offset..offset + K].iter_mut().zip(last) {
                *s *= g;
            }
        }
    }

    #[cfg(special)]
    fn initial<const K: usize, const N: usize>(&mut self, key: &Key, end: usize) {
        const {
            assert!(N == 2 * K + 2);
        }
        let off = self.layer * 149 * N;
        let data = &key.grid[off..];
        let mut a = [0.; N];
        let mut b = [0.; N];
        decode(&data[N..2 * N], &mut a);
        decode(&data[150 * N..151 * N], &mut b);
        let span = end as f32;
        let dt = 1. / span;
        for j in 0..N {
            self.step[j] = (a[j] * self.g[0] + b[j] * self.g[1]) * dt;
        }
        let finish = self.strings.step(end, end);
        if self.repeat != 0. || self.ctl != [0.; 8] || self.edge != 0. {
            self.attack_grid::<K>(key, end, span, dt);
        }
        self.initial_gain::<K>(key, end, finish);
    }

    fn update<const V: u8>(&mut self, key: &Key, end: usize) {
        let k = key.k;
        #[cfg(special)]
        if V >= 30 && self.pos == 0 && self.tick == 0 {
            return match k {
                24 => self.initial::<24, 50>(key, end),
                32 => self.initial::<32, 66>(key, end),
                40 => self.initial::<40, 82>(key, end),
                _ => unreachable!(),
            };
        }
        let stride = 2 * k + 2;
        let off = (self.layer * 149 + self.tick) * stride;
        let data = &key.grid[off..];
        let mut first = [0.; 164];
        let mut second = [0.; 164];
        let a = &mut first[..2 * stride];
        let b = &mut second[..2 * stride];
        let span = (end - self.pos) as f32;
        let dt = 1. / span;
        if self.tick == 0 {
            // The bank validates a zero initial envelope. start resets env.
            decode(&data[stride..2 * stride], &mut a[..stride]);
            decode(&data[150 * stride..151 * stride], &mut b[..stride]);
            for j in 0..stride {
                self.step[j] = (a[j] * self.g[0] + b[j] * self.g[1]) * dt;
            }
        } else {
            decode(&data[..2 * stride], a);
            decode(&data[149 * stride..151 * stride], b);
            for j in 0..stride {
                self.env[j] = a[j] * self.g[0] + b[j] * self.g[1];
                self.step[j] =
                    (a[j + stride] * self.g[0] + b[j + stride] * self.g[1] - self.env[j]) * dt
            }
        }
        let begin = self.strings.prev;
        let finish = if V >= 9 {
            self.strings.step(end - self.pos, end)
        } else {
            1.
        };
        let start_pos = Self::response_at(self.pos);
        let end_pos = Self::response_at(end);
        if V >= 30
            && self.pos < 14400
            && (self.repeat != 0. || self.ctl != [0.; 8] || self.edge != 0.)
        {
            self.attack_grid::<0>(key, end, span, dt);
        }
        if V >= 30 {
            return match k {
                24 => self.blend_grid::<24>(key, end, begin, finish, dt),
                32 => self.blend_grid::<32>(key, end, begin, finish, dt),
                _ => self.blend_grid::<40>(key, end, begin, finish, dt),
            };
        }
        let tilt = ((self.v - 0.68) * 0.82).clamp(-0.29, 0.19);
        for j in 0..k {
            let g = 1. + tilt * key.color[j];
            let mut g1 = g * self.coupling(key, j, end_pos);
            let mut g0 = if self.tick == 0 {
                g1
            } else {
                g * self.coupling(key, j, start_pos)
            };
            if V >= 9 && j < 4 {
                g0 *= begin;
                g1 *= finish;
            }
            if V >= 8 && (self.shift.felt != 0. || self.shift.imbalance != 0.) {
                g0 *= self.shift.shape(key.color[j], j, self.pos as f32 / FS);
                g1 *= self.shift.shape(key.color[j], j, end as f32 / FS);
            }
            if V >= 8 && self.treble_end != usize::MAX {
                let fade = |pos: usize| {
                    smooth((self.treble_end.saturating_sub(pos) as f32 / 96000.).min(1.))
                };
                g0 *= fade(self.pos);
                g1 *= fade(end);
            }
            if V < 30
                && V >= 5
                && (self.repeat != 0. || (V >= 7 && (self.ctl != [0.; 8] || self.edge != 0.)))
                && self.pos < 14400
            {
                let x = self.env[j];
                let y = self.env[j + k];
                let (a, b) = if V >= 7 {
                    (self.next[j], self.next[j + k])
                } else if self.tick == 0 {
                    (0., 0.)
                } else {
                    self.vary::<V>(key, j, self.pos, x, y)
                };
                let (c, d) = self.vary::<V>(
                    key,
                    j,
                    end,
                    x + self.step[j] * span,
                    y + self.step[j + k] * span,
                );
                if V >= 7 {
                    self.next[j] = c;
                    self.next[j + k] = d;
                }
                self.env[j] = a;
                self.env[j + k] = b;
                self.step[j] = (c - a) * dt;
                self.step[j + k] = (d - b) * dt
            }
            for i in [j, j + k] {
                self.step[i] = self.step[i] * g1 + self.env[i] * (g1 - g0) * dt;
                self.env[i] *= g0
            }
        }
    }
    fn tail<const V: u8>(&mut self, key: &Key) -> usize {
        let k = key.k;
        let t = self.pos - 432000;
        if V >= 6 && !key.late.is_empty() && t < 336000 {
            let phase = t % 12000;
            if phase == 0 {
                if V >= 30 {
                    self.advance_lift();
                }
                let mut target = [0.; 80];
                for j in 0..k {
                    for i in [j, j + k] {
                        target[i] = self.env[i] * key.tail[j].powi(50)
                    }
                }
                for l in 0..2 {
                    let layer = self.layer + l;
                    for h in 0..6 {
                        let j = key.indices[layer][h] as usize;
                        if self.g[l] == 0. {
                            continue;
                        }
                        if l == 0
                            || self.g[0] == 0.
                            || !key.indices[self.layer].contains(&(j as u8))
                        {
                            target[j] = 0.;
                            target[j + k] = 0.
                        }
                        let idx = ((layer * 28 + t / 12000) * 6 + h) * 2;
                        let g = self.g[l]
                            * self.coupling(key, j, Self::response_at(self.pos))
                            * (1. + ((self.v - 0.68) * 0.82).clamp(-0.29, 0.19) * key.color[j]);
                        let g = if V >= 8 {
                            g * self
                                .shift
                                .shape(key.color[j], j, (self.pos + 12000) as f32 / FS)
                        } else {
                            g
                        };
                        target[j] += key.late[idx] * g;
                        target[j + k] += key.late[idx + 1] * g
                    }
                }
                for (j, &x) in target[..2 * k].iter().enumerate() {
                    self.step[j] = (x - self.env[j]) / 12000.
                }
            }
            return 12000 - phase;
        }
        let phase = t % 240;
        if phase == 0 {
            let mut bound = 0.;
            for j in 0..k {
                let slope = (key.tail[j] - 1.) / 240.;
                for i in [j, j + k] {
                    self.step[i] = self.env[i] * slope;
                    bound += self.env[i].abs()
                }
            }
            if bound < 1e-7 {
                self.pitch = 0;
                return 0;
            }
        }
        240 - phase
    }

    #[cfg(all(
        target_arch = "x86_64",
        target_feature = "avx2",
        target_feature = "fma"
    ))]
    #[inline(always)]
    fn oscillators<const K: usize>(
        &mut self,
        key: &Key,
        buf: &mut [[f32; 8]],
        lateral: &mut [f32],
        quad: &mut [[f32; 8]; 128],
    ) {
        use std::arch::x86_64::*;
        const {
            assert!(K <= 40 && K % 8 == 0);
        }

        assert!(buf.len() <= 128 && lateral.len() >= buf.len());
        // SAFETY: The exclusive block scratch is separate from buf and Voice.
        // Its first pass (j=0) overwrites every active row before reads.
        // SAFETY: Each quadrature row is a separate initialized array of 8 floats.
        // The iterator yields a unique row per sample, one for each of the
        // three frames and each remainder. Pointers come from that mutable
        // borrow, are read and written in sequence and never escape this call.
        // SAFETY: AVX2 and FMA are required at compile time. j..j+8 fits each
        // 40-element mode array, and K+j..K+j+8 fits the 86-element arrays.
        // Triples span three distinct live frame arrays. The remainder is iterated safely.
        // Each buffer entry holds exactly eight initialized floats. Pointers
        // stay within these live, distinct borrows and never escape the loop.
        // The unaligned intrinsics accept ordinary f32 alignment.
        unsafe {
            let re = self.re.as_mut_ptr();
            let im = self.im.as_mut_ptr();
            let env = self.env.as_mut_ptr();
            let step = self.step.as_ptr();
            for j in (0..K).step_by(8) {
                let mut x = _mm256_loadu_ps(re.add(j));
                let mut y = _mm256_loadu_ps(im.add(j));
                let c = _mm256_loadu_ps(key.c.as_ptr().add(j));
                let s = _mm256_loadu_ps(key.s.as_ptr().add(j));
                let mut a = _mm256_loadu_ps(env.add(j));
                let mut b = _mm256_loadu_ps(env.add(j + K));
                let da = _mm256_loadu_ps(step.add(j));
                let db = _mm256_loadu_ps(step.add(j + K));
                let cc = _mm256_loadu_ps(key.cc.as_ptr().add(j));
                let ss = _mm256_loadu_ps(key.ss.as_ptr().add(j));
                let [mut u, mut v, mut r, mut t] = if self.pos == 0 {
                    let u = _mm256_fmsub_ps(x, c, _mm256_mul_ps(y, s));
                    let v = _mm256_fmadd_ps(x, s, _mm256_mul_ps(y, c));
                    let r = _mm256_fmsub_ps(u, c, _mm256_mul_ps(v, s));
                    let t = _mm256_fmadd_ps(u, s, _mm256_mul_ps(v, c));
                    [u, v, r, t]
                } else {
                    std::array::from_fn(|i| _mm256_loadu_ps(self.ph[i].as_ptr().add(j)))
                };
                let mut qrows = quad.iter_mut();
                let mut pairs = buf.chunks_exact_mut(3);
                for pair in &mut pairs {
                    let ptr = pair[0].as_mut_ptr();
                    let q = pair[1].as_mut_ptr();
                    _mm256_storeu_ps(
                        ptr,
                        _mm256_fmadd_ps(
                            x,
                            a,
                            _mm256_fnmadd_ps(
                                y,
                                b,
                                if cfg!(feature = "scratch") && j == 0 {
                                    _mm256_setzero_ps()
                                } else {
                                    _mm256_loadu_ps(ptr)
                                },
                            ),
                        ),
                    );
                    if cfg!(full) || j == 0 {
                        let qp = qrows.next().unwrap().as_mut_ptr();
                        let base = if j == 0 {
                            _mm256_setzero_ps()
                        } else {
                            _mm256_loadu_ps(qp)
                        };
                        _mm256_storeu_ps(qp, _mm256_fmadd_ps(y, a, _mm256_fmadd_ps(x, b, base)));
                    }
                    a = _mm256_add_ps(a, da);
                    b = _mm256_add_ps(b, db);
                    _mm256_storeu_ps(
                        q,
                        _mm256_fmadd_ps(
                            u,
                            a,
                            _mm256_fnmadd_ps(
                                v,
                                b,
                                if cfg!(feature = "scratch") && j == 0 {
                                    _mm256_setzero_ps()
                                } else {
                                    _mm256_loadu_ps(q)
                                },
                            ),
                        ),
                    );
                    if cfg!(full) || j == 0 {
                        let qp = qrows.next().unwrap().as_mut_ptr();
                        let base = if j == 0 {
                            _mm256_setzero_ps()
                        } else {
                            _mm256_loadu_ps(qp)
                        };
                        _mm256_storeu_ps(qp, _mm256_fmadd_ps(v, a, _mm256_fmadd_ps(u, b, base)));
                    }
                    a = _mm256_add_ps(a, da);
                    b = _mm256_add_ps(b, db);

                    let h = pair[2].as_mut_ptr();
                    _mm256_storeu_ps(
                        h,
                        _mm256_fmadd_ps(
                            r,
                            a,
                            _mm256_fnmadd_ps(
                                t,
                                b,
                                if cfg!(feature = "scratch") && j == 0 {
                                    _mm256_setzero_ps()
                                } else {
                                    _mm256_loadu_ps(h)
                                },
                            ),
                        ),
                    );
                    if cfg!(full) || j == 0 {
                        let qp = qrows.next().unwrap().as_mut_ptr();
                        let base = if j == 0 {
                            _mm256_setzero_ps()
                        } else {
                            _mm256_loadu_ps(qp)
                        };
                        _mm256_storeu_ps(qp, _mm256_fmadd_ps(t, a, _mm256_fmadd_ps(r, b, base)));
                    }
                    a = _mm256_add_ps(a, da);
                    b = _mm256_add_ps(b, db);
                    let nx = _mm256_fmsub_ps(x, cc, _mm256_mul_ps(y, ss));
                    y = _mm256_fmadd_ps(x, ss, _mm256_mul_ps(y, cc));
                    x = nx;
                    let nu = _mm256_fmsub_ps(u, cc, _mm256_mul_ps(v, ss));
                    v = _mm256_fmadd_ps(u, ss, _mm256_mul_ps(v, cc));
                    u = nu;
                    let nr = _mm256_fmsub_ps(r, cc, _mm256_mul_ps(t, ss));
                    t = _mm256_fmadd_ps(r, ss, _mm256_mul_ps(t, cc));
                    r = nr;
                }
                for frame in pairs.into_remainder() {
                    let ptr = frame.as_mut_ptr();
                    _mm256_storeu_ps(
                        ptr,
                        _mm256_fmadd_ps(
                            x,
                            a,
                            _mm256_fnmadd_ps(
                                y,
                                b,
                                if cfg!(feature = "scratch") && j == 0 {
                                    _mm256_setzero_ps()
                                } else {
                                    _mm256_loadu_ps(ptr)
                                },
                            ),
                        ),
                    );
                    if cfg!(full) || j == 0 {
                        let qp = qrows.next().unwrap().as_mut_ptr();
                        let base = if j == 0 {
                            _mm256_setzero_ps()
                        } else {
                            _mm256_loadu_ps(qp)
                        };
                        _mm256_storeu_ps(qp, _mm256_fmadd_ps(y, a, _mm256_fmadd_ps(x, b, base)));
                    }
                    a = _mm256_add_ps(a, da);
                    b = _mm256_add_ps(b, db);
                    let nr = _mm256_fmsub_ps(x, cc, _mm256_mul_ps(y, ss));
                    let nt = _mm256_fmadd_ps(x, ss, _mm256_mul_ps(y, cc));
                    x = u;
                    y = v;
                    u = r;
                    v = t;
                    r = nr;
                    t = nt;
                }
                for (row, w) in self.ph.iter_mut().zip([u, v, r, t]) {
                    _mm256_storeu_ps(row.as_mut_ptr().add(j), w);
                }
                _mm256_storeu_ps(re.add(j), x);
                _mm256_storeu_ps(im.add(j), y);
                _mm256_storeu_ps(env.add(j), a);
                _mm256_storeu_ps(env.add(j + K), b);
            }
        }
        let (whole, rest) = quad[..buf.len()].as_chunks::<8>();
        let (frames, tail) = lateral[..buf.len()].as_chunks_mut::<8>();
        for (row, src) in frames.iter_mut().zip(whole) {
            *row = batch(src);
        }
        for (out, src) in tail.iter_mut().zip(rest) {
            *out = scalar(src);
        }
    }
    #[cfg(all(
        feature = "scratch",
        target_arch = "wasm32",
        target_feature = "simd128"
    ))]
    #[inline(always)]
    fn oscillators<const K: usize>(&mut self, key: &Key, buf: &mut [[f32; 8]]) {
        use core::arch::wasm32::*;
        const {
            assert!(K <= 40 && K % 8 == 0);
        }
        #[cfg(feature = "interleave")]
        for j in (0..K).step_by(8) {
            let h = 0;
            // SAFETY: For paired halves j is a multiple of eight, j+8<=K.
            // High lanes span j+4..j+8, K+j+4..K+j+8 and frame[4..8].
            // Iterator chunks yield distinct live frames, accessed sequentially.
            // SAFETY: simd128 is enabled statically. Each unaligned load/store
            // covers four initialized f32s. j+4<=K<=40, j+K+4<=80<=86.
            // h is 0 or 4 in each eight-element frame. Key and step are read-only,
            // re, im, env and the caller's buffer are distinct exclusive borrows.
            // No pointer survives its source borrow or escapes this iteration.
            unsafe {
                let mut x = v128_load(self.re.as_ptr().add(j).cast());
                let mut y = v128_load(self.im.as_ptr().add(j).cast());
                let c = v128_load(key.c.as_ptr().add(j).cast());
                let s = v128_load(key.s.as_ptr().add(j).cast());
                let mut a = v128_load(self.env.as_ptr().add(j).cast());
                let mut b = v128_load(self.env.as_ptr().add(j + K).cast());
                let da = v128_load(self.step.as_ptr().add(j).cast());
                let db = v128_load(self.step.as_ptr().add(j + K).cast());
                let mut x_hi = v128_load(self.re.as_ptr().add(j + 4).cast());
                let mut y_hi = v128_load(self.im.as_ptr().add(j + 4).cast());
                let c_hi = v128_load(key.c.as_ptr().add(j + 4).cast());
                let s_hi = v128_load(key.s.as_ptr().add(j + 4).cast());
                let mut a_hi = v128_load(self.env.as_ptr().add(j + 4).cast());
                let mut b_hi = v128_load(self.env.as_ptr().add(j + K + 4).cast());
                let da_hi = v128_load(self.step.as_ptr().add(j + 4).cast());
                let db_hi = v128_load(self.step.as_ptr().add(j + K + 4).cast());
                macro_rules! advance {
                    ($frame:expr) => {{
                        let frame = $frame;
                        let ptr = frame.as_mut_ptr().add(h).cast::<v128>();
                        let prior = if j < 8 {
                            f32x4_splat(0.)
                        } else {
                            v128_load(ptr)
                        };
                        v128_store(
                            ptr,
                            f32x4_add(prior, f32x4_sub(f32x4_mul(x, a), f32x4_mul(y, b))),
                        );
                        let nx = f32x4_sub(f32x4_mul(x, c), f32x4_mul(y, s));
                        y = f32x4_add(f32x4_mul(x, s), f32x4_mul(y, c));
                        x = nx;
                        a = f32x4_add(a, da);
                        b = f32x4_add(b, db);
                        let ptr_hi = frame.as_mut_ptr().add(4).cast::<v128>();
                        let prior_hi = if j < 8 {
                            f32x4_splat(0.)
                        } else {
                            v128_load(ptr_hi)
                        };
                        v128_store(
                            ptr_hi,
                            f32x4_add(
                                prior_hi,
                                f32x4_sub(f32x4_mul(x_hi, a_hi), f32x4_mul(y_hi, b_hi)),
                            ),
                        );
                        let nx_hi = f32x4_sub(f32x4_mul(x_hi, c_hi), f32x4_mul(y_hi, s_hi));
                        y_hi = f32x4_add(f32x4_mul(x_hi, s_hi), f32x4_mul(y_hi, c_hi));
                        x_hi = nx_hi;
                        a_hi = f32x4_add(a_hi, da_hi);
                        b_hi = f32x4_add(b_hi, db_hi);
                    }};
                }
                if cfg!(feature = "unroll") {
                    let mut pairs = buf.chunks_exact_mut(2);
                    for pair in &mut pairs {
                        advance!(&mut pair[0]);
                        advance!(&mut pair[1]);
                    }
                    for frame in pairs.into_remainder() {
                        advance!(frame);
                    }
                } else {
                    for frame in buf.iter_mut() {
                        advance!(frame);
                    }
                }
                v128_store(self.re.as_mut_ptr().add(j).cast(), x);
                v128_store(self.im.as_mut_ptr().add(j).cast(), y);
                v128_store(self.env.as_mut_ptr().add(j).cast(), a);
                v128_store(self.env.as_mut_ptr().add(j + K).cast(), b);
                v128_store(self.re.as_mut_ptr().add(j + 4).cast(), x_hi);
                v128_store(self.im.as_mut_ptr().add(j + 4).cast(), y_hi);
                v128_store(self.env.as_mut_ptr().add(j + 4).cast(), a_hi);
                v128_store(self.env.as_mut_ptr().add(j + K + 4).cast(), b_hi);
            }
        }
        #[cfg(not(feature = "interleave"))]
        for j in (0..K).step_by(4) {
            let h = j % 8;
            // SAFETY: For paired halves j is a multiple of eight, j+8<=K.
            // High lanes span j+4..j+8, K+j+4..K+j+8 and frame[4..8].
            // Iterator chunks yield distinct live frames, accessed sequentially.
            // SAFETY: simd128 is enabled statically. Each unaligned load/store
            // covers four initialized f32s. j+4<=K<=40, j+K+4<=80<=86.
            // h is 0 or 4 in each eight-element frame. Key and step are read-only,
            // re, im, env and the caller's buffer are distinct exclusive borrows.
            // No pointer survives its source borrow or escapes this iteration.
            unsafe {
                let mut x = v128_load(self.re.as_ptr().add(j).cast());
                let mut y = v128_load(self.im.as_ptr().add(j).cast());
                let c = v128_load(key.c.as_ptr().add(j).cast());
                let s = v128_load(key.s.as_ptr().add(j).cast());
                let mut a = v128_load(self.env.as_ptr().add(j).cast());
                let mut b = v128_load(self.env.as_ptr().add(j + K).cast());
                let da = v128_load(self.step.as_ptr().add(j).cast());
                let db = v128_load(self.step.as_ptr().add(j + K).cast());
                macro_rules! advance {
                    ($frame:expr) => {{
                        let frame = $frame;
                        let ptr = frame.as_mut_ptr().add(h).cast::<v128>();
                        let prior = if j < 8 {
                            f32x4_splat(0.)
                        } else {
                            v128_load(ptr)
                        };
                        v128_store(
                            ptr,
                            f32x4_add(prior, f32x4_sub(f32x4_mul(x, a), f32x4_mul(y, b))),
                        );
                        let nx = f32x4_sub(f32x4_mul(x, c), f32x4_mul(y, s));
                        y = f32x4_add(f32x4_mul(x, s), f32x4_mul(y, c));
                        x = nx;
                        a = f32x4_add(a, da);
                        b = f32x4_add(b, db);
                    }};
                }
                if cfg!(feature = "unroll") {
                    let mut pairs = buf.chunks_exact_mut(2);
                    for pair in &mut pairs {
                        advance!(&mut pair[0]);
                        advance!(&mut pair[1]);
                    }
                    for frame in pairs.into_remainder() {
                        advance!(frame);
                    }
                } else {
                    for frame in buf.iter_mut() {
                        advance!(frame);
                    }
                }
                v128_store(self.re.as_mut_ptr().add(j).cast(), x);
                v128_store(self.im.as_mut_ptr().add(j).cast(), y);
                v128_store(self.env.as_mut_ptr().add(j).cast(), a);
                v128_store(self.env.as_mut_ptr().add(j + K).cast(), b);
            }
        }
    }

    #[cfg(not(any(
        all(
            feature = "scratch",
            target_arch = "wasm32",
            target_feature = "simd128"
        ),
        all(
            target_arch = "x86_64",
            target_feature = "avx2",
            target_feature = "fma"
        )
    )))]
    fn oscillators<const K: usize>(
        &mut self,
        key: &Key,
        buf: &mut [[f32; 8]],
        lateral: &mut [f32],
        quad: &mut [[f32; 8]; 128],
    ) {
        assert!(buf.len() <= quad.len() && lateral.len() >= buf.len());
        for (frame, sum) in buf.iter_mut().enumerate() {
            let q = &mut quad[frame];
            *q = [0.; 8];
            #[cfg(feature = "scratch")]
            {
                *sum = [0.; 8];
            }
            for i in (0..K).step_by(8) {
                for lane in 0..8 {
                    let j = i + lane;
                    let x = self.re[j];
                    let y = self.im[j];
                    q[lane] += y * self.env[j] + x * self.env[j + K];
                    sum[lane] += x * self.env[j] - y * self.env[j + K];
                    self.re[j] = x * key.c[j] - y * key.s[j];
                    self.im[j] = x * key.s[j] + y * key.c[j];
                    self.env[j] += self.step[j];
                    self.env[j + K] += self.step[j + K]
                }
            }
            lateral[frame] = scalar(q);
        }
    }
    #[inline(always)]
    fn impact_sample<const V: u8, const K: usize>(
        &mut self,
        b: &Bank,
        weights: [f32; 2],
        plain: [f32; 2],
        y: f32,
    ) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        let x = self.seed as i32 as f32 * (1. / 2147483648.);
        let x = if V >= 7 {
            let [p, q] = self.noise_mem;
            self.noise_mem = [x, p];
            x + self.lp * (0.33 * (x + q) + 0.66 * p - x)
        } else {
            x
        };
        // Keep the initial contact intact, then ease into the two learned gains.
        let weights = if V >= 30 && self.pos < 384 && self.protect {
            if self.pos < 288 {
                plain
            } else {
                let t = (self.pos - 288) as f32 * (1. / 96.);
                let a = t * t * (3. - 2. * t);
                [
                    plain[0] + a * (weights[0] - plain[0]),
                    plain[1] + a * (weights[1] - plain[1]),
                ]
            }
        } else {
            weights
        };
        let mut noise = 0.;
        for j in 0..2 {
            let f = b.filters[j];
            let z = &mut self.z[j];
            let val = f[0] * x + z[0];
            z[0] = z[1] - f[1] * val;
            z[1] = -f[0] * x - f[2] * val;
            let h = 2 * K + j;
            noise += self.env[h] * weights[j] * val;
            self.env[h] += self.step[h]
        }
        let n = noise * ((19200 - self.pos) as f32 / 14400.).min(1.);
        if V >= 21 {
            self.contact_shape.apply::<V>(self.pos, y, n)
        } else {
            y + n
        }
    }
    // A uniform modal response factors into one scalar. Re-evaluate only
    // on a rail event or after 192 samples. Keep the original gain in the
    // envelopes, so no rescaling of oscillator state or release loss occurs.
    #[inline(never)]
    fn retarget(&mut self, key: &Key) {
        let (i, w) = Self::response_at(self.pos);
        let at = |layer: usize| {
            let p = (layer * 6 + i) * key.k;
            let a = key.response[p];
            a + w * (key.response[p + key.k] - a)
        };
        let r = (1. - self.blend) * at(self.layer) + self.blend * at(self.layer + 1);
        let base = 1. - self.open + self.open * r;
        let current = 1. - self.lift + self.lift * r;
        let direct = current / base;
        let target = if self.motion >= 5 {
            // At a change of position cancel only the instantaneous change in
            // the tabulated amplitude. Later changes of slope remain audible.
            // Every term is a convex combination of strictly positive ratios.
            if self.sampled != self.lift {
                let prior = 1. - self.sampled + self.sampled * r;
                self.history = (self.history * (prior / current)).clamp(0.125, 8.);
                self.sampled = self.lift;
            }
            let causal = (direct * self.history).clamp(0.5, 2.);
            if self.motion == 6 {
                0.5 * (direct + causal)
            } else {
                causal
            }
        } else {
            direct
        };
        // First order relaxation with a nominal 40 ms time constant.
        let error = target - self.ramp;
        if error.abs() < 0.00015 {
            self.ramp = target;
            self.increment = 0.;
            if self.lift == self.open && self.history == 1. {
                self.driven = false;
            }
        } else {
            self.increment = error * (1. / 1920.);
        }
        self.left = 192;
    }
    #[inline]
    fn follow(&mut self, key: &Key, signal: f32) -> f32 {
        if self.left == 0 {
            self.retarget(key);
        }
        let out = signal * self.ramp;
        self.ramp += self.increment;
        self.left -= 1;
        out
    }
    // The control rate and contact slopes change only at segment boundaries.
    // Keep the two rounded recurrences (loss and release) sample by sample.
    #[inline(always)]
    fn released<const V: u8, const K: usize, const HIT: bool, const BRAKE: bool>(
        &mut self,
        b: &Bank,
        key: &Key,
        buf: &[f32],
        q: &[f32],
        qs: &mut [f32],
        out: &mut [f32],
        weights: [f32; 2],
        plain: [f32; 2],
    ) -> bool {
        let mut offset = 0;
        let mut loss = self.loss;
        let mut brake = self.brake;
        let mut release = self.release;
        let speed = self.speed;
        while offset < out.len() {
            let (limit, slope) = match self.contact {
                0..12000 => (12000, key.damper[0] * 4.),
                12000..31200 => (31200, (key.damper[1] - key.damper[0]) / 0.4),
                31200..60000 => (60000, (key.damper[2] - key.damper[1]) / 0.6),
                _ => (usize::MAX, 3.5),
            };
            if self.ratio == 0. || matches!(self.contact, 12000 | 31200 | 60000) {
                self.ratio = 10f32.powf(-self.damper * slope / (20. * FS));
            }
            let ratio = self.ratio;
            let count = (out.len() - offset).min(limit - self.contact);
            let stop = offset + count;
            // Each positive factor is >= .996 and count <=128. Even with
            // 128 roundings, .996^128 > .598, so loss stays above 1e-6.
            // No reordering of the recurrence. The signal is already past
            // the noise tail, and no pedal event can enter this segment.
            if cfg!(feature = "coast")
                && !HIT
                && !BRAKE
                && ratio >= 0.996
                && ratio <= 1.
                && loss >= 0.000002
                && count <= 128
            {
                for (index, (dst, s)) in out[offset..stop]
                    .iter_mut()
                    .zip(&buf[offset..stop])
                    .enumerate()
                {
                    let y = *s;
                    loss *= ratio;
                    qs[offset + index] += q[offset + index] * brake.min(loss);
                    *dst += y * brake.min(loss);
                }
                self.pos += count;
                self.contact = (self.contact + count).min(60001);
                offset = stop;
                continue;
            }
            for (index, (dst, s)) in out[offset..stop]
                .iter_mut()
                .zip(&buf[offset..stop])
                .enumerate()
            {
                let mut y = *s;
                if HIT {
                    y = self.impact_sample::<V, K>(b, weights, plain, y);
                    self.pos += 1;
                }
                loss *= ratio;
                if loss < 1e-6 {
                    if HIT {
                        self.pos -= 1;
                    } else {
                        self.pos += index;
                    }
                    self.contact = (self.contact + index + 1).min(60001);
                    self.loss = loss;
                    self.brake = brake;
                    self.release = release;
                    self.pitch = 0;
                    return false;
                }
                if BRAKE {
                    let g = smooth((release as f32).max(0.));
                    brake = g.clamp((brake - 1. / 240.).max(0.), brake);
                    release -= speed;
                }
                qs[offset + index] += q[offset + index] * brake.min(loss);
                *dst += y * brake.min(loss);
                if BRAKE && (brake <= 1e-5 || release <= -0.5) {
                    if !HIT {
                        self.pos += index + 1;
                    }
                    self.contact = (self.contact + index + 1).min(60001);
                    self.loss = loss;
                    self.brake = brake;
                    self.release = release;
                    self.pitch = 0;
                    return false;
                }
            }
            if !HIT {
                self.pos += count;
            }
            self.contact = (self.contact + count).min(60001);
            offset = stop;
        }
        self.release = release;
        self.brake = brake;
        self.loss = loss;
        true
    }

    fn run<const V: u8, const K: usize>(
        &mut self,
        b: &Bank,
        key: &Key,
        out: &mut [f32],
        #[cfg(feature = "scratch")] buffer: &mut [[f32; 8]; 128],
        lateral: &mut [f32],
        quad: &mut [[f32; 8]; 128],
    ) {
        #[cfg(not(feature = "scratch"))]
        let mut buffer = [[0.; 8]; 128];
        let mut i = 0;
        let weights = self.plain_weights::<V>();
        let plain = weights;
        let weights = if V >= 30 {
            [weights[0] * self.texture[0], weights[1] * self.texture[1]]
        } else {
            weights
        };
        while i < out.len() {
            let remaining = if self.tick == 148 {
                self.tail::<V>(key)
            } else {
                let end = b.times[self.tick + 1];
                if V >= 8 && self.pos >= self.treble_end && self.pos == b.times[self.tick] {
                    self.pitch = 0;
                    return;
                }
                if self.pos == b.times[self.tick] {
                    self.update::<V>(key, end)
                }
                end - self.pos
            };
            if remaining == 0 {
                return;
            }
            let end = out.len().min(i + remaining);

            let buf = &mut buffer[..end - i];
            if !cfg!(feature = "scratch") && i > 0 {
                buf.fill([0.; 8]);
            }
            let mut q = [0.; 128];
            self.oscillators::<K>(key, buf, &mut q, quad);
            let qs = &mut lateral[i..end];
            // Keep the original grouping of the eight partial sums at each frame.
            let mut mono = [0f32; 128];
            let dst = &mut mono[..buf.len()];
            let (whole, rest) = buf.as_chunks::<8>();
            let (frames, tail) = dst.as_chunks_mut::<8>();
            for (row, src) in frames.iter_mut().zip(whole) {
                *row = batch(src);
            }
            for (out, src) in tail.iter_mut().zip(rest) {
                *out = scalar(src);
            }
            let [p, w] = self.field;
            for (s, m) in q.iter_mut().zip(dst.iter()) {
                *s = p * m + w * *s;
            }
            let buf = &*dst;
            if V >= 30
                && self.driven
                && self.pos >= 19200
                && self.speed == 0.
                && self.damper == 0.
                && self.release == 1.
                && self.loss == 1.
                && self.brake == 1.
            {
                // Keep the 4 ms control clock independent of host partitioning.
                // Repeated addition preserves the scalar recurrence exactly.
                let mut start = 0;
                while start < buf.len() {
                    if self.left == 0 {
                        self.retarget(key);
                    }
                    let count = (self.left as usize).min(buf.len() - start);
                    let mut gain = self.ramp;
                    let step = self.increment;
                    let sums = &buf[start..start + count];
                    for (n, (dst, sum)) in out[i + start..i + start + count]
                        .iter_mut()
                        .zip(sums)
                        .enumerate()
                    {
                        qs[start + n] += q[start + n] * gain;
                        let y = *sum;
                        *dst += y * gain;
                        gain += step;
                    }
                    self.ramp = gain;
                    self.left -= count as u16;
                    self.pos += count;
                    start += count;
                }
            } else if V >= 21
                && !(V >= 30 && self.driven)
                && self.pos + (end - i) <= 19200
                && self.speed == 0.
                && self.damper == 0.
                && self.release == 1.
                && self.loss == 1.
                && self.brake == 1.
            {
                // No damping or release can change inside a held segment. Keep
                // recurrence order identical to the general release path.
                for (n, (dst, sum)) in out[i..end].iter_mut().zip(buf).enumerate() {
                    qs[n] += q[n];
                    let y = *sum;
                    *dst += self.impact_sample::<V, K>(b, weights, plain, y);
                    self.pos += 1;
                }
            } else if self.pos >= 19200
                && self.speed == 0.
                && self.damper == 0.
                && self.release == 1.
                && self.loss == 1.
                && (V != 4 || self.pos + end - i <= 408000)
            {
                for (n, (dst, sum)) in out[i..end].iter_mut().zip(buf).enumerate() {
                    qs[n] += q[n];
                    *dst += *sum;
                }
                self.pos += end - i;
            } else if V >= 30
                && !self.driven
                && self.soft_stop == 0.
                && self.damper > 0.
                && (self.pos >= 19200 || self.pos + buf.len() <= 19200)
            {
                // Split before entering the sample loop. Driven notes and segments
                // straddling the end of the noise tail stay on the original path.
                let live = match (self.pos < 19200, self.speed > 0.) {
                    (true, true) => self.released::<V, K, true, true>(
                        b,
                        key,
                        buf,
                        &q,
                        qs,
                        &mut out[i..end],
                        weights,
                        plain,
                    ),
                    (true, false) => self.released::<V, K, true, false>(
                        b,
                        key,
                        buf,
                        &q,
                        qs,
                        &mut out[i..end],
                        weights,
                        plain,
                    ),
                    (false, true) => self.released::<V, K, false, true>(
                        b,
                        key,
                        buf,
                        &q,
                        qs,
                        &mut out[i..end],
                        weights,
                        plain,
                    ),
                    (false, false) => self.released::<V, K, false, false>(
                        b,
                        key,
                        buf,
                        &q,
                        qs,
                        &mut out[i..end],
                        weights,
                        plain,
                    ),
                };
                if !live {
                    return;
                }
            } else {
                for (n, (dst, sum)) in out[i..end].iter_mut().zip(buf).enumerate() {
                    let mut y = *sum;
                    let mut imag = q[n];
                    if V >= 30 && self.driven {
                        if self.left == 0 {
                            self.retarget(key);
                        }
                        imag *= self.ramp;
                        y = self.follow(key, y);
                    }
                    if self.pos < 19200 {
                        y = self.impact_sample::<V, K>(b, weights, plain, y);
                    }
                    if V >= 6 && self.damper > 0. && (V >= 8 || self.contact < 60000) {
                        if self.ratio == 0. || matches!(self.contact, 12000 | 31200 | 60000) {
                            let [a, b, c] = key.damper;
                            let slope = match self.contact {
                                0..12000 => a * 4.,
                                12000..31200 => (b - a) / 0.4,
                                31200..60000 => (c - b) / 0.6,
                                _ if V >= 8 => 3.5,
                                _ => 0.,
                            };
                            self.ratio = 10f32.powf(-self.damper * slope / (20. * FS))
                        }
                        self.loss *= self.ratio;
                        self.contact = (self.contact + 1).min(60001);
                        if V >= 8 && self.loss < 1e-6 {
                            self.pitch = 0;
                            return;
                        }
                    }

                    let a = if V == 4 {
                        (self.release as f32).min((432000 - self.pos) as f32 / 24000.)
                    } else {
                        self.release as f32
                    };
                    if V >= 8 {
                        if self.speed > 0. {
                            let idx = ((1. - a) * 128.).clamp(0., 191.999);
                            let k = idx as usize;
                            let gain =
                                b.brake[k] + (idx - k as f32) * (b.brake[k + 1] - b.brake[k]);
                            let dry = smooth(a.max(0.));
                            let g = dry + (gain - dry) * self.soft_stop;
                            self.brake = g.clamp((self.brake - 1. / 240.).max(0.), self.brake);
                        }
                        qs[n] += imag * self.brake.min(self.loss);
                        *dst += y * self.brake.min(self.loss)
                    } else if V >= 6 {
                        *dst += y * smooth(a).min(self.loss)
                    } else {
                        *dst += y * a * a * (3. - 2. * a);
                    }
                    self.release = if V == 4 {
                        (self.release as f32 - self.speed as f32) as f64
                    } else {
                        self.release - self.speed
                    };
                    self.pos += 1;
                    if (V < 8 && self.release <= 0.)
                        || (V >= 8 && (self.brake <= 1e-5 || self.release <= -0.5))
                    {
                        self.pitch = 0;
                        return;
                    }
                }
            }
            i = end;
            if self.tick < 148 && self.pos == b.times[self.tick + 1] {
                self.tick += 1;
                if V == 4 && self.tick == 148 {
                    self.pitch = 0;
                    return;
                }
            }
        }
    }
    pub fn render<const V: u8>(&mut self, b: &Bank, out: &mut [f32]) {
        #[cfg(feature = "scratch")]
        self.shared::<V>(
            b,
            out,
            &mut [[0.; 8]; 128],
            &mut [0.; 128],
            &mut [[0.; 8]; 128],
        );
        #[cfg(not(feature = "scratch"))]
        self.shared::<V>(b, out);
    }
    #[inline]
    pub fn shared<const V: u8>(
        &mut self,
        b: &Bank,
        out: &mut [f32],
        #[cfg(feature = "scratch")] buffer: &mut [[f32; 8]; 128],
        lateral: &mut [f32],
        quad: &mut [[f32; 8]; 128],
    ) {
        let key = &b.keys[self.pitch - 21];
        match key.k {
            24 => self.run::<V, 24>(
                b,
                key,
                out,
                #[cfg(feature = "scratch")]
                buffer,
                lateral,
                quad,
            ),
            32 => self.run::<V, 32>(
                b,
                key,
                out,
                #[cfg(feature = "scratch")]
                buffer,
                lateral,
                quad,
            ),
            _ => self.run::<V, 40>(
                b,
                key,
                out,
                #[cfg(feature = "scratch")]
                buffer,
                lateral,
                quad,
            ),
        }
    }
}

#[inline(always)]
fn decode(src: &[u16], dst: &mut [f32]) {
    assert_eq!(src.len(), dst.len());
    let mut i = 0;
    #[cfg(all(target_arch = "x86_64", target_feature = "f16c"))]
    {
        use std::arch::x86_64::*;
        while i + 8 <= src.len() {
            // SAFETY: F16C is enabled at compile time. Equal slice lengths
            // and the loop guard guarantee 8 readable u16 and 8 writable
            // f32 elements. Both pointers are unaligned and do not overlap.
            unsafe {
                let packed = _mm_loadu_si128(src.as_ptr().add(i).cast());
                _mm256_storeu_ps(dst.as_mut_ptr().add(i), _mm256_cvtph_ps(packed));
            }
            i += 8;
        }
    }
    while i < src.len() {
        let bits = src[i] as u32;
        let mag = bits & 32767;
        let x = if mag < 1024 {
            mag as f32 / 16777216.
        } else {
            f32::from_bits((mag << 13) + (112 << 23))
        };
        dst[i] = if bits >= 32768 { -x } else { x };
        i += 1
    }
}

impl Voice {
    #[inline(always)]
    fn plain_weights<const V: u8>(&self) -> [f32; 2] {
        let weights = [0.07 + 0.72 * ((self.v - 0.65) * 5.).clamp(0., 1.), 0.82];
        let weights = if V >= 7 {
            [
                (weights[0] + self.bright * 0.07) * (1. + 0.26 * self.ctl[5]),
                weights[1] * (1. + 0.35 * self.ctl[5] + 0.15 * self.ctl[6]),
            ]
        } else {
            weights
        };
        let weights = if V >= 8 {
            [
                weights[0] * (1. - 0.34 * self.shift.felt),
                weights[1] * (1. - 0.53 * self.shift.felt),
            ]
        } else {
            weights
        };
        weights
    }
}
#[cfg(feature = "salvo")]
impl Voice {
    #[inline]
    fn can_start(&self, pos: usize) -> bool {
        self.pitch != 0
            && self.pos == pos
            && self.tick == 0
            && self.treble_end > pos
            && !self.driven
            && self.protect
            && self.contact_shape.delayed
            && self.speed == 0.
            && self.damper == 0.
            && self.release == 1.
            && self.loss == 1.
            && self.brake == 1.
    }

    #[inline]
    fn compatible(&self, pos: usize, tick: usize, end: usize) -> bool {
        self.pitch != 0
            && self.pos == pos
            && self.tick == tick
            && self.treble_end >= end
            && !self.driven
            && self.protect
            && self.contact_shape.delayed
            && self.contact_shape.percept == 1
            && self.speed == 0.
            && self.damper == 0.
            && self.release == 1.
            && self.loss == 1.
            && self.brake == 1.
    }

    fn extend<const V: u8>(
        voices: &mut [Self; 8],
        b: &Bank,
        out: &mut [f32],
        sums: &mut [[f32; 8]; 128],
        lateral: &mut [f32],
        quad: &mut [[f32; 8]; 128],
    ) {
        let mut i = 0;
        while i < out.len() {
            let pos = voices[0].pos;
            let tick = voices[0].tick;
            let stop = b.times[tick + 1];
            let end = out.len().min(i + stop - pos);
            if pos == b.times[tick] {
                for v in voices.iter_mut() {
                    v.update::<V>(&b.keys[v.pitch - 21], stop);
                }
            }
            if pos >= 2400 {
                Self::follow_group::<V, false>(
                    voices,
                    b,
                    &mut out[i..end],
                    sums,
                    &mut lateral[i..end],
                    quad,
                );
            } else {
                Self::follow_group::<V, true>(
                    voices,
                    b,
                    &mut out[i..end],
                    sums,
                    &mut lateral[i..end],
                    quad,
                );
            }
            if voices[0].pos == stop {
                for v in voices.iter_mut() {
                    v.tick += 1;
                }
            }
            i = end;
        }
    }

    #[inline(never)]
    fn follow_group<const V: u8, const CONTACT: bool>(
        voices: &mut [Self; 8],
        b: &Bank,
        out: &mut [f32],
        sums: &mut [[f32; 8]; 128],
        lateral: &mut [f32],
        quad: &mut [[f32; 8]; 128],
    ) {
        let pos = voices[0].pos;
        let mut storage = AlignedFrames([[0.; 8]; 128]);
        let tone = &mut storage.0;
        let buf = &mut sums[..out.len()];
        let mut weight = [[0.; 8]; 2];
        let mut plain = [[0.; 8]; 2];
        let mut env = [[0.; 8]; 2];
        let mut step = [[0.; 8]; 2];
        let mut z0 = [[0.; 8]; 2];
        let mut z1 = [[0.; 8]; 2];
        for (l, v) in voices.iter_mut().enumerate() {
            let key = &b.keys[v.pitch - 21];
            let mut q = [0f32; 128];
            match key.k {
                24 => v.oscillators::<24>(key, buf, &mut q, quad),
                32 => v.oscillators::<32>(key, buf, &mut q, quad),
                _ => v.oscillators::<40>(key, buf, &mut q, quad),
            }
            tiled_field(tone, buf, l, lateral, &q, v.field);
            let w = v.plain_weights::<V>();
            for j in 0..2 {
                let h = 2 * key.k + j;
                plain[j][l] = w[j];
                weight[j][l] = w[j] * v.texture[j];
                env[j][l] = v.env[h];
                step[j][l] = v.step[h];
                z0[j][l] = v.z[j][0];
                z1[j][l] = v.z[j][1];
            }
        }
        let mut post = voices.each_ref().map(|v| v.contact_shape.post);
        let slope = voices.each_ref().map(|v| v.contact_shape.slope);
        let mut seed = voices.each_ref().map(|v| v.seed);
        let mut p = voices.each_ref().map(|v| v.noise_mem[0]);
        let mut q = voices.each_ref().map(|v| v.noise_mem[1]);
        let lp = voices.each_ref().map(|v| v.lp);
        let inv = voices.each_ref().map(|v| v.contact_shape.inv);
        let colour = voices.each_ref().map(|v| v.contact_shape.colour);
        let rise = voices.each_ref().map(|v| v.contact_shape.rise);
        let residual = voices.each_ref().map(|v| v.contact_shape.residual);
        let mut prev = voices.each_ref().map(|v| v.contact_shape.prev);
        let mut last = voices.each_ref().map(|v| v.contact_shape.last);
        for offset in 0..out.len() {
            let t = pos + offset;
            let mut input = [0f32; 8];
            for l in 0..8 {
                let mut a = seed[l];
                a ^= a << 13;
                a ^= a >> 17;
                a ^= a << 5;
                seed[l] = a;
                let x = a as i32 as f32 * (1. / 2147483648.);
                input[l] = x + lp[l] * (0.33 * (x + q[l]) + 0.66 * p[l] - x);
                q[l] = p[l];
                p[l] = x;
            }
            let mut noise = [0f32; 8];
            for j in 0..2 {
                let f = b.filters[j];
                for l in 0..8 {
                    let x = input[l];
                    let val = f[0] * x + z0[j][l];
                    z0[j][l] = z1[j][l] - f[1] * val;
                    z1[j][l] = -f[0] * x - f[2] * val;
                    let gain = if CONTACT && t < 384 {
                        if t < 288 {
                            plain[j][l]
                        } else {
                            let alpha = (t - 288) as f32 * (1. / 96.);
                            let mix = alpha * alpha * (3. - 2. * alpha);
                            plain[j][l] + mix * (weight[j][l] - plain[j][l])
                        }
                    } else {
                        weight[j][l]
                    };
                    noise[l] += env[j][l] * gain * val;
                    env[j][l] += step[j][l];
                }
            }

            let u = t as f32;
            let level = ((19200 - t) as f32 / 14400.).min(1.);
            let mut mixed = [0.; 8];
            if CONTACT && t < 2400 {
                let fade = (1. - u / 2400.).min(0.75) * (1. / 0.75);
                let ramp = ((u - 192.) * (1. / 96.)).clamp(0., 1.);
                let a = (u - 192.) * (1. / 960.);
                let w = 4. * a * (1. - a);
                for l in 0..8 {
                    let s = (1. - u * inv[l]).max(0.);
                    let envelope = 1. + rise[l] * s * s * (3. - 2. * s);
                    let x = tone[offset][l];
                    let n = noise[l] * level;
                    let tilt = (x - prev[l]) * colour[l];
                    prev[l] = x;
                    let y = envelope * (x + n + fade * (tilt + residual[l] * n));
                    let d = y - last[l];
                    last[l] = y;
                    let z = y + ramp * (slope[l] * (1. - u / 2400.) * d);
                    mixed[l] = if t < 1152 {
                        let delta = -0.22 * (z - post[l]);
                        post[l] = z;
                        z + w * w * delta
                    } else {
                        z
                    };
                }
            } else {
                for l in 0..8 {
                    mixed[l] = tone[offset][l] + noise[l] * level;
                }
            }
            tone[offset] = mixed;
        }
        mix_ordered(out, &mut tone[..out.len()]);
        for (l, v) in voices.iter_mut().enumerate() {
            v.pos += out.len();
            v.seed = seed[l];
            v.noise_mem = [p[l], q[l]];
            if CONTACT {
                v.contact_shape.prev = prev[l];
                v.contact_shape.last = last[l];
                v.contact_shape.post = post[l];
            }
            for j in 0..2 {
                v.z[j] = [z0[j][l], z1[j][l]];
                v.env[2 * b.keys[v.pitch - 21].k + j] = env[j][l];
            }
        }
    }

    pub(super) fn dispatch<const V: u8>(
        voices: &mut [Self],
        b: &Bank,
        out: &mut [f32],
        sums: &mut [[f32; 8]; 128],
        lateral: &mut [f32],
        quad: &mut [[f32; 8]; 128],
    ) {
        let mut i = 0;
        let limit = 192.min(b.times[1]);
        while i < voices.len() {
            let v = &voices[i];
            if v.pitch == 0 {
                i += 1;
                continue;
            }
            if V >= 30
                && out.len() >= 16
                && v.pos + out.len() <= limit
                && i + 8 <= voices.len()
                && voices[i..i + 8].iter().all(|a| a.can_start(v.pos))
            {
                Self::salvo::<V>(
                    (&mut voices[i..i + 8]).try_into().unwrap(),
                    b,
                    out,
                    sums,
                    lateral,
                    quad,
                );
                i += 8;
            } else if V == 30
                && out.len() >= 16
                && v.pos >= 192
                && v.tick < 148
                && v.pos + out.len() <= if cfg!(long_hold) { 19200 } else { 2400 }
                && i + 8 <= voices.len()
                && voices[i..i + 8]
                    .iter()
                    .all(|a| a.compatible(v.pos, v.tick, v.pos + out.len()))
            {
                Self::extend::<V>(
                    (&mut voices[i..i + 8]).try_into().unwrap(),
                    b,
                    out,
                    sums,
                    lateral,
                    quad,
                );
                i += 8;
            } else {
                voices[i].shared::<V>(b, out, sums, lateral, quad);
                i += 1;
            }
        }
    }

    #[inline(never)]
    fn salvo<const V: u8>(
        voices: &mut [Self; 8],
        b: &Bank,
        out: &mut [f32],
        sums: &mut [[f32; 8]; 128],
        lateral: &mut [f32],
        quad: &mut [[f32; 8]; 128],
    ) {
        #[cfg(probe_groups)]
        super::GROUPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let pos = voices[0].pos;
        let mut storage = AlignedFrames([[0f32; 8]; 128]);
        let tone = &mut storage.0;
        let mut weight = [[0f32; 8]; 2];
        let mut env = [[0f32; 8]; 2];
        let mut step = [[0f32; 8]; 2];
        let mut z0 = [[0f32; 8]; 2];
        let mut z1 = [[0f32; 8]; 2];
        let mut pulse = [[0f32; 8]; 13];
        let buf = &mut sums[..out.len()];
        for (l, v) in voices.iter_mut().enumerate() {
            let key = &b.keys[v.pitch - 21];
            if pos == 0 {
                v.update::<V>(key, b.times[1]);
            }
            let mut q = [0f32; 128];
            match key.k {
                24 => v.oscillators::<24>(key, buf, &mut q, quad),
                32 => v.oscillators::<32>(key, buf, &mut q, quad),
                _ => v.oscillators::<40>(key, buf, &mut q, quad),
            }
            tiled_field(tone, buf, l, lateral, &q, v.field);
            let w = v.plain_weights::<V>();
            for j in 0..2 {
                let h = 2 * key.k + j;
                weight[j][l] = w[j];
                env[j][l] = v.env[h];
                step[j][l] = v.step[h];
                z0[j][l] = v.z[j][0];
                z1[j][l] = v.z[j][1];
            }
            for (row, &p) in pulse.iter_mut().zip(&v.contact_shape.pulse) {
                row[l] = p;
            }
        }
        let mut seed = voices.each_ref().map(|v| v.seed);
        let mut p = voices.each_ref().map(|v| v.noise_mem[0]);
        let mut q = voices.each_ref().map(|v| v.noise_mem[1]);
        let lp = voices.each_ref().map(|v| v.lp);
        let inv = voices.each_ref().map(|v| v.contact_shape.inv);
        let colour = voices.each_ref().map(|v| v.contact_shape.colour);
        let rise = voices.each_ref().map(|v| v.contact_shape.rise);
        let residual = voices.each_ref().map(|v| v.contact_shape.residual);
        let mut prev = voices.each_ref().map(|v| v.contact_shape.prev);
        let mut last = [0f32; 8];
        for offset in 0..out.len() {
            let t = pos + offset;
            let mut input = [0f32; 8];
            for l in 0..8 {
                let mut a = seed[l];
                a ^= a << 13;
                a ^= a >> 17;
                a ^= a << 5;
                seed[l] = a;
                let x = a as i32 as f32 * (1. / 2147483648.);
                input[l] = x + lp[l] * (0.33 * (x + q[l]) + 0.66 * p[l] - x);
                q[l] = p[l];
                p[l] = x;
            }
            let mut noise = [0f32; 8];
            for j in 0..2 {
                let f = b.filters[j];
                for l in 0..8 {
                    let x = input[l];
                    let val = f[0] * x + z0[j][l];
                    z0[j][l] = z1[j][l] - f[1] * val;
                    z1[j][l] = -f[0] * x - f[2] * val;
                    noise[l] += env[j][l] * weight[j][l] * val;
                    env[j][l] += step[j][l];
                }
            }
            // Before frame 192 the noise gain and the contact fade are both
            // exactly one. The delayed differentiator starts on frame 192.
            let j = t >> 4;
            let w = (t & 15) as f32 * (1. / 16.);
            let mut mixed = [0f32; 8];
            for l in 0..8 {
                let a = tone[offset][l];
                let s = (1. - t as f32 * inv[l]).max(0.);
                let envelope = 1. + rise[l] * s * s * (3. - 2. * s);
                let tilt = (a - prev[l]) * colour[l];
                prev[l] = a;
                let y = envelope * (a + noise[l] + (tilt + residual[l] * noise[l]));
                last[l] = y;
                mixed[l] = y * (pulse[j][l] + w * (pulse[j + 1][l] - pulse[j][l]));
            }
            // Preserve voice addition order even in the presence of older voices.
            tone[offset] = mixed;
        }
        mix_ordered(out, &mut tone[..out.len()]);
        for (l, v) in voices.iter_mut().enumerate() {
            v.pos += out.len();
            if v.pos == b.times[1] {
                v.tick = 1;
            }
            v.seed = seed[l];
            v.noise_mem = [p[l], q[l]];
            v.contact_shape.prev = prev[l];
            v.contact_shape.last = last[l];
            for j in 0..2 {
                v.z[j] = [z0[j][l], z1[j][l]];
                v.env[2 * b.keys[v.pitch - 21].k + j] = env[j][l];
            }
        }
    }
}

#[inline(always)]
fn scalar(s: &[f32; 8]) -> f32 {
    ((s[0] + s[4]) + (s[2] + s[6])) + ((s[1] + s[5]) + (s[3] + s[7]))
}
#[inline(always)]
fn batch(s: &[[f32; 8]; 8]) -> [f32; 8] {
    #[cfg(all(simd_batch, target_arch = "x86_64", target_feature = "avx2"))]
    {
        use std::arch::x86_64::*;
        let mut out = [0f32; 8];
        // SAFETY: AVX2 is required at compile time. Each unaligned load reads
        // eight initialized f32s inside one row of the live immutable array.
        // Indices 0..4 and their offsets by four are all below eight. The
        // unaligned store covers exactly the separate local result. No pointer
        // escapes this block or outlives either borrow. Only registers are shuffled.
        unsafe {
            let half = |i: usize| {
                let a = _mm256_loadu_ps(s[i].as_ptr());
                let b = _mm256_loadu_ps(s[i + 4].as_ptr());
                _mm256_add_ps(
                    _mm256_permute2f128_ps::<0x20>(a, b),
                    _mm256_permute2f128_ps::<0x31>(a, b),
                )
            };
            let pair = |a, b| {
                _mm256_add_ps(
                    _mm256_shuffle_ps::<0x44>(a, b),
                    _mm256_shuffle_ps::<0xee>(a, b),
                )
            };
            let x = pair(half(0), half(1));
            let y = pair(half(2), half(3));
            _mm256_storeu_ps(
                out.as_mut_ptr(),
                _mm256_add_ps(
                    _mm256_shuffle_ps::<0x88>(x, y),
                    _mm256_shuffle_ps::<0xdd>(x, y),
                ),
            );
        }
        out
    }
    #[cfg(not(all(simd_batch, target_arch = "x86_64", target_feature = "avx2")))]
    std::array::from_fn(|i| scalar(&s[i]))
}
#[inline(always)]
fn transpose(t: &mut [[f32; 8]; 8]) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    {
        use std::arch::x86_64::*;
        // SAFETY: AVX2 is statically enabled. Each load and store operates on
        // exactly one initialized row of eight f32s with no alignment requirement.
        // Loads complete before any write. The exclusive array borrow spans the
        // entire operation, no alias to a row is held across a write and none
        // of the temporary raw pointers escape their own intrinsic call.
        unsafe {
            let a = t.each_ref().map(|r| _mm256_loadu_ps(r.as_ptr()));
            let mut u = [_mm256_setzero_ps(); 8];
            for i in [0, 4] {
                let x = _mm256_unpacklo_ps(a[i], a[i + 1]);
                let y = _mm256_unpackhi_ps(a[i], a[i + 1]);
                let z = _mm256_unpacklo_ps(a[i + 2], a[i + 3]);
                let w = _mm256_unpackhi_ps(a[i + 2], a[i + 3]);
                u[i] = _mm256_shuffle_ps::<0x44>(x, z);
                u[i + 1] = _mm256_shuffle_ps::<0xee>(x, z);
                u[i + 2] = _mm256_shuffle_ps::<0x44>(y, w);
                u[i + 3] = _mm256_shuffle_ps::<0xee>(y, w);
            }
            for i in 0..4 {
                _mm256_storeu_ps(
                    t[i].as_mut_ptr(),
                    _mm256_permute2f128_ps::<0x20>(u[i], u[i + 4]),
                );
                _mm256_storeu_ps(
                    t[i + 4].as_mut_ptr(),
                    _mm256_permute2f128_ps::<0x31>(u[i], u[i + 4]),
                );
            }
        }
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
    for i in 0..8 {
        for j in 0..i {
            let a = t[i][j];
            t[i][j] = t[j][i];
            t[j][i] = a;
        }
    }
}
#[inline(always)]
fn tiled_field(
    tone: &mut [[f32; 8]; 128],
    buf: &[[f32; 8]],
    lane: usize,
    lateral: &mut [f32],
    q: &[f32; 128],
    [p, w]: [f32; 2],
) {
    let (a, r) = buf.as_chunks::<8>();
    let (t, tail) = tone.split_at_mut(a.len() * 8);
    let (tiles, _) = t.as_chunks_mut::<8>();
    let (lat, lr) = lateral.as_chunks_mut::<8>();
    let (phase, qr) = q[..buf.len()].as_chunks::<8>();
    for (((dst, s), side), imag) in tiles.iter_mut().zip(a).zip(lat).zip(phase) {
        let real = batch(s);
        dst[lane] = real;
        for n in 0..8 {
            side[n] += p * real[n] + w * imag[n];
        }
    }
    if lane == 7 {
        for dst in tiles {
            transpose(dst);
        }
    }
    for (((dst, s), side), imag) in tail.iter_mut().zip(r).zip(lr).zip(qr) {
        dst[lane] = scalar(s);
        *side += p * dst[lane] + w * imag;
    }
}

// Reuse the consumed tone rows. Transposition changes the time layout
// but keeps voice 0..7 in the same accumulation order for every sample.
#[inline(always)]
fn mix_ordered(out: &mut [f32], tone: &mut [[f32; 8]]) {
    let (dst, rest) = out.as_chunks_mut::<8>();
    let (src, tail) = tone.as_chunks_mut::<8>();
    for (frames, tile) in dst.iter_mut().zip(src) {
        transpose(tile);
        for lane in tile {
            for t in 0..8 {
                frames[t] += lane[t];
            }
        }
    }
    for (frame, row) in rest.iter_mut().zip(tail) {
        for &x in row.iter() {
            *frame += x;
        }
    }
}
