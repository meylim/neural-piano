use std::f32::consts::TAU;
#[path = "action_memory.rs"]
mod action_memory;
#[path = "adapt.rs"]
mod adapt;
#[path = "bank.rs"]
mod bank;
#[path = "body.rs"]
mod body;
#[path = "contact_state.rs"]
mod contact;
#[path = "cov24.rs"]
mod cov24;
#[path = "event.rs"]
pub mod event;
#[path = "room_fdn.rs"]
mod fdn;
#[path = "felt.rs"]
pub mod felt;
#[path = "felt_weights.rs"]
mod felt_weights;
#[path = "field26.rs"]
mod field26;
#[path = "gain25.rs"]
mod gain25;
#[path = "hammer.rs"]
pub mod hammer;
#[path = "interaction.rs"]
mod interaction;
#[cfg(feature = "modal")]
#[path = "modal38.rs"]
mod modal38;
#[path = "pedals.rs"]
pub mod pedals;
#[path = "rail.rs"]
mod rail;
#[path = "rates.rs"]
mod rates;
#[path = "strings.rs"]
mod strings;
#[path = "texture.rs"]
pub mod texture;
#[path = "variation.rs"]
mod variation;
#[path = "k_voice.rs"]
mod voice;
#[path = "weights.rs"]
mod weights;
use bank::{Bank, Key};
use fdn::Fdn;
use voice::Voice;
const FS: f32 = 48000.;
fn smooth(x: f32) -> f32 {
    x * x * (3. - 2. * x)
}
#[derive(Default, Copy, Clone)]
struct History {
    last_gap: f32,
    previous: [f32; 5],
    last: u64,
    count: u32,
    density: f32,
    memory: hammer::Controls,
    velocity: f32,
}
pub struct Engine<const V: u8> {
    #[cfg(diagnostic)]
    pub local: bool,
    #[cfg(diagnostic)]
    pub controls: [f32; 12],
    #[cfg(feature = "modal")]
    modal: modal38::Modal,
    #[cfg(feature = "trace")]
    pub last_input: [f32; 24],
    #[cfg(feature = "trace")]
    pub touch_log: f32,
    #[cfg(feature = "trace")]
    pub raw6: f32,
    bank: Bank,
    body: body::Body,
    rates: [f32; 88],
    pub physics: u16,
    pub impact: u8,
    pub memory_mode: u8,
    pub protect: bool,
    pub motion: u8,
    pub texture: texture::Texture,
    pub percept: u8,
    pub rail: u8,
    pub felt_mode: u8,
    pub feedback_mode: u8,
    pub interact: u8,
    pub adapt: u8,
    pub variation_mode: u8,
    latent: [variation::Memory; 88],
    trace: [action_memory::ActionTrace; 88],
    event: Option<event::Event>,
    pub reuse: u8,
    table: Vec<f32>,
    recent_gain: [(f32, f32); 88],
    pub correction: u8,
    pub field: [[f32; 2]; 88],
    pub stereo: bool,
    pub dry: bool,
    pub probe_linear: bool,
    pub next_shape: Option<[f32; 24]>,
    fdn: Fdn,
    voices: Vec<Voice>,
    burst: Burst,
    observer: Option<Observer>,
    touch_head: Option<TouchHead>,
    pub hammer: Option<hammer::Hammer>,
    seed: u32,
    pub pedal_mask: u8,
    action: pedals::Action,
    soft: f32,
    sost: f32,
    ablation: u8,
    hist: [History; 88],
    serial: u32,
    clock: u64,
    onset: u64,
    prior: u64,
    pedal: f32,
    c: [f32; 80],
    s: [f32; 80],
    re: [f32; 80],
    im: [f32; 80],
    pressed: [bool; 80],
}
impl<const V: u8> Engine<V> {
    pub fn load(bank: &[u8], extension: &[u8]) -> Result<Self, String> {
        Self::prepare(bank, extension, None)
    }
    pub fn embedded(bank: &'static [u8], extension: &[u8]) -> Result<Self, String> {
        Self::prepare(bank, extension, Some(bank))
    }
    pub fn borrowed_bytes(&self) -> usize {
        self.bank
            .keys
            .iter()
            .map(|k| match &k.grid {
                std::borrow::Cow::Borrowed(x) => std::mem::size_of_val(*x),
                _ => 0,
            })
            .sum()
    }
    fn prepare(
        bank: &[u8],
        extension: &[u8],
        backing: Option<&'static [u8]>,
    ) -> Result<Self, String> {
        let texture = texture::Texture::new(bank);
        // Parse once during preparation, before any real-time processing.
        let (observer, extension) = Observer::parse(extension)?;
        let (touch_head, extension) = TouchHead::parse(extension)?;
        let (extension, event, correction) = if V >= 22 && extension.starts_with(b"PK22") {
            let mut r = bank::Read(extension);
            r.bytes::<4>()?;
            let mode = r.bytes::<1>()?[0];
            if !(1..=15).contains(&mode) {
                return Err("mode".into());
            }
            let n = r.int()?;
            let (common, contact) = r.0.split_at_checked(n).ok_or("packed size")?;
            (common, Some(event::Event::load(contact)?), mode)
        } else {
            (extension, None, 1)
        };
        let mut rates = rates::HZ;
        let bank = if V >= 10
            && (bank.len() == 9596372 || bank.starts_with(b"PN11") && bank.len() == 9071892)
        {
            let (primary, suffix) = bank.split_at(bank.len() - 356);
            if &suffix[..4] != b"RATE" {
                return Err("rates tag".into());
            }
            for (f, data) in rates.iter_mut().zip(suffix[4..].chunks_exact(4)) {
                *f = f32::from_le_bytes(data.try_into().unwrap());
                if !(0.1..=4.).contains(f) {
                    return Err("beat rate".into());
                }
            }
            primary
        } else {
            bank
        };
        let (bank, fdn) = if V >= 7 {
            bank::parse::<6>(bank, &[], backing)?
        } else {
            bank::load::<V>(bank, extension)?
        };
        let hammer = if V >= 7 && !extension.is_empty() {
            Some(hammer::Hammer::load(extension)?)
        } else {
            None
        };
        let w = std::array::from_fn::<_, 80, _>(|i| {
            TAU * (440. * ((i as f32 - 48.) / 12.).exp2()) / FS
        });
        // Touch all kernel variants and hot data before the first callback.
        // These scratch voices are discarded. No engine clocks or audio
        // histories are advanced, including in the diffusion network.
        #[cfg(not(feature = "cold"))]
        {
            let mut scratch = [0.; 128];
            for m in 21..=108 {
                let mut voice = Voice::EMPTY;
                voice.start::<V>(&bank.keys[m - 21], m, 0.5, 1, 1., 0.5);
                voice.render::<V>(&bank, std::hint::black_box(&mut scratch));
            }
        }
        let mut engine = Self {
            #[cfg(feature = "modal")]
            modal: modal38::Modal::new(&bank, V >= 15),
            #[cfg(feature = "trace")]
            last_input: [0.; 24],
            #[cfg(feature = "trace")]
            touch_log: 0.,
            #[cfg(feature = "trace")]
            raw6: 0.,
            reuse: 2,
            table: Vec::new(),
            recent_gain: [(0., 0.); 88],
            body: body::Body::new(),
            rates,
            #[cfg(diagnostic)]
            local: false,
            #[cfg(diagnostic)]
            controls: [0.; 12],
            physics: 0,
            event,
            correction,
            trace: [action_memory::ActionTrace::default(); 88],
            memory_mode: 4,
            protect: true,
            motion: 0,
            texture,
            percept: 1,
            rail: 55,
            felt_mode: 0,
            feedback_mode: 0,
            interact: 10,
            adapt: 1,
            variation_mode: 1,
            latent: [variation::Memory::default(); 88],
            impact: if V >= 21 { 15 } else { 0 },
            field: [[0., 1.]; 88],
            stereo: false,
            dry: false,
            probe_linear: false,
            next_shape: None,
            bank,
            fdn,
            observer,
            touch_head,
            hammer,
            seed: hammer::DEFAULT_SEED,
            pedal_mask: 0,
            action: pedals::Action::default(),
            soft: 0.,
            sost: 0.,
            ablation: 0,
            burst: Burst {
                cache: Contributions::EMPTY,
                tree: [0; 256],
                keys: [0; 88],
                count: 0,
            },
            voices: vec![Voice::EMPTY; 128],
            hist: [History::default(); 88],
            serial: 0,
            clock: 0,
            onset: 0,
            prior: 0,
            pedal: 0.,
            c: w.map(f32::cos),
            s: w.map(f32::sin),
            re: [0.; 80],
            im: [0.; 80],
            pressed: [false; 80],
        };
        engine.prepare_slopes();
        Ok(engine)
    }
    pub fn modal_bytes(&self) -> usize {
        #[cfg(feature = "modal")]
        {
            self.modal.bytes()
        }
        #[cfg(not(feature = "modal"))]
        {
            0
        }
    }
    pub fn event(&self) -> Option<&event::Event> {
        self.event.as_ref()
    }
    /// Preparation only. Replacing a model invalidates all event-only predictions.
    pub fn replace_event(&mut self, model: event::Event) {
        self.event = Some(model);
        self.prepare_slopes();
    }
    fn prepare_slopes(&mut self) {
        self.recent_gain.fill((0., 0.));
        self.table.clear();
        if V < 29 || self.correction != 12 {
            return;
        }
        if let Some(model) = &self.event {
            self.table.reserve_exact(88 * 127);
            for m in 21..=108 {
                for k in 1..=127 {
                    let y = model.predict(self.strike_features(m, k as f32 / 127.));
                    self.table.push(0.35 * y[6] + 0.20 * y[7]);
                }
            }
        }
    }
    // The history-dependent hammer still runs for every strike. Only the static
    // bank decoder can be reused. Non-MIDI velocities are never rounded.
    fn slope(&mut self, m: usize, v: f32) -> f32 {
        let i = m - 21;
        if self.reuse != 0 && self.recent_gain[i].0 == v {
            return self.recent_gain[i].1;
        }
        let k = (v * 127. + 0.5) as usize;
        let value = if self.reuse == 2
            && k >= 1
            && k <= 127
            && v == k as f32 / 127.
            && self.table.len() == 88 * 127
        {
            self.table[i * 127 + k - 1]
        } else {
            let y = self
                .event
                .as_ref()
                .unwrap()
                .predict(self.strike_features(m, v));
            0.35 * y[6] + 0.20 * y[7]
        };
        self.recent_gain[i] = (v, value);
        value
    }
    pub fn seed(&mut self, seed: u32) {
        self.seed = seed
    }
    pub fn ablate(&mut self, mask: u8) {
        self.ablation = mask
    }
    // Offline probe, used after one isolated note_on and before rendering.
    pub fn probe_shape(&mut self, m: usize, delta: &[f32; 24], slope: Option<f32>) -> f32 {
        assert_eq!(self.active(), 1);
        let voice = self.voices.iter_mut().find(|v| v.pitch == m).unwrap();
        let initial = voice.contact_shape.slope;
        if let Some(q) = slope {
            voice.contact_shape.slope = q;
        }
        voice.shape(&self.bank.keys[m - 21], delta);
        initial
    }
    pub fn active(&self) -> usize {
        self.voices.iter().filter(|v| v.pitch != 0).count()
    }
    pub fn cc(&mut self, k: u8, v: u8) {
        if v > 127 {
            return;
        }
        let p = v as f32 / 127.;
        match k {
            64 => self.pedal(p),
            66 if V >= 8 => {
                if V >= 9 {
                    self.body
                        .touch(2, (self.sost - p).abs() * 0.00055, self.physics)
                }
                self.sost = p;
                if V >= 27 && self.rail & 2 != 0 && v >= 64 && !self.action.middle {
                    self.action.latch(true, &self.pressed, 0.);
                    for key in 21..90 {
                        if pedals::depth(key, rail::lift(self.pedal, self.rail)) >= 0.88 {
                            self.action.captured |= 1u128 << (key - 21);
                        }
                    }
                } else {
                    self.action.latch(v >= 64, &self.pressed, self.pedal);
                }
                self.refresh();
            }
            67 if V >= 8 => {
                if V >= 9 {
                    self.body
                        .touch(2, (self.action.shift - p).abs() * 0.00036, self.physics)
                }
                self.action.shift = p;
                self.action.moving = true;
            }
            _ => (),
        }
    }
    fn refresh(&mut self) {
        self.burst.count = 0;
        for v in &mut self.voices {
            if v.pitch != 0 && !v.down {
                let p = if self.action.latched(v.pitch) {
                    1.
                } else {
                    if v.pitch >= 90 && self.pedal_mask & 16 != 0 {
                        self.pedal
                    } else {
                        pedals::depth(
                            v.pitch,
                            if V >= 27 {
                                rail::lift(self.pedal, self.rail)
                            } else {
                                self.pedal
                            },
                        )
                    }
                };
                v.damp::<V>(p)
            }
        }
    }
    pub fn pedal(&mut self, depth: f32) {
        self.burst.count = 0;
        if !depth.is_finite() {
            return;
        }
        let p = if V == 4 {
            (depth >= 0.5) as u8 as f32
        } else {
            depth.clamp(0., 1.)
        };
        if V >= 8 {
            if V >= 9 {
                self.body
                    .touch(2, (self.action.sustain - p).abs() * 0.00064, self.physics)
            }
            self.action.sustain = p;
            self.action.moving = true;
            return;
        }
        if p == self.pedal {
            return;
        }
        self.pedal = p;
        for v in &mut self.voices {
            if v.pitch != 0 && !v.down {
                v.damp::<V>(p)
            }
        }
    }
    pub fn off(&mut self, m: usize) {
        self.burst.count = 0;
        if !(21..=108).contains(&m) {
            return;
        }
        if m < 101 {
            self.pressed[m - 21] = false
        }
        if V >= 23 {
            self.trace[m - 21].release(self.clock);
        }
        for v in &mut self.voices {
            if v.pitch == m && v.down {
                if V >= 9 {
                    self.body.touch(0, 0.00017, self.physics);
                    if m < 90 && !self.action.latched(m) {
                        self.body
                            .touch(1, 0.00046 * (1. - self.pedal), self.physics)
                    }
                }
                v.down = false;
                v.damp::<V>(if V >= 8 {
                    if self.action.latched(m) {
                        1.
                    } else {
                        if m >= 90 && self.pedal_mask & 16 != 0 {
                            self.pedal
                        } else {
                            pedals::depth(
                                m,
                                if V >= 27 {
                                    rail::lift(self.pedal, self.rail)
                                } else {
                                    self.pedal
                                },
                            )
                        }
                    }
                } else {
                    self.pedal
                })
            }
        }
    }
    /// Offline observation only. The activation path uses its existing state traversal.
    pub fn feedback_probe(&self, m: usize) -> [f32; 3] {
        let mut out = [0.; 3];
        if (21..=108).contains(&m) {
            for a in self.voices.iter().filter(|a| a.pitch == m) {
                for mode in 0..3 {
                    out[mode] += a.feedback(self.bank.keys[m - 21].k, mode as u8);
                }
            }
        }
        out
    }
    pub fn on(&mut self, m: usize, v: f32) {
        if !(21..=108).contains(&m) {
            return;
        }
        if !v.is_finite() || v <= 0. {
            self.off(m);
            return;
        }
        let v = v.min(1.);
        if m < 101 {
            self.pressed[m - 21] = true
        }
        let cached = self.burst.count >= 2;
        let best = if cached {
            if self.burst.count == 2 {
                self.burst.build(&self.voices);
                self.burst.count = 3;
            }
            127 - (self.burst.tree[1] & 127)
        } else {
            self.burst.count += 1;
            let (mut best, mut score) = (0, 0);
            for (i, a) in self.voices.iter().enumerate() {
                if a.pitch == 0 {
                    best = i;
                    break;
                }
                let rank =
                    1 + a.pos + (!a.down as usize) * 576000 + ((a.speed > 0.) as usize) * 1152000;
                if rank > score {
                    score = rank;
                    best = i
                }
            }
            best
        };
        let old = self.voices[best].pitch;
        let mut ctl = [0.; 8];
        let mut phase_offset = 0.;
        let mut transfer = 1.;
        let mut motion26 = 0.;
        let mut velocity = 0.;
        let mut repeat = 0.;
        let mut dv = [0.; 6];
        let mut context = action_memory::Response::default();
        if V != 4 {
            #[cfg(diagnostic)]
            if self.clock != self.onset {
                self.prior = self.onset;
                self.onset = self.clock
            }
            let h = &mut self.hist[m - 21];
            let mut previous = [0.; 5];
            let gap = (self.clock - h.last) as f32 / FS;
            // Repetition belongs to this key. Other notes still excite the soundboard.
            #[cfg(not(diagnostic))]
            let direct = 1.0_f32;
            #[cfg(diagnostic)]
            let direct = if self.local || h.last == self.prior {
                1.0_f32
            } else {
                0.05_f32
            };
            let close = (1. - (h.velocity - v).abs() * 12.).clamp(0., 1.);
            let recent =
                ((0.72 - gap) / 0.34).clamp(0., 1.) * direct * (0.04 + 0.96 * close * close);
            let n = h.count;
            if V >= 24 {
                dv = self.latent[m - 21].hit(self.seed, m, n, v, gap, self.variation_mode);
            }
            if V >= 23 {
                context = self.trace[m - 21].strike(self.clock, gap, v, n != 0, self.memory_mode);
            }
            if n != 0 {
                let motion = if V >= 6 {
                    let hash = n.wrapping_mul(2654435761).rotate_left(11)
                        ^ ((m as u32).wrapping_mul(3266489917));
                    (if n & 1 == 1 { 1. } else { -0.1 })
                        + 0.24 * ((hash >> 16) as f32 / 65535. - 0.5)
                } else {
                    (if n & 1 == 1 { 0.86 } else { -0.31 }) + 0.09 * (n % 3) as f32
                };
                repeat = recent * motion
            }
            if V >= 7 {
                let mut re = 0.;
                let mut im = 0.;
                let mut energy = 0.;
                let mut held = 0f32;
                let mut collect = |a: &Voice| {
                    let (x, y, power) = a.state(self.bank.keys[m - 21].k);
                    velocity += a.feedback(self.bank.keys[m - 21].k, self.feedback_mode);
                    re += x;
                    im += y;
                    energy += power;
                    if a.down {
                        held = 1.
                    }
                };
                if cached && self.burst.keys[m - 21].count_ones() >= 8 {
                    let (z, h) = self.burst.cache.sum(
                        self.burst.keys[m - 21],
                        &self.voices,
                        self.bank.keys[m - 21].k,
                        self.feedback_mode,
                    );
                    [re, im, energy, velocity] = z;
                    held = h;
                } else if cached {
                    let mut keys = self.burst.keys[m - 21];
                    while keys != 0 {
                        let i = keys.trailing_zeros() as usize;
                        keys &= keys - 1;
                        collect(&self.voices[i]);
                    }
                } else {
                    for a in self.voices.iter().filter(|a| a.pitch == m) {
                        collect(a);
                    }
                }
                if V >= 26 {
                    motion26 = (im * 24.).clamp(-1., 1.);
                }
                let sym = if m < 101 { self.re[m - 21] * 6000. } else { 0. };
                let recent = if n == 0 {
                    0.
                } else {
                    (1. - gap / 1.2).clamp(0., 1.)
                };
                h.density = h.density * 0.6 * recent + 0.4 * recent;
                let [z1, z2] = hammer::latent(self.seed, m, n);
                let mut x = [
                    (m - 21) as f32 / 87.,
                    v,
                    h.velocity,
                    recent,
                    h.density,
                    (energy * 16.).min(1.),
                    (re * 24.).clamp(-1., 1.),
                    (im * 24.).clamp(-1., 1.),
                    recent.powi(4),
                    1. - held.max(if V >= 8 && self.action.latched(m) {
                        1.
                    } else {
                        self.pedal
                    }),
                    self.pedal,
                    sym.clamp(-1., 1.),
                    if self.pedal_mask & 8 == 0 {
                        self.sost
                    } else {
                        0.
                    },
                    if self.pedal_mask & 8 == 0 {
                        self.soft
                    } else {
                        0.
                    },
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                    0.,
                    z1,
                    z2,
                    v - h.velocity,
                    held,
                ];
                let key = &self.bank.keys[m - 21];
                let z = ((v - 0.14) / 0.19).clamp(0., 4.);
                let l = (z as usize).min(3);
                let w = z - l as f32;
                for row in 0..2 {
                    x[14 + row] = (key.rr[row][l] * (1. - w) + key.rr[row][l + 1] * w)
                        / if row == 0 { 3. } else { 1. }
                }
                for row in 0..4 {
                    let avg = |layer: usize| {
                        let j = (4 * layer + row) * key.k;
                        key.take[j..j + 4].iter().sum::<f32>() * 0.25
                    };
                    x[16 + row] = (avg(l) * (1. - w) + avg(l + 1) * w)
                        / if row % 2 == 0 {
                            6.
                        } else {
                            std::f32::consts::PI
                        }
                }
                if V >= 23 && self.memory_mode == 4 && n != 0 {
                    // Estimated load, recovery and signed contrast modulate existing controls.
                    // The controller sees only values from past strikes, never the next note.
                    x[4] = (x[4] + 0.22 * context.loading).min(1.);
                    x[8] = x[8].max(context.recovery);
                    x[22] = (x[22] + 0.15 * context.contrast).clamp(-1., 1.);
                }
                if self.ablation & 1 != 0 {
                    x[20..22].fill(0.)
                }
                if self.ablation & 2 != 0 {
                    x[5..14].fill(0.)
                }
                if self.ablation & 4 != 0 {
                    x[2..5].fill(0.);
                    x[22..].fill(0.);
                    h.memory = [0.; 8]
                }
                #[cfg(feature = "trace")]
                {
                    self.raw6 = x[6];
                }
                if let Some(obs) = &self.observer {
                    previous = [x[6], x[7], x[20], x[21], 0.];
                    x[6] = obs.apply(&x, &h.previous);
                }
                #[cfg(feature = "trace")]
                {
                    self.last_input = x;
                    self.touch_log = 0.;
                }
                ctl = match &self.hammer {
                    Some(model) => model.infer(&x, &mut h.memory),
                    None => hammer::prior(&x),
                };
                let gate = (0.045 + 0.93 * recent * direct.sqrt() + 0.26 * x[5]).min(1.);
                #[cfg(diagnostic)]
                {
                    self.controls = [
                        direct,
                        gate,
                        x[5],
                        x[6],
                        x[7],
                        x[11],
                        context.recovery,
                        context.loading,
                        0.,
                        0.,
                        0.,
                        0.,
                    ];
                }
                for y in &mut ctl {
                    *y *= gate
                }
                if self.ablation & 8 != 0 {
                    ctl = [0.; 8]
                }
                if self.ablation & 16 == 0 {
                    // Reduce the two-hit cycle while preserving measured contrast.
                    let certainty = (1. - x[15]).clamp(0.2, 1.5);
                    let variation =
                        (1.5 * ctl[2] + 1.25 * ctl[7] + 0.35 * ctl[0]).clamp(-0.75, 0.75);
                    phase_offset = repeat * 0.06 * certainty + 1.65 * recent * direct * variation;
                    repeat *= 1. - 0.13 * ((m as f32 - 78.) / 10.).clamp(0., 1.);
                }
                if V >= 12 && self.physics & 8192 == 0 && n != 0 {
                    // Carry the model's phase/contact response into the next strike.
                    // Preserve the measured mean contrast without forcing an A/B loop.
                    let state = (2.0 * ctl[2] + 1.5 * ctl[7] + 0.7 * ctl[0] + 0.26 * x[6]
                        - 0.18 * x[7])
                        .clamp(-1., 1.);
                    let strength = (recent * direct.sqrt() * (0.35 + 0.65 * close)).min(1.);
                    let gain = 1.;
                    let correction = (ctl[0] - gate * hammer::prior(&x)[0]).clamp(-0.2, 0.2);
                    let touch = (4.8 * correction + 0.65 * state).clamp(-1., 1.);
                    let touch = match &self.touch_head {
                        Some(head) => head.apply(
                            &x,
                            touch,
                            m,
                            if n >= 2 { (gap - h.last_gap).abs() } else { 0. },
                        ),
                        None => touch,
                    };
                    previous[4] = touch;
                    #[cfg(feature = "trace")]
                    {
                        self.touch_log = touch;
                    }
                    let depth = strength * gain;
                    if self.physics & 16384 == 0 {
                        transfer += 0.041 * depth * touch;
                        ctl[4] = (ctl[4] + 1.5 * depth * touch).clamp(-1., 1.);
                    }
                    repeat = strength * 0.42 + depth * 1.3 * touch;
                    phase_offset = depth * state;
                    ctl[0] = (ctl[0] + depth * 0.78 * touch).clamp(-1., 1.);
                    ctl[4] = (ctl[4] + depth * 1.65 * touch).clamp(-1., 1.);
                    ctl[1] = (ctl[1] + depth * 0.45 * touch).clamp(-1., 1.);
                }
            }
            *h = History {
                last_gap: gap,
                previous,
                density: h.density,
                memory: h.memory,
                count: n.wrapping_add(1),
                last: self.clock,
                velocity: v,
            }
        }
        if V >= 6 && repeat != 0. {
            if V == 6 {
                velocity = self
                    .voices
                    .iter()
                    .filter(|a| a.pitch == m)
                    .map(Voice::residual)
                    .sum();
            }
            repeat *= 1. + 0.10 * (velocity * 24.).clamp(-1., 1.);
        }
        if V >= 9 {
            self.body.touch(0, 0.00045 * v * v, self.physics);
            if self.physics & 32 == 0 {
                let collision = velocity;
                ctl[0] = (ctl[0] - 0.36 * (collision * 40.).clamp(-1., 1.)).clamp(-1., 1.);
                ctl[3] = (ctl[3] + 0.18 * (collision * 40.).clamp(-1., 1.)).clamp(-1., 1.);
            }
        }
        if V >= 23 && self.memory_mode != 0 {
            let a = context.recovery;
            let b = context.loading;
            let d = context.contrast;
            let touch = (0.40 * d - 0.65 * a - 0.25 * b).clamp(-1., 1.);
            transfer *= 1. + 0.045 * touch;
            ctl[3] = (ctl[3] + 0.17 * a + 0.07 * b).clamp(-1., 1.);
            ctl[5] = (ctl[5] + 0.26 * touch).clamp(-1., 1.);
            phase_offset += 0.12 * b * d;
        }
        if V >= 24 && dv != [0.; 6] {
            // A single correlated draw controls level, edge, tilt, phase,
            // early decay and contact width. All coefficients are bounded.
            transfer *= (dv[0] * 0.115129255).exp();
            ctl[6] = (ctl[6] + dv[1] * 0.76).clamp(-1., 1.);
            ctl[1] = (ctl[1] + dv[2] * 0.63).clamp(-1., 1.);
            ctl[5] = (ctl[5] + dv[2] * 0.31).clamp(-1., 1.);
            ctl[3] = (ctl[3] + dv[5] * 0.5).clamp(-1., 1.);
        }
        #[cfg(diagnostic)]
        {
            self.controls[8..].copy_from_slice(&[repeat, phase_offset, transfer, ctl[0]]);
        }
        self.serial = self.serial.wrapping_add(1);
        self.voices[best].start::<V>(
            &self.bank.keys[m - 21],
            m,
            v,
            self.serial,
            if V >= 8 && self.pedal_mask & 32 == 0 {
                self.action.sustain
            } else {
                self.pedal
            },
            repeat,
        );
        self.voices[best].field = self.field[m - 21];
        if let Some(q) = &self.next_shape {
            self.voices[best].shape(&self.bank.keys[m - 21], q);
        }
        if V >= 7 {
            if V >= 25 {
                transfer *= adapt::gain(m, v, self.adapt);
            }
            self.voices[best].transfer(transfer);
            if V >= 24 {
                self.voices[best].variation = [dv[3], dv[4]];
            }
            self.voices[best].control(ctl, phase_offset, self.ablation);
            if V >= 8 {
                if V >= 27 {
                    self.voices[best].linear_rail = self.rail & 16 != 0;
                    // Capture the experimental law at note-on. Bits 6 and 7 only affect V30 research builds.
                    self.voices[best].gradual = if self.rail & 32 == 0 {
                        0
                    } else if V >= 30 {
                        1 + ((self.rail >> 6).min(2))
                    } else {
                        1
                    };
                }
                let shift27 = if V >= 27 {
                    rail::shift(self.soft, v, self.rail)
                } else {
                    self.soft
                };
                let mode = if V >= 30 && shift27 > 0. && self.felt_mode <= 4 {
                    self.felt_mode
                } else {
                    0
                };
                let limit = if mode == 3 { 0.75 } else { 1. };
                let n = if m < 30 {
                    1
                } else if m < 45 {
                    2
                } else {
                    3
                };
                let mask = if mode != 0 && n == 2 {
                    self.pedal_mask | 4
                } else {
                    self.pedal_mask
                };
                self.voices[best].shift_edge(m, shift27, mask, limit);
                if V >= 21 {
                    self.voices[best].contact_shape =
                        contact::Contact::strike(self.impact, v, shift27, m);
                    if V >= 28 {
                        self.voices[best].contact_shape.percept = self.percept;
                        if V >= 30 {
                            self.voices[best].motion =
                                if self.motion >= 4 && !self.bank.keys[m - 21].uniform {
                                    3
                                } else {
                                    self.motion
                                };
                            self.voices[best].protect = self.protect;
                            self.voices[best].texture = self.texture.get(m, v);
                        }
                    }
                    if V >= 26 && self.interact != 0 {
                        let features = if self.interact == 7 {
                            [0.; 16]
                        } else {
                            self.strike_features(m, v)
                        };
                        self.voices[best].contact_shape.pulse =
                            interaction::envelope(self.interact, features, self.soft, motion26);
                    }
                    if V >= 22 && self.correction == 16 {
                        let contact = &mut self.voices[best].contact_shape;
                        contact.delayed = true;
                        contact.slope = 0.5;
                    } else if V >= 29 && self.correction == 12 && self.event.is_some() {
                        let q = self.slope(m, v);
                        let c = &mut self.voices[best].contact_shape;
                        c.delayed = true;
                        c.slope = q;
                    } else if V >= 22 && self.correction != 0 {
                        if let Some(model) = &self.event {
                            let features = self.strike_features(m, v);
                            let y = model.predict(features);
                            let contact = &mut self.voices[best].contact_shape;
                            if self.correction == 12 {
                                contact.delayed = true;
                            } else {
                                contact.gain = model.envelope(&y, self.correction);
                            }
                            if self.correction & 4 != 0 {
                                if self.correction & 8 != 0 {
                                    contact.slope = 0.35 * y[6] + 0.20 * y[7];
                                } else {
                                    contact.tint(y[6], y[7], y[8], y[9]);
                                }
                            }
                        }
                    }
                }
                if V >= 9 {
                    if mode >= 2 {
                        let lost = pedals::Shift::edge(m, shift27, limit).imbalance;
                        let z = felt::predict(v, n, shift27, lost);
                        self.voices[best]
                            .contact_shape
                            .stretch(1. + (0.4 * z[0]).clamp(-0.2, 0.2));
                        if mode != 4 {
                            let mut q = self.next_shape.unwrap_or([0.; 24]);
                            felt::apply(&mut q, &z);
                            self.voices[best].shape(&self.bank.keys[m - 21], &q);
                        }
                    }
                    self.voices[best].strings =
                        strings::Unison::edge(m, shift27, self.physics, v, limit);
                    if V >= 10 && self.physics & 2 == 0 {
                        self.voices[best].strings.rate = self.rates[m - 21]
                    }
                    if V >= 15 {
                        #[cfg(feature = "modal")]
                        self.voices[best].cached_excite(
                            &self.bank.keys[m - 21],
                            self.physics & 32768 == 0,
                            &self.modal,
                        );
                        #[cfg(not(feature = "modal"))]
                        self.voices[best]
                            .excite(&self.bank.keys[m - 21], self.physics & 32768 == 0);
                    }
                }
            }
        }
        if cached {
            self.burst.replace(best, old, &self.voices[best]);
        }
    }
    pub fn render(&mut self, out: &mut [[f32; 2]]) {
        self.burst.count = 0;
        assert!(out.len() <= 128);
        if V >= 8 && self.action.moving {
            let mut cursor = 0;
            while self.action.moving && cursor < out.len() {
                let size = (48 - (self.clock % 48) as usize).min(out.len() - cursor);
                self.block(&mut out[cursor..cursor + size]);
                let old = self.pedal;
                if self.clock % 48 == 0 {
                    self.action.step(&mut self.pedal, &mut self.soft, 48);
                }
                if old != self.pedal {
                    if V >= 30 && self.motion != 0 {
                        for voice in &mut self.voices {
                            if voice.pitch != 0 && voice.motion != 0 {
                                voice.track(self.pedal);
                            }
                        }
                    }
                    self.refresh()
                }
                cursor += size;
            }
            if cursor < out.len() {
                self.block(&mut out[cursor..]);
            }
        } else {
            self.block(out)
        }
    }
    fn block(&mut self, out: &mut [[f32; 2]]) {
        self.clock += out.len() as u64;
        let mut buf = [0.; 128];
        let mix = &mut buf[..out.len()];
        #[cfg(feature = "scratch")]
        let mut sums = AlignedFrames([[0.; 8]; 128]);
        #[cfg(feature = "salvo")]
        let mut lateral = [0f32; 128];
        Voice::dispatch::<V>(
            &mut self.voices,
            &self.bank,
            mix,
            &mut sums.0,
            &mut lateral[..out.len()],
            &mut [[0.; 8]; 128],
        );
        #[cfg(not(feature = "salvo"))]
        for v in &mut self.voices {
            if v.pitch != 0 {
                #[cfg(feature = "scratch")]
                v.shared::<V>(&self.bank, mix, &mut sums.0);
                #[cfg(not(feature = "scratch"))]
                v.render::<V>(&self.bank, mix)
            }
        }
        let (mut loss, mut drive) = ([0.; 80], [0.; 80]);
        for i in 0..80 {
            let p = if self.pressed[i] || i >= 69 || (V >= 8 && self.action.latched(i + 21)) {
                1.
            } else {
                self.pedal
            };
            loss[i] = if V == 4 && p == 0. {
                0.99925
            } else {
                0.999964 - 0.000714 * (1. - p) * (1. - p)
            };
            drive[i] = 0.000005 * p;
            if V >= 9 && self.physics & 16 == 0 {
                let r = i as f32 / 79.;
                drive[i] *= 1.06 - 0.6 * r;
                loss[i] -= r * r * 0.000047;
            }
            if V >= 9 && self.physics & 4096 != 0 {
                drive[i] = 0.
            }
        }
        let mut sides = [0.; 128];
        for (y, side) in mix.iter_mut().zip(&mut sides) {
            let mut sum = [0.; 8];
            for i in (0..80).step_by(8) {
                for j in 0..8 {
                    let h = i + j;
                    let x = self.re[h];
                    self.re[h] = (x * self.c[h] - self.im[h] * self.s[h]) * loss[h] + drive[h] * *y;
                    self.im[h] = (x * self.s[h] + self.im[h] * self.c[h]) * loss[h];
                    sum[j] += self.re[h]
                }
            }
            *y += sum.into_iter().sum::<f32>();
            *side = if V >= 9 {
                self.body.render(y, self.physics)
            } else {
                0.
            };
        }
        if V >= 21 && self.dry {
            out.fill([0.; 2]);
        } else {
            self.fdn.batch(mix, self.pedal, out);
        }
        for (((y, frame), mut side), q) in mix.iter().zip(out).zip(sides).zip(lateral) {
            let room = *frame;
            *frame = room.map(|wet| {
                let x = 1.6 * (*y + 0.38 * wet + side);
                side = -side;
                let e = (x.abs() - 0.72).max(0.);
                if self.probe_linear || e == 0. {
                    x
                } else {
                    (0.72 + 0.27 * e / (0.27 + e)).copysign(x)
                }
            });
            if self.stereo {
                let room = (0.99 - frame[0].abs().max(frame[1].abs())).max(0.);
                let s = (q * (1.6 * 0.5011872)).clamp(-room, room);
                frame[0] += s;
                frame[1] -= s;
            }
        }
    }
}

