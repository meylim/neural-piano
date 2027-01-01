# Three entry points
- Rust. From the repository root run `cargo run --release --locked --example note`. A peak is printed for a 128-frame block.
- Windows x64 C. Build `cargo build --lib --release --locked --features studio`. In a clean trusted test folder, copy the resulting target/release/piano.dll as cx.dll alongside piano.c. Compile in the Visual Studio x64 developer prompt using `cl /W4 /O2 piano.c` and run the test from that folder. Use a single owner thread. The function pointers and returned audio buffers belong to the loaded engine.
- JavaScript. jeu.js targets the separate local G1 Studio Web player after audio has been enabled. It plays two notes and releases them. The browser app is outside this engine subset.

The Rust example can be run locally. C and JavaScript here are integration examples, not cross-platform certification.
