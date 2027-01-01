#![deny(unsafe_op_in_unsafe_fn)]
#[cfg(all(feature = "k", feature = "bt"))]
compile_error!("Choose just one experimental configuration");
#[cfg(not(any(feature = "k", feature = "bt")))]
include!("cx.rs");
#[cfg(feature = "k")]
include!("k.rs");
#[cfg(all(feature = "bt", not(feature = "k")))]
include!("bt.rs");
pub mod packed38;
pub mod session;

#[cfg(any(target_arch="wasm32",feature="studio"))] mod web;