/// Fit a monotone RMS curve, preserving calibrated V5 energy per velocity.
/// Offline only. No scores or MIDI files enter calibration.
pub fn calibrate(data: &[u8], extra: &[u8]) -> Result<Vec<u8>, String> {
    if extra.len() != 152756 || data.starts_with(b"PNR6") {
        return Err("expected raw V5 and uncalibrated V6 extension".into());
    }
    let (b, _) = bank::load::<6>(data, extra)?;
    fn energy<const V: u8>(b: &Bank, m: usize, v: f32, p: f32) -> f64 {
        let mut voice = Voice::EMPTY;
        voice.start::<V>(&b.keys[m - 21], m, v, 1, p, 0.);
        let mut power = 0f64;
        for _ in 0..150 {
            let mut buf = [0.; 128];
            voice.render::<V>(b, &mut buf);
            for x in buf {
                power += (x * x) as f64
            }
        }
        power
    }
    let mut out = extra.to_vec();
    for p in 0..2 {
        for m in 21..=108 {
            for j in 0..127 {
                let v = (j + 1) as f32 / 127.;
                let gain = b.keys[m - 21].trim[p][j]
                    * (energy::<5>(&b, m, v, p as f32) / energy::<6>(&b, m, v, p as f32)).sqrt()
                        as f32;
                if !(0.05..20.).contains(&gain) {
                    return Err("gain".into());
                }
                out.extend(gain.to_le_bytes());
            }
        }
    }
    Ok(out)
}
#[path = "level.rs"]
pub mod level;

