use crate::{
    packed38::Packed,
    session::{self, E},
};
use std::cell::RefCell;
struct Piano {
    engine: E,
    table: Packed<'static, 8>,
    block: [[f32; 2]; 128],
}
thread_local! {
    static STATE:RefCell<Option<Piano>> = const { RefCell::new(None) };
}
// SAFETY: unique symbol in the standalone module. No external pointers are accepted.
#[unsafe(no_mangle)]
pub extern "C" fn pn_init() {
    let (mut engine, table) = session::open().unwrap();
    engine.clear();
    engine.seed(12345);
    STATE.with_borrow_mut(|s| {
        *s = Some(Piano {
            engine,
            table,
            block: [[0.; 2]; 128],
        })
    });
}
// SAFETY: unique C export, all MIDI values are range checked by session::message.
#[unsafe(no_mangle)]
pub extern "C" fn pn_event(s: u8, m: u8, v: u8) {
    STATE.with_borrow_mut(|state| {
        let p = state.as_mut().unwrap();
        session::message(&mut p.engine, &p.table, [s, m, v]);
    });
}
// SAFETY: unique C export. Pointer addresses the thread-local block in this
// instance only. The host reads at most 2*n floats synchronously before the next call.
// Nothing on the Rust side dereferences a host-supplied pointer.
#[unsafe(no_mangle)]
pub extern "C" fn pn_audio(n: usize) -> *const f32 {
    STATE.with_borrow_mut(|state| {
        let p = state.as_mut().unwrap();
        p.engine.render(&mut p.block[..n.min(128)]);
        p.block.as_ptr().cast()
    })
}
