use piano::{packed38::Packed, session::*};
fn number(default: usize) -> R<usize> {
    let mut s = String::new();
    if std::io::stdin().read_line(&mut s)? == 0 {
        return Err("Console required".into());
    }
    Ok(if s.trim().is_empty() {
        default
    } else {
        s.trim().parse()?
    })
}
fn intro() -> R<()> {
    let a = std::env::args().nth(1);
    let mode = a.as_deref().unwrap_or("--play");
    if mode == "--probe" {
        return run(mode, None, None);
    }
    println!("PIANO NEURONAL  /  G1 RC1  /  META  /  {MODE}  /  48 kHz  / MIDI 21-108");
    #[cfg(feature = "bt")]
    {
        print!("BT / notes MIDI calibrees : ");
        for (i, key) in SUSTAIN.chunks_exact(8).enumerate() {
            if key != [0; 8] {
                print!("{} ", i + 21);
            }
        }
        println!();
    }
    let (mut e, t) = open()?;
    match mode {
        "--check" => {
            input::inject([144, 60, 74]);
            assert_eq!(input::drain(&mut e, &t), 1);
            let mut buf = [[0f32; 2]; 128];
            e.render(&mut buf);
            let sig = buf.iter().flatten().fold(0xcbf29ce484222325u64, |h, x| {
                (h ^ x.to_bits() as u64).wrapping_mul(1099511628211)
            });
            input::inject([176, 64, 127]);
            input::inject([144, 60, 0]);
            input::inject([176, 64, 0]);
            input::inject([176, 120, 0]);
            assert_eq!(input::drain(&mut e, &t), 4);
            assert_eq!(e.active(), 0);
            if !buf.iter().flatten().any(|x| x.abs() > 1e-6) {
                return Err("Silent check".into());
            }
            println!("OK {sig}");
            Ok(())
        }
        "--play" | "--silent" => run(mode, Some(&mut e), Some(&t)),
        _ => Err("play [--probe | --check | --silent]".into()),
    }
}