impl<const V: u8> Engine<V> {
    pub fn clear(&mut self) {
        self.burst.count = 0;
        self.fdn.clear();
        self.body = body::Body::new();
        self.voices.fill(Voice::EMPTY);
        self.action = pedals::Action::default();
        self.soft = 0.;
        self.sost = 0.;
        self.pedal = 0.;
        self.hist.fill(History::default());
        self.latent.fill(variation::Memory::default());
        self.trace.fill(action_memory::ActionTrace::default());
        self.serial = 0;
        self.clock = 0;
        self.onset = 0;
        self.prior = 0;
        self.re.fill(0.);
        self.im.fill(0.);
        self.pressed.fill(false);
        self.seed(hammer::DEFAULT_SEED);
    }
    pub fn midi(&mut self, [s, m, v]: [u8; 3]) {
        if m > 127 || v > 127 {
            return;
        }
        match s & 240 {
            144 => self.on(m as usize, v as f32 / 127.),
            128 => self.off(m as usize),
            176 => match m {
                120 => self.clear(),
                123 => {
                    for i in 21..=108 {
                        self.off(i)
                    }
                }
                _ => self.cc(m, v),
            },
            _ => (),
        }
    }
}

#[path = "instrument.rs"]
pub mod instrument;
pub trait Play {
    fn midi(&mut self, msg: [u8; 3]);
    fn clear(&mut self);
    fn on(&mut self, m: usize, v: f32);
    fn off(&mut self, m: usize);
    fn pedal(&mut self, v: f32);
    fn cc(&mut self, c: u8, v: u8);
    fn render(&mut self, y: &mut [[f32; 2]]);
    fn active(&self) -> usize;
}
macro_rules! player {
    () => {
        fn midi(&mut self, msg: [u8; 3]) {
            Self::midi(self, msg)
        }
        fn clear(&mut self) {
            Self::clear(self)
        }
        fn on(&mut self, m: usize, v: f32) {
            Self::on(self, m, v)
        }
        fn off(&mut self, m: usize) {
            Self::off(self, m)
        }
        fn pedal(&mut self, v: f32) {
            Self::pedal(self, v)
        }
        fn cc(&mut self, c: u8, v: u8) {
            Self::cc(self, c, v)
        }
        fn render(&mut self, y: &mut [[f32; 2]]) {
            Self::render(self, y)
        }
        fn active(&self) -> usize {
            Self::active(self)
        }
    };
}
impl<const V: u8> Play for Engine<V> {
    player!();
}
impl Play for instrument::Instrument {
    player!();
}
impl<const V: u8> Engine<V> {
    /// 16 descriptors available before the first sample, from the fitted bank alone.
    pub fn strike_features(&self, m: usize, v: f32) -> [f32; 16] {
        let k = &self.bank.keys[m - 21];
        let z = ((v - 0.14) / 0.19).clamp(0., 4.);
        let i = (z as usize).min(3);
        let w = z - i as f32;
        let mix = |a: f32, b: f32| a + (b - a) * w;
        let mut x = [0.; 16];
        x[0] = (m - 21) as f32 / 87.;
        x[1] = v;
        x[2] = k.k as f32 / 40.;
        x[3] = k.s[0];
        x[4] = mix(k.rms[i], k.rms[i + 1]);
        x[5] = mix(k.level[i], k.level[i + 1]);
        x[6] = k.corr[i];
        x[7] = w * (1. - w);
        for r in 0..4 {
            let at = |layer: usize| {
                let j = (layer * 4 + r) * k.k;
                k.take[j..j + 4].iter().sum::<f32>() * 0.25
            };
            x[8 + r] = mix(at(i), at(i + 1));
        }
        x[12] = mix(k.rr[0][i], k.rr[0][i + 1]);
        x[13] = mix(k.rr[1][i], k.rr[1][i + 1]);
        x[14] = k.rms[0];
        x[15] = k.rms[4];
        x
    }
}

