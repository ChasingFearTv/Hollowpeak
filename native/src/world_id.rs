//! Identity and versions of a saved world, stored in front of its journal.
//! Raise a version whenever old worlds would no longer load correctly. The
//! opener then refuses them without changing the file.
use std::io::{self, ErrorKind};

/// Layout of the journal records that follow the header.
pub const SAVE_FORMAT: u16 = 2;
/// Terrain output. Saves hold only edits, so any changed voxel needs a raise.
/// 2: Gen.Generation.ECOLOGY.
pub const GENERATION: u16 = 2;
/// Meaning of stored block, shape and item numbers.
pub const REGISTRY: u16 = 1;
/// Placement and shape of generated structures.
/// 2: landmarks and trees placed by the ecology terrain.
pub const STRUCTURES: u16 = 2;

pub const HEADER: usize = 32;
/// CP47 and earlier stored only a tag and the seed.
pub const LEGACY_HEADER: usize = 8;
const MAGIC: [u8; 4] = *b"HPW1";
/// What every legacy world was made with: generation, registry, structures.
const LEGACY: [u16; 3] = [1, 1, 1];

fn current() -> [u16; 3] { [GENERATION, REGISTRY, STRUCTURES] }

fn game_version() -> [u16; 3] {
    let mut parts = env!("CARGO_PKG_VERSION").split('.').map(|n| n.parse().unwrap_or(0));
    [(); 3].map(|_| parts.next().unwrap_or(0))
}

pub fn encode(seed: i32, survival: bool) -> [u8; HEADER] {
    let mut h = [0; HEADER];
    h[..4].copy_from_slice(&MAGIC);
    h[4] = survival.into();
    let words = std::iter::once(SAVE_FORMAT).chain(current());
    for (b, v) in h[6..14].as_chunks_mut::<2>().0.iter_mut().zip(words) { *b = v.to_le_bytes(); }
    h[16..20].copy_from_slice(&seed.to_le_bytes());
    // Recorded for support only. The game version never decides compatibility.
    for (b, v) in h[20..26].as_chunks_mut::<2>().0.iter_mut().zip(game_version()) { *b = v.to_le_bytes(); }
    let sum = crate::journal::checksum(&h[..28]);
    h[28..].copy_from_slice(&sum);
    h
}

fn damaged(what: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, format!("This world's save file {what}. It has not been changed."))
}

fn compatible(found: [u16; 3], wanted: [u16; 3]) -> io::Result<()> {
    for ((name, found), wanted) in ["terrain", "block and item list", "structures"].into_iter().zip(found).zip(wanted) {
        if found != wanted {
            return Err(io::Error::new(ErrorKind::Unsupported, format!(
                "This world was made with a different version of the game ({name} version {found}, this game uses {wanted}). \
                 Its file has not been changed. Start a new world with a different seed to play this version.")));
        }
    }
    Ok(())
}

/// Checks the start of a save and returns where its records begin.
/// `head` holds up to `HEADER` bytes from the start of the file.
pub fn check(head: &[u8], seed: i32, survival: bool) -> io::Result<usize> {
    let tag = if survival { b"HPS1" } else { b"HPE1" };
    if head.len() >= LEGACY_HEADER && (head.starts_with(b"HPS1") || head.starts_with(b"HPE1")) {
        if !head.starts_with(tag) || head[4..8] != seed.to_le_bytes() { return Err(damaged("belongs to another world")); }
        compatible(LEGACY, current())?;
        return Ok(LEGACY_HEADER);
    }
    if head.len() < HEADER || head[..4] != MAGIC || crate::journal::checksum(&head[..28]) != head[28..32] {
        return Err(damaged("is damaged or is not a Hollowpeak world"));
    }
    let word = |i: usize| u16::from_le_bytes([head[i], head[i + 1]]);
    // Versions first: a newer game may give the remaining bytes a new meaning.
    if word(6) != SAVE_FORMAT {
        return Err(io::Error::new(ErrorKind::Unsupported, format!(
            "This world uses save format {}, but this game uses {SAVE_FORMAT}. \
             Its file has not been changed. Start a new world with a different seed to play this version.", word(6))));
    }
    compatible([word(8), word(10), word(12)], current())?;
    if head[4] != u8::from(survival) || head[16..20] != seed.to_le_bytes() { return Err(damaged("belongs to another world")); }
    Ok(HEADER)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(at: usize, value: u16) -> [u8; HEADER] {
        let mut h = encode(-7, true);
        h[at..at + 2].copy_from_slice(&value.to_le_bytes());
        let sum = crate::journal::checksum(&h[..28]);
        h[28..].copy_from_slice(&sum);
        h
    }

    #[test]
    fn current_headers_open_and_legacy_ones_are_refused() {
        for survival in [false, true] {
            assert_eq!(check(&encode(-7, survival), -7, survival).unwrap(), HEADER);
            let old = [if survival { *b"HPS1" } else { *b"HPE1" }, (-7i32).to_le_bytes()].concat();
            assert_eq!(check(&old, -7, survival).unwrap_err().kind(), ErrorKind::Unsupported);
            assert_eq!(check(&old, -7, !survival).unwrap_err().kind(), ErrorKind::InvalidData);
            assert_eq!(check(&old, 7, survival).unwrap_err().kind(), ErrorKind::InvalidData);
        }
    }

    #[test]
    fn every_version_is_checked_separately() {
        for at in [6, 8, 10, 12] {
            for value in [0, 99] {
                let e = check(&with(at, value), -7, true).unwrap_err();
                assert_eq!(e.kind(), ErrorKind::Unsupported);
                assert!(e.to_string().contains("has not been changed"));
            }
        }
        // A different game build with the same data versions still opens.
        assert_eq!(check(&with(20, 99), -7, true).unwrap(), HEADER);
        for old in 0..3 {
            let mut newer = LEGACY;
            newer[old] += 1;
            assert_eq!(compatible(LEGACY, newer).unwrap_err().kind(), ErrorKind::Unsupported);
        }
    }

    #[test]
    fn damaged_or_foreign_headers_are_rejected() {
        let good = encode(-7, true);
        for i in 0..HEADER {
            let mut h = good;
            h[i] ^= 1;
            assert!(check(&h, -7, true).is_err(), "byte {i}");
        }
        for n in 0..HEADER { assert!(check(&good[..n], -7, true).is_err()); }
        assert_eq!(check(&good, -7, false).unwrap_err().kind(), ErrorKind::InvalidData);
        assert_eq!(check(&good, 7, true).unwrap_err().kind(), ErrorKind::InvalidData);
    }
}
