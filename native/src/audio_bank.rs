//! HPEF is an offline Java export of original mono PCM effects. Validate the
//! complete file before opening an audio device or allocating OpenAL buffers.
use std::io::{self, ErrorKind, Read};

pub(crate) const MAX_BANK_BYTES: usize = 256 * 1024 * 1024;
const MAX_SAMPLES: usize = 4096;
const MAX_NAME_BYTES: usize = 128;

fn invalid() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "Invalid HPEF audio bank")
}
fn take<'a>(r: &mut &'a [u8], n: usize) -> io::Result<&'a [u8]> {
    if n > r.len() { return Err(invalid()); }
    let (head, tail) = r.split_at(n);
    *r = tail;
    Ok(head)
}
fn name<'a>(r: &mut &'a [u8]) -> io::Result<&'a str> {
    let n = u16::from_be_bytes(take(r, 2)?.try_into().unwrap()) as usize;
    if n == 0 || n > MAX_NAME_BYTES { return Err(invalid()); }
    let raw = take(r, n)?;
    // Original cue names are ASCII identifiers, a subset of Java writeUTF.
    if !raw.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_') {
        return Err(invalid());
    }
    std::str::from_utf8(raw).map_err(|_| invalid())
}
pub(crate) struct Sample<'a> {
    pub name: &'a str,
    pub rate: i32,
    pub pcm: &'a [u8],
}
pub(crate) struct Bank<'a> {
    pub map: Vec<(&'a str, &'a str)>,
    pub samples: Vec<Sample<'a>>,
}
pub(crate) fn read(reader: impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    // Read at most one extra byte to detect oversized files even if they grow.
    reader.take((MAX_BANK_BYTES + 1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BANK_BYTES { return Err(invalid()); }
    Ok(bytes)
}
pub(crate) fn parse(bytes: &[u8]) -> io::Result<Bank<'_>> {
    if bytes.len() > MAX_BANK_BYTES { return Err(invalid()); }
    let mut r = bytes.strip_prefix(b"HPEF").ok_or_else(invalid)?;
    let mut map = Vec::with_capacity(256);
    for _ in 0..256 { map.push((name(&mut r)?, name(&mut r)?)); }
    let mut samples = Vec::new();
    while !r.is_empty() {
        if samples.len() >= MAX_SAMPLES { return Err(invalid()); }
        let name = name(&mut r)?;
        let rate = i32::from_be_bytes(take(&mut r, 4)?.try_into().unwrap());
        let count = u32::from_be_bytes(take(&mut r, 4)?.try_into().unwrap()) as usize;
        let len = count.checked_mul(2).ok_or_else(invalid)?;
        if !(1..=192_000).contains(&rate) || count == 0 || len > i32::MAX as usize {
            return Err(invalid());
        }
        samples.push(Sample { name, rate, pcm: take(&mut r, len)? });
    }
    if samples.is_empty() { return Err(invalid()); }
    Ok(Bank { map, samples })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Vec<u8> {
        let mut b = b"HPEF".to_vec();
        for _ in 0..512 { b.extend(b"\0\x04step"); }
        b.extend(b"\0\x04step");
        b.extend(44100i32.to_be_bytes());
        b.extend(3u32.to_be_bytes());
        b.extend([0, 0, 1, 0, 255, 255]);
        b
    }
    #[test]
    fn original_wire_and_every_truncation() {
        let b = fixture();
        let bank = parse(&b).unwrap();
        assert_eq!(bank.map.len(), 256);
        assert_eq!(bank.map[255], ("step", "step"));
        assert_eq!(bank.samples.len(), 1);
        assert_eq!(bank.samples[0].name, "step");
        assert_eq!(bank.samples[0].rate, 44100);
        assert_eq!(bank.samples[0].pcm, [0, 0, 1, 0, 255, 255]);
        for n in 0..b.len() { assert!(parse(&b[..n]).is_err(), "prefix {n}"); }
        assert_eq!(read(&b[..]).unwrap(), b);
    }
    #[test]
    fn rejects_bad_names_rates_lengths_and_trailing_bytes() {
        let b = fixture();
        let start = 4 + 512 * 6;
        for (offset, replacement) in [(0, 0), (4, 255), (6, 0), (start+2, 255)] {
            let mut bad = b.clone(); bad[offset] = replacement;
            assert!(parse(&bad).is_err());
        }
        for rate in [0i32, -1, 192001] {
            let mut bad = b.clone(); bad[start+6..start+10].copy_from_slice(&rate.to_be_bytes());
            assert!(parse(&bad).is_err());
        }
        for count in [0u32, 4, u32::MAX] {
            let mut bad = b.clone(); bad[start+10..start+14].copy_from_slice(&count.to_be_bytes());
            assert!(parse(&bad).is_err());
        }
        let mut bad = b; bad.push(0); assert!(parse(&bad).is_err());
    }
}
