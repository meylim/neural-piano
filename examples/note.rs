use piano::session::{message, open};
fn main() -> Result<(), String> {
    let (mut e, t) = open()?;
    message(&mut e, &t, [0x90, 60, 74]);
    let mut buf = [[0f32; 2]; 128];
    for i in 0..375 {
        if i == 180 {
            message(&mut e, &t, [0x80, 60, 0]);
        }
        e.render(&mut buf);
        if i == 0 {
            println!(
                "First peak {:.6}",
                buf.iter().flatten().fold(0f32, |a, x| a.max(x.abs()))
            );
        }
    }
    Ok(())
}