pub fn sizes38() -> (usize, usize) {
    (std::mem::size_of::<Key>(), std::mem::size_of::<Voice>())
}

#[repr(align(32))]
struct AlignedFrames([[f32; 8]; 128]);

include!("head.rs");
include!("observer.rs");

// Valid only between simultaneous strikes. A render, release or change
// of damping invalidates the ranks. Only note-on replaces a pitch.
struct Burst {
    cache: Contributions,
    tree: [usize; 256],
    keys: [u128; 88],
    count: u8,
}
impl Burst {
    fn rank(v: &Voice, i: usize) -> usize {
        // Lowest slot wins ties. All free slots precede occupied slots.
        let tie = 127 - i;
        if v.pitch == 0 {
            return (usize::MAX & !127) | tie;
        }
        let score = 1 + v.pos + usize::from(!v.down) * 576000 + usize::from(v.speed > 0.) * 1152000;
        (score << 7) | tie
    }
    fn build(&mut self, voices: &[Voice]) {
        self.cache.valid = 0;
        self.keys.fill(0);
        for (i, v) in voices.iter().enumerate() {
            self.tree[128 + i] = Self::rank(v, i);
            if v.pitch != 0 {
                self.keys[v.pitch - 21] |= 1u128 << i;
            }
        }
        for i in (1..128).rev() {
            self.tree[i] = self.tree[i * 2].max(self.tree[i * 2 + 1]);
        }
    }
    fn replace(&mut self, i: usize, old: usize, v: &Voice) {
        let bit = 1u128 << i;
        self.cache.valid &= !bit;
        if old != 0 {
            self.keys[old - 21] &= !bit;
        }
        self.keys[v.pitch - 21] |= bit;
        let mut j = 128 + i;
        self.tree[j] = Self::rank(v, i);
        while j > 1 {
            j /= 2;
            let new = self.tree[j * 2].max(self.tree[j * 2 + 1]);
            if self.tree[j] == new {
                break;
            }
            self.tree[j] = new;
        }
    }
}

