use super::input;
use std::sync::atomic::{AtomicBool, Ordering};
pub static DONE: AtomicBool = AtomicBool::new(false);
#[repr(C, align(4))]
#[derive(Default)]
struct Record {
    kind: u16,
    pad: u16,
    raw: [u8; 16],
}
#[link(name = "kernel32")]
// SAFETY: signatures use the Win32 system ABI. INPUT_RECORD is a 16-bit
// discriminator and a 16-byte union at offset four. Only key fields are read.
unsafe extern "system" {
    fn GetStdHandle(which: u32) -> isize;
    fn ReadConsoleInputW(handle: isize, rec: *mut Record, size: u32, read: *mut u32) -> i32;
}
pub fn run() {
    // SAFETY: STD_INPUT_HANDLE is borrowed from this console process, never
    // closed by us. ReadConsoleInputW reports invalid handles as failure.
    let handle = unsafe { GetStdHandle((-10i32) as u32) };
    let mut keys = [0u8; 256];
    let mut base = 60i16;
    let mut velocity = 76u8;
    loop {
        let mut r = Record::default();
        let mut count = 0;
        // SAFETY: one aligned, writable 20-byte record and a separate DWORD
        // live through the synchronous call. The OS retains neither pointer.
        if unsafe { ReadConsoleInputW(handle, &mut r, 1, &mut count) } == 0 || count != 1 {
            break;
        }
        if r.kind == 16 && r.raw[0] == 0 {
            keys.fill(0);
            input::inject([176, 120, 0]);
            continue;
        }
        if r.kind != 1 {
            continue;
        }
        let down = r.raw[0] != 0;
        let vk = r.raw[6];
        let scan = r.raw[8] as usize;
        if vk == 27 && down {
            break;
        }
        if vk == 32 {
            input::inject([176, 64, if down { 127 } else { 0 }]);
            continue;
        }
        if !down {
            let note = std::mem::take(&mut keys[scan]);
            if note != 0 {
                input::inject([128, note, 0]);
            }
            continue;
        }
        if keys[scan] != 0 {
            continue;
        }
        match vk {
            37 => base = (base - 12).max(24),
            39 => base = (base + 12).min(96),
            38 => velocity = velocity.saturating_add(8).min(127),
            40 => velocity = velocity.saturating_sub(8).max(8),
            8 => {
                keys.fill(0);
                input::inject([176, 120, 0]);
            }
            _ => {
                // Physical rows, independent of AZERTY / QWERTY.
                let Some(i) = [30, 17, 31, 18, 32, 33, 20, 34, 21, 35, 22, 36, 37]
                    .iter()
                    .position(|&s| s == scan)
                else {
                    continue;
                };
                let note = base as u8 + i as u8;
                keys[scan] = note;
                input::inject([144, note, velocity]);
            }
        }
    }
    DONE.store(true, Ordering::Release);
}
