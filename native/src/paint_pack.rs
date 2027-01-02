//! Generated original procedural paint data, independent of GPU ownership.
use std::{fs::File, io::{self, Read}, path::Path};
pub const RED_BYTES: usize = (512 * 512 * 4 - 1) / 3;
pub const PAINT_BYTES: usize = 4 + RED_BYTES * 4;
fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidData, "Invalid HPP1 paint pack; run native preparation") }
pub fn check(path: &Path) -> io::Result<()> {
    let mut file = File::open(path)?;
    if file.metadata()?.len() != PAINT_BYTES as u64 { return Err(invalid()); }
    let mut magic = [0;4]; file.read_exact(&mut magic)?;
    if &magic != b"HPP1" { return Err(invalid()); }
    Ok(())
}
pub fn load(path: &Path) -> io::Result<Vec<u8>> {
    check(path)?;
    let mut bytes = Vec::with_capacity(PAINT_BYTES);
    File::open(path)?.take(PAINT_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() != PAINT_BYTES || !bytes.starts_with(b"HPP1") { return Err(invalid()); }
    Ok(bytes)
}
pub fn red_matches(paint: &[u8], red: &[u8]) -> bool {
    paint.len() == PAINT_BYTES && paint.starts_with(b"HPP1") && red.len() == RED_BYTES
        && paint[4..].as_chunks::<4>().0.iter().zip(red).all(|(rgba, r)| rgba[0] == *r)
}
#[test]
fn red_channel_contract() {
    let mut rgba=vec![0;PAINT_BYTES];rgba[..4].copy_from_slice(b"HPP1");
    let mut red=vec![0;RED_BYTES];
    for (i, (p, r)) in rgba[4..].as_chunks_mut::<4>().0.iter_mut().zip(&mut red).enumerate() {
        *r = i as u8;
        p[0] = *r;
        p[1] = 255;
    }
    assert!(red_matches(&rgba,&red));
    rgba[4+4*123]^=1;assert!(!red_matches(&rgba,&red));
    assert!(!red_matches(&rgba[..PAINT_BYTES-1],&red));
}