// Per-slot values are reusable only until a render, release, pedal change,
// engine reset, or replacement of that slot. Burst::build and ::replace
// enforce those boundaries. A feedback-mode change resets all entries.
struct Contributions {
    valid: u128,
    held: u128,
    mode: u8,
    values: [[f32; 4]; 128],
}
impl Contributions {
    const EMPTY: Self = Self {
        valid: 0,
        held: 0,
        mode: 0,
        values: [[0.; 4]; 128],
    };
    #[inline]
    fn sum(&mut self, keys: u128, voices: &[Voice], k: usize, mode: u8) -> ([f32; 4], f32) {
        if self.mode != mode {
            self.valid = 0;
            self.mode = mode;
        }
        let mut pending = keys & !self.valid;
        self.held &= !pending;
        while pending != 0 {
            let i = pending.trailing_zeros() as usize;
            pending &= pending - 1;
            let a = &voices[i];
            let (x, y, e) = a.state(k);
            self.values[i] = [x, y, e, a.feedback(k, mode)];
            if a.down {
                self.held |= 1u128 << i;
            }
        }
        self.valid |= keys;
        let mut z = [0.; 4];
        // Never subtract a stolen voice from an old floating-point sum.
        // Rebuild in increasing slot order to match the scalar reference.
        if keys == u128::MAX {
            for row in &self.values {
                for j in 0..4 {
                    z[j] += row[j];
                }
            }
        } else {
            let mut left = keys;
            while left != 0 {
                let i = left.trailing_zeros() as usize;
                left &= left - 1;
                for j in 0..4 {
                    z[j] += self.values[i][j];
                }
            }
        }
        (z, if self.held & keys != 0 { 1. } else { 0. })
    }
}
