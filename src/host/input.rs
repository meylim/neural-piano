use super::*;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::*};
const N: usize = 1024;
struct Queue {
    slots: [AtomicU32; N],
    head: AtomicUsize,
    tail: AtomicUsize,
    busy: AtomicBool,
    lost: AtomicBool,
    errors: AtomicUsize,
}
impl Queue {
    const fn new() -> Self {
        Self {
            slots: [const { AtomicU32::new(0) }; N],
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            busy: AtomicBool::new(false),
            lost: AtomicBool::new(false),
            errors: AtomicUsize::new(0),
        }
    }
    fn fail(&self) {
        self.errors.fetch_add(1, Relaxed);
        self.lost.store(true, Release);
    }
    fn push(&self, m: u32) {
        // No waiting on a nested callback. The release on busy publishes the
        // producer cursor to the next producer even after a thread migration.
        if self.busy.swap(true, Acquire) {
            self.fail();
            return;
        }
        let i = self.head.load(Relaxed);
        let j = (i + 1) & (N - 1);
        if j == self.tail.load(Acquire) {
            self.fail();
        } else {
            self.slots[i].store(m, Relaxed);
            self.head.store(j, Release);
        }
        self.busy.store(false, Release);
    }
    // Sole consumer. Acquire sees the payload published before head. Slots
    // remain unavailable for reuse until the final release on tail.
    fn drain(&self, mut send: impl FnMut([u8; 3])) -> Option<usize> {
        let lost = self.lost.swap(false, AcqRel);
        let mut i = self.tail.load(Relaxed);
        let stop = self.head.load(Acquire);
        if lost {
            self.tail.store(stop, Release);
            return None;
        }
        let mut n = 0;
        while i != stop && n < 128 {
            let [a, b, c, _] = self.slots[i].load(Relaxed).to_le_bytes();
            send([a, b, c]);
            i = (i + 1) & (N - 1);
            n += 1;
        }
        self.tail.store(i, Release);
        Some(n)
    }
}
static Q: Queue = Queue::new();
extern "system" fn receive(_: HMIDIIN, msg: u32, _: usize, data: usize, _: usize) {
    if msg == 0x3c3 || msg == 0x3cc {
        Q.push(data as u32);
    }
}
pub fn drain(e: &mut piano::Engine<30>, t: &Packed<8>) -> usize {
    Q.drain(|msg| message(e, t, msg)).unwrap_or_else(|| {
        e.clear();
        0
    })
}
pub fn lost() -> usize {
    Q.errors.load(Relaxed)
}
pub struct Input(HMIDIIN);
impl Input {
    pub fn open(id: u32) -> R<Self> {
        let mut h = HMIDIIN::default();
        // SAFETY: h is a writable local out parameter. The system ABI callback
        // is static and only writes to static atomics. It borrows no engine data.
        unsafe {
            if midiInOpen(
                &mut h,
                id,
                Some(receive as *const () as usize),
                None,
                CALLBACK_FUNCTION,
            ) != 0
            {
                return Err("midiInOpen".into());
            }
            let input = Self(h);
            if midiInStart(h) != 0 {
                return Err("midiInStart".into());
            }
            Ok(input)
        }
    }
}
impl Drop for Input {
    fn drop(&mut self) {
        // SAFETY: sole owner after successful open. No long buffers are submitted.
        // Static callback memory outlives stop and close even if the driver fails.
        unsafe {
            midiInStop(self.0);
            midiInClose(self.0);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pressure_and_reset() {
        let q = Queue::new();
        for i in 0..1023 {
            q.push(i);
        }
        q.push(1023);
        assert_eq!(q.drain(|_| panic!()), None);
        q.push(0x563490);
        assert_eq!(q.drain(|m| assert_eq!(m, [144, 52, 86])), Some(1));
        q.busy.store(true, Release);
        q.push(5);
        q.busy.store(false, Release);
        assert_eq!(q.drain(|_| panic!()), None);
        assert_eq!(q.errors.load(Relaxed), 2);
    }
    #[test]
    fn ordered_wrap() {
        let q = Queue::new();
        std::thread::scope(|s| {
            s.spawn(|| {
                for i in 0..100_000 {
                    while (q.head.load(Relaxed) + 1) & 1023 == q.tail.load(Acquire) {
                        std::thread::yield_now();
                    }
                    q.push(i);
                }
            });
            let mut next = 0u32;
            while next < 100_000 {
                let n = q
                    .drain(|m| {
                        assert_eq!(m, next.to_le_bytes()[..3]);
                        next += 1;
                    })
                    .unwrap();
                assert!(n <= 128);
                if n == 0 {
                    std::thread::yield_now();
                }
            }
        });
    }
}

// Synthetic producer. This goes through exactly the same callback and ring.
pub fn inject([a, b, c]: [u8; 3]) {
    receive(
        HMIDIIN::default(),
        0x3c3,
        0,
        u32::from_le_bytes([a, b, c, 0]) as usize,
        0,
    )
}
