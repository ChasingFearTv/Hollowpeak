//! Bounded, device-free validation for the existing offline UI/material packs.
//! The Java exporters remain canonical; no on-disk format changes.
use std::{fs::File, io::{self, Read, Seek}, path::Path};

pub const ICON_WIDTH: u32 = 16 * 96;
pub const ICON_HEIGHT: u32 = 34 * 96;
const ICON_BYTES: usize = ICON_WIDTH as usize * ICON_HEIGHT as usize * 4;
const MAX_TEXT: usize = 64 * 1024;
const FORM_PREFIX: usize = 256 * 9;
const FORM_STRIDE: usize = 8 * 6 * 16;
const MAX_FORMS: usize = 256;
const MATERIAL_HEADER: usize = 4380;
fn invalid(message: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, message) }

fn split<'a>(raw: &'a [u8], magic: &[u8; 4]) -> io::Result<(&'a str, &'a [u8])> {
    if raw.len() < 8 || &raw[..4] != magic { return Err(invalid("invalid UI pack header")); }
    let n = u32::from_be_bytes(raw[4..8].try_into().unwrap()) as usize;
    if n > MAX_TEXT || n > raw.len() - 8 { return Err(invalid("invalid UI pack text length")); }
    let text = std::str::from_utf8(&raw[8..8+n]).map_err(|_| invalid("UI index is not UTF-8"))?;
    Ok((text, &raw[8+n..]))
}
pub struct IconIndex<'a> {
    pub entries: Vec<u8>,
    pub names: Vec<String>,
    pub pixels: &'a [u8],
}
pub fn icons(raw: &[u8]) -> io::Result<IconIndex<'_>> {
    let (text, pixels) = split(raw, b"HPI2")?;
    if pixels.len() != ICON_BYTES { return Err(invalid("incorrect icon atlas length")); }
    let mut names = vec![String::new(); 256];
    let mut entries = Vec::new();
    for line in text.lines() {
        let (id, name) = line.split_once('\t').ok_or_else(|| invalid("invalid icon index line"))?;
        let id = id.parse::<u8>().map_err(|_| invalid("invalid icon ID"))?;
        if id == 0 || name.trim().is_empty() || !names[id as usize].is_empty() {
            return Err(invalid("empty or duplicate icon entry"));
        }
        names[id as usize] = name.to_owned();
        entries.push(id);
    }
    if entries.is_empty() { return Err(invalid("empty icon catalog")); }
    Ok(IconIndex { entries, names, pixels })
}
pub fn forms(raw: &[u8]) -> io::Result<(Vec<String>, &[u8])> {
    let (text, words) = split(raw, b"HPB1")?;
    let names: Vec<_> = text.lines().map(str::to_owned).collect();
    // The existing placement implementation reserves shape 7 for natural ground.
    if !(8..=MAX_FORMS).contains(&names.len()) || names.iter().any(|n| n.trim().is_empty())
        || words.len() != FORM_PREFIX + names.len() * FORM_STRIDE {
        return Err(invalid("invalid building form catalog"));
    }
    if words[..FORM_PREFIX].as_chunks::<9>().0.iter().any(|entry| entry[0] > 1) {
        return Err(invalid("invalid building form boolean"));
    }
    Ok((names, words))
}
fn read_bounded(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    if file.metadata()?.len() > limit as u64 { return Err(invalid("UI pack exceeds size limit")); }
    let mut raw = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut raw)?;
    if raw.len() > limit { return Err(invalid("UI pack exceeds size limit")); }
    Ok(raw)
}
pub fn read_icons(path: &Path) -> io::Result<Vec<u8>> { read_bounded(path, 8 + MAX_TEXT + ICON_BYTES) }
pub fn read_forms(path: &Path) -> io::Result<Vec<u8>> { read_bounded(path, 8 + MAX_TEXT + FORM_PREFIX + MAX_FORMS * FORM_STRIDE) }

#[derive(Debug, PartialEq, Eq)]
pub struct MaterialBanks { pub low: u32, pub high: u32 }
fn material_header(header: &[u8; MATERIAL_HEADER], length: u64) -> io::Result<MaterialBanks> {
    if &header[..4] != b"HPM3" { return Err(invalid("invalid material pack magic")); }
    let low = u32::from_be_bytes(header[4..8].try_into().unwrap());
    let high = u32::from_be_bytes(header[8..12].try_into().unwrap());
    if !(1..=128).contains(&low) || !(1..=128).contains(&high) ||
        length != MATERIAL_HEADER as u64 + u64::from(low)*1398100 + u64::from(high)*5592404 {
        return Err(invalid("invalid material pack bank lengths"));
    }
    if header[12..156].iter().any(|&m| if m < 128 { u32::from(m) >= low } else { u32::from(m-128) >= high }) {
        return Err(invalid("material mapping references missing layer"));
    }
    if header[MATERIAL_HEADER-128..].iter().any(|&b| b > 1) {
        return Err(invalid("invalid material turn flag"));
    }
    Ok(MaterialBanks { low, high })
}
/// Validate the actual file handle and leave it positioned at the texture bytes.
pub fn materials(file: &mut File) -> io::Result<MaterialBanks> {
    let length = file.metadata()?.len();
    file.rewind()?;
    let mut header = [0; MATERIAL_HEADER];
    file.read_exact(&mut header)?;
    material_header(&header, length)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pack(magic: &[u8;4], text: &[u8], len: usize) -> Vec<u8> {
        let mut raw = magic.to_vec();
        raw.extend((text.len() as u32).to_be_bytes()); raw.extend(text);
        raw.resize(raw.len()+len, 0); raw
    }
    #[test]
    fn icon_exact_length_and_ids() {
        let mut raw = pack(b"HPI2", b"80\tStone\n99\tWood\n", ICON_BYTES);
        let index = icons(&raw).unwrap();
        assert_eq!(index.entries, [80,99]); assert_eq!(index.names[80], "Stone");
        raw[8] = b'9'; raw[9] = b'9'; assert!(icons(&raw).is_err());
        raw[8] = b'8'; raw[9] = b'0'; raw.pop(); assert!(icons(&raw).is_err());
        for n in 0..8 { assert!(icons(&raw[..n]).is_err()); }
    }
    #[test]
    fn forms_validate_size_and_flag() {
        let mut raw = pack(b"HPB1", b"A\nB\nC\nD\nE\nF\nG\nH", FORM_PREFIX+8*FORM_STRIDE);
        assert_eq!(forms(&raw).unwrap().0.len(),8);
        let offset=8+15; raw[offset]=2; assert!(forms(&raw).is_err());
        raw[offset]=1; raw.push(0); assert!(forms(&raw).is_err());
        raw[4..8].copy_from_slice(&u32::MAX.to_be_bytes()); assert!(forms(&raw).is_err());
    }
    #[test]
    fn material_bank_mapping_and_size() {
        let mut h=[0;MATERIAL_HEADER]; h[..4].copy_from_slice(b"HPM3");
        h[4..8].copy_from_slice(&2u32.to_be_bytes()); h[8..12].copy_from_slice(&1u32.to_be_bytes());
        let len=MATERIAL_HEADER as u64+2*1398100+5592404;
        h[12]=1; h[13]=128;
        assert_eq!(material_header(&h,len).unwrap(),MaterialBanks{low:2,high:1});
        h[13]=129; assert!(material_header(&h,len).is_err());
        h[13]=128; assert!(material_header(&h,len-1).is_err());
        h[MATERIAL_HEADER-1]=2; assert!(material_header(&h,len).is_err());
    }
}
