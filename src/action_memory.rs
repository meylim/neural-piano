//! [ACTION23] The MIDI note-off time bounds recovery, but cannot measure
//! mechanical escapement. All time constants below are experimental proxies.
#[derive(Clone, Copy, Default)]
pub struct ActionTrace {
    last_up: u64, // sample count plus one, zero means never observed
    down: bool,
    previous: f32,
    strain: f32,
}
#[derive(Clone, Copy, Default)]
pub struct Response {
    pub recovery: f32,
    pub loading: f32,
    pub contrast: f32,
}
impl ActionTrace {
    pub fn release(&mut self, now: u64) {
        if self.down {
            self.last_up = now.saturating_add(1);
            self.down = false;
        }
    }
    pub fn strike(&mut self, now: u64, gap: f32, v: f32, has_previous: bool, mode: u8) -> Response {
        let age = if !self.down && self.last_up > 0 {
            now.saturating_sub(self.last_up - 1) as f32 / 48000.
        } else {
            0.
        };
        let decay = match mode {
            1 => 0.045,
            2 => 0.180,
            3 => 0.720,
            _ => 0.180,
        };
        let surviving = if has_previous {
            (-gap / decay).exp()
        } else {
            0.
        };
        let recovery = if has_previous {
            (-age / 0.042).exp() * (-gap / 0.20).exp()
        } else {
            0.
        };
        let loading = self.strain * surviving;
        let contrast = (v - self.previous) * surviving;
        self.strain = loading + (1. - loading) * v * v;
        self.previous = v;
        self.down = true;
        if mode == 0 {
            Response::default()
        } else {
            Response {
                recovery,
                loading,
                contrast,
            }
        }
    }
}
