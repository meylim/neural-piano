fn verify_music(e: &mut E, t: &Packed<8>, paths: &[String]) -> R<()> {
    let mut buf = [[0f32; 2]; 128];
    for title in paths {
        let bytes = std::fs::read(title)?;
        if bytes.len() % 16 != 0 {
            return Err("Invalid fixture".into());
        }
        let mut ev: Vec<[usize; 4]> = bytes
            .chunks_exact(16)
            .map(|a| {
                std::array::from_fn(|i| {
                    u32::from_le_bytes(a[4 * i..4 * i + 4].try_into().unwrap()) as usize
                })
            })
            .collect();
        if ev.is_empty()
            || ev.iter().any(|&[ms, k, m, v]| {
                ms > 3600000
                    || m > 127
                    || v > 127
                    || !matches!(k, 0 | 1 | 2 | 3 | 5 | 6 | 7)
                    || (k <= 1 && !(21..=108).contains(&m))
            })
        {
            return Err("Invalid fixture".into());
        }
        ev.sort_by_key(|r| r[0]);
        e.clear();
        e.seed(12345);
        let mut i = 0;
        let mut pos = 0;
        let end = (ev.iter().find(|r| r[1] == 0).ok_or("Missing note")?[0] + 8000) * 48;
        let mut sig = 0xcbf29ce484222325u64;
        for _ in 0..end.div_ceil(128) {
            let limit = pos + 128;
            while pos < limit {
                while i < ev.len() && ev[i][0] * 48 == pos {
                    let [_, k, m, v] = ev[i];
                    match k {
                        0 => hit(e, t, m, v),
                        1 => e.off(m),
                        2 => e.pedal((m != 0) as u8 as f32),
                        3 => e.pedal(m as f32 / 127.),
                        7 => e.cc(m as u8, v as u8),
                        5 | 6 => e.cc(if k == 5 { 66 } else { 67 }, m as u8),
                        _ => panic!(),
                    }
                    i += 1;
                }
                let stop = limit.min(ev.get(i).map_or(limit, |r| r[0] * 48));
                let off = pos % 128;
                e.render(&mut buf[off..off + stop - pos]);
                pos = stop;
            }
            for f in buf.iter().flatten() {
                sig = (sig ^ f.to_bits() as u64).wrapping_mul(1099511628211);
            }
        }
        println!("{sig}");
    }
    Ok(())
}
