//! Offline only, direct voice energy. The model and timbre are kept fixed.
use super::*;
pub fn curve<const V: u8>(bank: &[u8], model: &[u8]) -> Result<Vec<u8>, String> {
    curve_with_map::<V>(bank, model, None)
}
pub fn curve_with_map<const V: u8>(
    bank: &[u8],
    model: &[u8],
    map: Option<&[u8]>,
) -> Result<Vec<u8>, String> {
    let mut e = Engine::<V>::load(bank, model)?;
    if let Some(bytes) = map {
        e.texture.load(bytes)?;
    }
    let mut out = Vec::with_capacity(89408);
    let mut largest = 0.0f64;
    let mut min_step = f64::INFINITY;
    let mut max_step = f64::NEG_INFINITY;
    let mut inversions = 0;
    let mut over = 0;
    for p in 0..2 {
        e.pedal(p as f32);
        e.pedal = p as f32;
        e.action.moving = false;
        for m in 21..=108 {
            let mut last = 0.;
            for vel in 1..=127 {
                e.serial = 0;
                e.hist[m - 21] = History::default();
                e.on(m, vel as f32 / 127.);
                let mut voice = std::mem::replace(&mut e.voices[0], Voice::EMPTY);
                let mut energy = 0.;
                for _ in 0..150 {
                    let mut buf = [0.; 128];
                    voice.render::<V>(&e.bank, &mut buf);
                    for x in buf {
                        energy += (x * x) as f64
                    }
                }
                let db = 10. * energy.log10();
                if vel > 1 {
                    min_step = min_step.min(db - last);
                    if db <= last {
                        inversions += 1
                    }
                }
                if vel > 18 {
                    max_step = max_step.max(db - last);
                    if db - last >= 1.23 {
                        over += 1
                    }
                }
                let wanted = if vel <= 1 {
                    db
                } else if vel <= 18 {
                    db.max(last + 0.006)
                } else {
                    db.clamp(last + 0.006, last + 1.215)
                };
                largest = largest.max((wanted - db).abs());
                let gain =
                    e.bank.keys[m - 21].trim[p][vel - 1] * 10f32.powf(((wanted - db) / 20.) as f32);
                if !(0.05..20.).contains(&gain) {
                    return Err(format!("trim {m} {vel} {gain}"));
                }
                out.extend(gain.to_le_bytes());
                last = wanted;
            }
        }
    }
    println!(
        "before trim min {min_step} max_above_18 {max_step} inversions {inversions} over {over}"
    );
    println!("largest correction {largest} dB");
    Ok(out)
}
