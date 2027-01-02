//! Structural validation of the existing HPA2 and HPH2 prepared actor packs.
//! No format changes. Validation streams bounded scratch data before GPU upload;
//! the same opened handles are rewound for loading. Prepared assets must not be
//! modified while the client is running (including lazy hero equipment reads).
use std::{collections::HashSet, fs::File, io::{self, BufReader, Read, Seek}, ops::Range, path::Path};

const MAX_KINDS: u32 = 256;
const MAX_NAME: u32 = 128;
const MAX_BONES: u32 = 128;
const MAX_HERO_BONES: u32 = 127; // final palette row is reserved for the hide mask
const MAX_POOL: u32 = 4096;
const MAX_DROP_WORDS: u32 = 4096;
const MAX_COLORS: u32 = 4096;
const MAX_GEAR: usize = 5 * 64;
const CLIP_FRAMES: u64 = 32;

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

struct Pack<'a, R> {
    input: &'a mut R,
    size: u64,
    remaining: u64,
    max_buffer: u64,
}
impl<'a, R: Read> Pack<'a, R> {
    fn new(input: &'a mut R, size: u64, max_buffer: u64) -> Self {
        Self { input, size, remaining: size, max_buffer }
    }
    fn fail(&self, what: &str) -> io::Error {
        invalid(format!("{what} at byte {}", self.size - self.remaining))
    }
    fn require(&self, bytes: u64) -> io::Result<()> {
        if bytes > self.remaining { return Err(self.fail("truncated asset pack")); }
        Ok(())
    }
    fn bytes(&mut self, bytes: &mut [u8]) -> io::Result<()> {
        let n = bytes.len() as u64;
        self.require(n)?;
        self.input.read_exact(bytes)?;
        self.remaining -= n;
        Ok(())
    }
    fn word(&mut self) -> io::Result<u32> {
        let mut bytes = [0; 4];
        self.bytes(&mut bytes)?;
        Ok(u32::from_be_bytes(bytes))
    }
    fn scalar(&mut self) -> io::Result<f32> {
        let value = f32::from_bits(self.word()?);
        if !value.is_finite() { return Err(self.fail("nonfinite actor scalar")); }
        Ok(value)
    }
    fn count(&mut self, max: u32, what: &str) -> io::Result<u32> {
        let count = self.word()?;
        if count > max { return Err(self.fail(what)); }
        Ok(count)
    }
    fn magic(&mut self, magic: [u8; 4]) -> io::Result<()> {
        if self.word()? != u32::from_be_bytes(magic) { return Err(self.fail("incorrect asset magic")); }
        Ok(())
    }
    fn end(&self) -> io::Result<()> {
        if self.remaining != 0 { return Err(self.fail("trailing asset bytes")); }
        Ok(())
    }
    // Packed vertices contain 3 f32 coordinates and 4 packed u32 attributes.
    // Return the largest actually weighted joint + 1 for later rig validation.
    fn mesh(&mut self) -> io::Result<u32> {
        let vertices = self.count(u32::MAX / 7, "vertex count overflow")?;
        let indices = self.word()?;
        let vb = u64::from(vertices) * 28;
        let ib = u64::from(indices) * 4;
        if vb > self.max_buffer || ib > self.max_buffer || !indices.is_multiple_of(3) {
            return Err(self.fail("mesh exceeds device buffer limit or has nontriangle indices"));
        }
        self.require(vb + ib)?;
        let mut joints = 0;
        // 256 vertices per read; avoids one syscall or allocation per vertex.
        let mut scratch = [0u8; 28 * 256];
        let mut left = vertices;
        while left != 0 {
            let take = left.min(256);
            let chunk = &mut scratch[..take as usize * 28];
            self.bytes(chunk)?;
            let (vertices, rest) = chunk.as_chunks::<28>();
            debug_assert!(rest.is_empty());
            for v in vertices {
                let (coords, rest) = v[..12].as_chunks::<4>();
                debug_assert!(rest.is_empty());
                for &c in coords {
                    if !f32::from_bits(u32::from_be_bytes(c)).is_finite() {
                        return Err(self.fail("nonfinite vertex coordinate"));
                    }
                }
                let bone = u32::from_be_bytes(v[20..24].try_into().unwrap()).to_le_bytes();
                let weight = u32::from_be_bytes(v[24..28].try_into().unwrap()).to_le_bytes();
                for (b, w) in bone.into_iter().zip(weight) {
                    if w != 0 { joints = joints.max(u32::from(b) + 1); }
                }
            }
            left -= take;
        }
        let mut left = indices;
        while left != 0 {
            let take = left.min((scratch.len() / 4) as u32);
            let chunk = &mut scratch[..take as usize * 4];
            self.bytes(chunk)?;
            let (indices, rest) = chunk.as_chunks::<4>();
            debug_assert!(rest.is_empty());
            for &index in indices {
                if u32::from_be_bytes(index) >= vertices {
                    return Err(self.fail("mesh index outside vertex buffer"));
                }
            }
            left -= take;
        }
        Ok(joints)
    }
    fn clips(&mut self, bones: u32, clips: u32) -> io::Result<()> {
        let words = u64::from(bones) * 12 * CLIP_FRAMES;
        self.require(u64::from(clips) * (1 + words) * 4)?;
        let mut scratch = [0u8; 4096];
        for _ in 0..clips {
            if self.scalar()? <= 0. { return Err(self.fail("nonpositive clip duration")); }
            let mut left = words;
            while left != 0 {
                let take = left.min((scratch.len() / 4) as u64);
                let chunk = &mut scratch[..take as usize * 4];
                self.bytes(chunk)?;
                let (words, rest) = chunk.as_chunks::<4>();
                debug_assert!(rest.is_empty());
                for &word in words {
                    if !f32::from_bits(u32::from_be_bytes(word)).is_finite() {
                        return Err(self.fail("nonfinite animation matrix"));
                    }
                }
                left -= take;
            }
        }
        Ok(())
    }
    fn animals(&mut self) -> io::Result<()> {
        self.magic(*b"HPA2")?;
        let count = self.count(MAX_KINDS, "too many animal kinds")?;
        if count == 0 { return Err(self.fail("empty animal catalog")); }
        let mut ordinals = HashSet::new();
        let mut names = HashSet::new();
        for _ in 0..count {
            if !ordinals.insert(self.word()?) { return Err(self.fail("duplicate animal ordinal")); }
            let n = self.count(MAX_NAME, "animal name too long")?;
            let mut name = vec![0; n as usize];
            self.bytes(&mut name)?;
            if name.is_empty() || std::str::from_utf8(&name).is_err() || !names.insert(name) {
                return Err(self.fail("invalid or duplicate animal name"));
            }
            for i in 0..6 {
                let v = self.scalar()?;
                if v < 0. || ((i == 0 || i >= 4) && v == 0.) {
                    return Err(self.fail("invalid animal gameplay dimensions or statistics"));
                }
            }
            let drops = self.count(MAX_DROP_WORDS, "too many drop entries")?;
            if !drops.is_multiple_of(4) { return Err(self.fail("incomplete drop tuple")); }
            for _ in 0..drops / 4 {
                let id = self.word()?;
                let lo = self.word()?;
                let hi = self.word()?;
                let chance = self.word()?;
                if id > u32::from(u16::MAX) || lo > hi || hi > u32::from(u16::MAX) || chance > 100 {
                    return Err(self.fail("invalid animal drop tuple"));
                }
            }
            let min = self.word()?;
            let span = self.word()?;
            if min.checked_add(span).is_none() { return Err(self.fail("herd range overflow")); }
            let joints = self.mesh()?.max(self.mesh()?);
            let bones = self.count(MAX_BONES, "animal rig exceeds palette")?;
            if bones == 0 || joints > bones { return Err(self.fail("animal mesh references missing joint")); }
            for _ in 0..3 { self.scalar()?; }
            self.clips(bones, 10)?;
        }
        for _ in 0..768 {
            let n = self.count(MAX_POOL, "spawn pool too large")?;
            for _ in 0..n {
                let index = self.word()?;
                // Java indexOf exports -1 when a referenced kind is unavailable.
                if index != u32::MAX && index >= count { return Err(self.fail("invalid spawn kind")); }
            }
        }
        self.end()
    }
    fn hero(&mut self) -> io::Result<()> {
        self.magic(*b"HPH2")?;
        for _ in 0..2 {
            let n = self.count(MAX_COLORS, "hero color palette too large")?;
            if n == 0 { return Err(self.fail("empty hero color palette")); }
            for _ in 0..n { self.word()?; }
        }
        for _ in 0..2 {
            let mut joints = 0;
            for _ in 0..21 { joints = joints.max(self.mesh()?); }
            let mut gear = HashSet::new();
            loop {
                let id = self.word()?;
                if id == 0 { break; }
                if !(40000..40000 + MAX_GEAR as u32).contains(&id) || !gear.insert(id) {
                    return Err(self.fail("invalid or duplicate hero equipment id"));
                }
                joints = joints.max(self.mesh()?);
            }
            let bones = self.count(MAX_HERO_BONES, "hero rig exceeds reserved palette rows")?;
            if bones == 0 || joints > bones { return Err(self.fail("hero mesh references missing joint")); }
            self.clips(bones, 5)?;
        }
        self.end()
    }
}

