use piano::{packed38::Packed, session::*};
use std::io::{BufWriter, Write};
type R<T> = Result<T, Box<dyn std::error::Error>>;
const RATE: u32 = 48000;
include!("verify.inc");
fn main() -> R<()> {
    let a: Vec<_> = std::env::args().skip(1).collect();
    let (mut engine, table) = open()?;
    if a.first().map(String::as_str) == Some("--verify") && a.len() > 1 {
        return verify_music(&mut engine, &table, &a[1..]);
    }
    if a.len() != 2 {
        return Err("render INPUT.events OUTPUT.wav (new file)".into());
    }
    let file = std::fs::File::open(&a[0])?;
    let mut bytes = Vec::new();
    use std::io::Read;
    file.take(16_000_001).read_to_end(&mut bytes)?;
    if bytes.is_empty() || bytes.len() > 16_000_000 || bytes.len() % 16 != 0 {
        return Err("Bad event length".into());
    }
    let mut end = 0;
    for b in bytes.chunks_exact(16) {
        let [ms, k, m, v] = decode(b);
        if ms < end
            || ms > 3600000
            || v > 127
            || m > 127
            || !match k {
                0 | 1 => (21..=108).contains(&m),
                2 => m <= 1,
                3 | 5 | 6 => true,
                7 => matches!(m, 64 | 66 | 67 | 120 | 123),
                _ => false,
            }
        {
            return Err("Invalid, unordered or out-of-range event".into());
        }
        end = ms;
    }
    let frames = (end + 2000) * 48;
    let mut w = BufWriter::new(std::fs::File::create_new(&a[1])?);
    // Stereo IEEE float, fmt chunk with cbSize = 0 and fact sample count.
    let size = frames * 8;
    w.write_all(b"RIFF")?;
    w.write_all(&(50 + size).to_le_bytes())?;
    w.write_all(b"WAVEfmt ")?;
    for x in [18u32, 0x00020003, RATE, RATE * 8, 0x00200008] {
        w.write_all(&x.to_le_bytes())?;
    }
    w.write_all(&[0, 0])?;
    w.write_all(b"fact")?;
    w.write_all(&4u32.to_le_bytes())?;
    w.write_all(&frames.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&size.to_le_bytes())?;
    let mut pos = 0;
    let mut buf = [[0.; 2]; 128];
    let mut block = [0u8; 1024];
    let mut peak = 0f32;
    engine.clear();
    engine.seed(12345);
    for b in bytes.chunks_exact(16).chain(std::iter::once(&[][..])) {
        let [ms, k, m, v] = if b.is_empty() {
            [end + 2000, 9, 0, 0]
        } else {
            decode(b)
        };
        while pos < ms * 48 {
            let n = (128 - pos % 128).min(ms * 48 - pos);
            let out = &mut buf[..n as usize];
            engine.render(out);
            for (dst, s) in block.chunks_exact_mut(4).zip(out.iter().flatten()) {
                if !s.is_finite() {
                    return Err("Non-finite signal".into());
                }
                peak = peak.max(s.abs());
                dst.copy_from_slice(&s.to_le_bytes());
            }
            w.write_all(&block[..8 * n as usize])?;
            pos += n;
        }
        match k {
            0 | 1 => message(
                &mut engine,
                &table,
                [if k == 0 { 144 } else { 128 }, m as u8, v as u8],
            ),
            2 => engine.pedal(m as f32),
            3 => engine.pedal(m as f32 / 127.),
            5 | 6 => engine.cc(if k == 5 { 66 } else { 67 }, m as u8),
            7 => engine.cc(m as u8, v as u8),
            _ => {}
        }
    }
    w.flush()?;
    println!("Meta / {MODE} / {frames} frames / peak {peak:.6}");
    Ok(())
}
fn decode(b: &[u8]) -> [u32; 4] {
    std::array::from_fn(|i| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()))
}