pub fn validate_files(animals: &Path, hero: &Path, max_buffer: u64) -> io::Result<(BufReader<File>, BufReader<File>)> {
    fn validate(path: &Path, max_buffer: u64, hero: bool) -> io::Result<BufReader<File>> {
        let file = File::open(path).map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
        let len = file.metadata()?.len();
        let mut reader = BufReader::new(file);
        let mut pack = Pack::new(&mut reader, len, max_buffer);
        let result = if hero { pack.hero() } else { pack.animals() };
        result.map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
        reader.rewind()?;
        Ok(reader)
    }
    Ok((validate(animals, max_buffer, false)?, validate(hero, max_buffer, true)?))
}

// One range per contiguous (kind, LOD), preserving the global palette index
// (including nonzero first_instance). No allocations in the draw loop.
pub fn batches(sorted: &[(usize, usize, usize)]) -> impl Iterator<Item = (usize, usize, Range<u32>)> + '_ {
    let mut first = 0;
    std::iter::from_fn(move || {
        let &(kind, lod, _) = sorted.get(first)?;
        let end = first + sorted[first..].partition_point(|&(k, l, _)| (k, l) == (kind, lod));
        let range = first as u32..end as u32;
        first = end;
        Some((kind, lod, range))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn word(v: &mut Vec<u8>, n: u32) { v.extend(n.to_be_bytes()); }
    fn float(v: &mut Vec<u8>, n: f32) { word(v, n.to_bits()); }
    fn mesh(v: &mut Vec<u8>, bone: u32, index: u32) {
        word(v, 1); word(v, 3);
        for i in [0, 0, 0, 0, 0, bone, 255] { word(v, i); }
        for i in [0, 0, index] { word(v, i); }
    }
    fn clips(v: &mut Vec<u8>, n: usize, bad: bool) {
        for _ in 0..n {
            float(v, 1.);
            for i in 0..384 { float(v, if bad && i == 11 { f32::NAN } else { 0. }); }
        }
    }
    fn animals(bone: u32, index: u32, bad: bool) -> Vec<u8> {
        let mut v = b"HPA2".to_vec();
        for i in [1, 2, 5] { word(&mut v, i); }
        v.extend(b"SHEEP");
        for _ in 0..6 { float(&mut v, 1.); }
        for i in [4, 1, 1, 2, 100, 1, 2] { word(&mut v, i); }
        for _ in 0..2 { mesh(&mut v, bone, index); }
        word(&mut v, 1);
        for _ in 0..3 { float(&mut v, 1.); }
        clips(&mut v, 10, bad);
        for i in 0..768 {
            if i == 0 { word(&mut v, 0); }
            else { word(&mut v, 1); word(&mut v, if i == 1 { u32::MAX } else { 0 }); }
        }
        v
    }
    fn hero(duplicate: bool) -> Vec<u8> {
        let mut v = b"HPH2".to_vec();
        for _ in 0..2 { word(&mut v, 1); word(&mut v, 0xffffff); }
        for _ in 0..2 {
            for _ in 0..21 { mesh(&mut v, 0, 0); }
            word(&mut v, 40001); mesh(&mut v, 0, 0);
            if duplicate { word(&mut v, 40001); mesh(&mut v, 0, 0); }
            word(&mut v, 0); word(&mut v, 1); clips(&mut v, 5, false);
        }
        v
    }
    fn check(v: &[u8], hero: bool, limit: u64) -> io::Result<()> {
        let mut input = v;
        let mut p = Pack::new(&mut input, v.len() as u64, limit);
        if hero { p.hero() } else { p.animals() }
    }
    #[test]
    fn extracted_java_exporter_fixtures() {
        let animals = include_bytes!("../tools/actor_animals.bin");
        let hero = include_bytes!("../tools/actor_hero.bin");
        check(animals, false, 1024).unwrap();
        check(hero, true, 1024).unwrap();
    }
    #[test]
    fn canonical_structures_and_truncated_packs() {
        for (v, is_hero) in [(animals(0, 0, false), false), (hero(false), true)] {
            check(&v, is_hero, 1024).unwrap();
            for n in (0..v.len()).step_by(31).chain(v.len() - 3..v.len()) {
                assert!(check(&v[..n], is_hero, 1024).is_err(), "truncated at {n}");
            }
            let mut extra = v; extra.push(0);
            assert!(check(&extra, is_hero, 1024).is_err());
        }
    }
    #[test]
    fn malformed_geometry_and_catalogs() {
        assert!(check(&animals(1, 0, false), false, 1024).is_err());
        assert!(check(&animals(0, 1, false), false, 1024).is_err());
        assert!(check(&animals(0, 0, true), false, 1024).is_err());
        assert!(check(&animals(0, 0, false), false, 27).is_err());
        assert!(check(&hero(true), true, 1024).is_err());
        let mut v = animals(0, 0, false); v[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(check(&v, false, 1024).is_err());
        let mut v = animals(0, 0, false); v[0] = 0;
        assert!(check(&v, false, 1024).is_err());
    }
    #[test]
    fn grouped_instances_cover_exact_palette_slots() {
        let mut rows = vec![(2, 1, 1), (1, 0, 2), (2, 0, 3), (2, 1, 4), (1, 0, 5)];
        rows.sort_unstable();
        assert_eq!(batches(&rows).collect::<Vec<_>>(), vec![(1, 0, 0..2), (2, 0, 2..3), (2, 1, 3..5)]);
        assert_eq!(batches(&[]).count(), 0);
        for n in 1..=32 {
            let rows = vec![(0, 0, 0); n];
            assert_eq!(batches(&rows).collect::<Vec<_>>(), vec![(0, 0, 0..n as u32)]);
        }
    }
}
