//! Reads and writes gzip files (RFC 1951 and 1952), the wrapping of saved worlds.
use std::sync::OnceLock;

const LEN_BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_MORE: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const FAR_BASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const FAR_MORE: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

pub fn crc(data: &[u8]) -> u32 {
    static TABLE: OnceLock<[u32; 256]> = OnceLock::new();
    let t = TABLE.get_or_init(|| std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| if c & 1 != 0 { 0xedb8_8320 ^ c >> 1 } else { c >> 1 })));
    !data.iter().fold(!0, |c, &b| t[((c ^ b as u32) & 255) as usize] ^ c >> 8)
}

// ------------------------------------------------------------ reading
struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    held: u64,
    n: u32,
}
type Read<T> = Result<T, &'static str>;
const SHORT: &str = "the file ends too early";

impl Bits<'_> {
    fn fill(&mut self) {
        while self.n <= 56 && self.at < self.data.len() {
            self.held |= (self.data[self.at] as u64) << self.n;
            self.at += 1;
            self.n += 8;
        }
    }
    fn take(&mut self, n: u32) -> Read<u32> {
        if self.n < n {
            self.fill();
            if self.n < n {
                return Err(SHORT);
            }
        }
        let v = self.held & ((1 << n) - 1);
        self.held >>= n;
        self.n -= n;
        Ok(v as u32)
    }
    /// Back to whole bytes.
    fn align(&mut self) {
        let odd = self.n % 8;
        self.held >>= odd;
        self.n -= odd;
        self.at -= (self.n / 8) as usize;
        (self.held, self.n) = (0, 0);
    }
}
/// Codes by length, the shortest first.
struct Codes {
    count: [u16; 16],
    symbols: Vec<u16>,
}
impl Codes {
    fn new(lengths: &[u8]) -> Read<Codes> {
        let mut count = [0; 16];
        lengths.iter().for_each(|&l| count[l as usize] += 1);
        count[0] = 0;
        let mut left = 1i32;
        let mut from = [0u16; 16];
        for l in 1..16 {
            left = left * 2 - count[l] as i32;
            if left < 0 {
                return Err("broken code table");
            }
            from[l] = from[l - 1] + count[l - 1];
        }
        let mut symbols = vec![0; lengths.len()];
        for (s, &l) in lengths.iter().enumerate().filter(|(_, l)| **l > 0) {
            symbols[from[l as usize] as usize] = s as u16;
            from[l as usize] += 1;
        }
        Ok(Codes { count, symbols })
    }
    fn next(&self, b: &mut Bits) -> Read<usize> {
        if b.n < 15 {
            b.fill();
        }
        let (mut code, mut first, mut at) = (0i32, 0i32, 0i32);
        for l in 1..16 {
            if b.n < l {
                return Err(SHORT);
            }
            code |= (b.held >> (l - 1) & 1) as i32;
            let n = self.count[l as usize] as i32;
            if code - n < first {
                b.held >>= l;
                b.n -= l;
                return Ok(self.symbols[(at + code - first) as usize] as usize);
            }
            at += n;
            first = (first + n) << 1;
            code <<= 1;
        }
        Err("unknown code")
    }
}
fn inflate(b: &mut Bits, out: &mut Vec<u8>) -> Read<()> {
    let start = out.len();
    loop {
        let last = b.take(1)? == 1;
        let (codes, far) = match b.take(2)? {
            0 => {
                b.align();
                let head = b.data.get(b.at..b.at + 4).ok_or(SHORT)?;
                let n = u16::from_le_bytes([head[0], head[1]]);
                if n != !u16::from_le_bytes([head[2], head[3]]) {
                    return Err("broken block length");
                }
                b.at += 4;
                out.extend_from_slice(b.data.get(b.at..b.at + n as usize).ok_or(SHORT)?);
                b.at += n as usize;
                if last {
                    return Ok(());
                }
                continue;
            }
            1 => (Codes::new(&fixed())?, Codes::new(&[5; 30])?),
            2 => {
                let (n, m, k) = (b.take(5)? as usize + 257, b.take(5)? as usize + 1, b.take(4)? as usize + 4);
                let mut small = [0; 19];
                for &o in &ORDER[..k] {
                    small[o] = b.take(3)? as u8;
                }
                let small = Codes::new(&small)?;
                let mut l: Vec<u8> = Vec::with_capacity(n + m);
                while l.len() < n + m {
                    let (v, times) = match small.next(b)? {
                        16 => (*l.last().ok_or("broken code table")?, 3 + b.take(2)?),
                        17 => (0, 3 + b.take(3)?),
                        18 => (0, 11 + b.take(7)?),
                        v => (v as u8, 1),
                    };
                    l.extend(std::iter::repeat_n(v, times as usize));
                }
                if l.len() > n + m {
                    return Err("broken code table");
                }
                (Codes::new(&l[..n])?, Codes::new(&l[n..])?)
            }
            _ => return Err("unknown block"),
        };
        loop {
            match codes.next(b)? {
                v @ 0..256 => out.push(v as u8),
                256 => break,
                v => {
                    let k = v - 257;
                    let n = *LEN_BASE.get(k).ok_or("unknown length")? as usize + b.take(LEN_MORE[k] as u32)? as usize;
                    let k = far.next(b)?;
                    let d = *FAR_BASE.get(k).ok_or("unknown distance")? as usize + b.take(FAR_MORE[k] as u32)? as usize;
                    if d > out.len() - start {
                        return Err("a distance beyond the start");
                    }
                    for _ in 0..n {
                        out.push(out[out.len() - d]);
                    }
                }
            }
        }
        if last {
            return Ok(());
        }
    }
}
fn fixed() -> [u8; 288] {
    std::array::from_fn(|i| if i < 144 { 8 } else if i < 256 { 9 } else if i < 280 { 7 } else { 8 })
}
/// Unpacks a gzip file, which may have several parts.
pub fn unpack(data: &[u8]) -> Read<Vec<u8>> {
    let mut out = Vec::new();
    let mut at = 0;
    loop {
        let h = data.get(at..at + 10).ok_or(SHORT)?;
        if h[..3] != [0x1f, 0x8b, 8] {
            return Err("not a gzip file");
        }
        let flags = h[3];
        at += 10;
        if flags & 4 != 0 {
            let n = data.get(at..at + 2).ok_or(SHORT)?;
            at += 2 + u16::from_le_bytes([n[0], n[1]]) as usize;
        }
        for f in [8, 16] {
            if flags & f != 0 {
                at += data.get(at..).and_then(|d| d.iter().position(|&b| b == 0)).ok_or(SHORT)? + 1;
            }
        }
        if flags & 2 != 0 {
            at += 2;
        }
        let from = out.len();
        let mut b = Bits { data, at, held: 0, n: 0 };
        inflate(&mut b, &mut out)?;
        b.align();
        let end = data.get(b.at..b.at + 8).ok_or(SHORT)?;
        let word = |i: usize| u32::from_le_bytes(end[i..i + 4].try_into().unwrap());
        if word(0) != crc(&out[from..]) || word(4) != (out.len() - from) as u32 {
            return Err("the file is damaged");
        }
        at = b.at + 8;
        if at == data.len() {
            return Ok(out);
        }
    }
}

/// Unpacks data without any head or sum, as files in a ZIP are kept.
pub fn plain(data: &[u8]) -> Read<Vec<u8>> {
    let mut out = Vec::new();
    inflate(&mut Bits { data, at: 0, held: 0, n: 0 }, &mut out)?;
    Ok(out)
}
/// Unpacks zlib data: the same, with a head of two bytes and another sum at the end.
pub fn unzlib(data: &[u8]) -> Read<Vec<u8>> {
    if data.len() < 6 || data[0] & 15 != 8 || !(data[0] as u32 * 256 + data[1] as u32).is_multiple_of(31) || data[1] & 32 != 0 {
        return Err("not zlib data");
    }
    let mut out = Vec::new();
    let mut b = Bits { data, at: 2, held: 0, n: 0 };
    inflate(&mut b, &mut out)?;
    b.align();
    let end = data.get(b.at..b.at + 4).ok_or(SHORT)?;
    let (mut x, mut y) = (1u32, 0u32);
    for part in out.chunks(5000) {
        for &v in part {
            x += v as u32;
            y += x;
        }
        x %= 65521;
        y %= 65521;
    }
    if u32::from_be_bytes(end.try_into().unwrap()) != y << 16 | x {
        return Err("the data is damaged");
    }
    Ok(out)
}

// ------------------------------------------------------------ writing
struct Writer {
    out: Vec<u8>,
    held: u64,
    n: u32,
}
impl Writer {
    fn put(&mut self, v: u32, n: u32) {
        self.held |= (v as u64) << self.n;
        self.n += n;
        while self.n >= 8 {
            self.out.push(self.held as u8);
            self.held >>= 8;
            self.n -= 8;
        }
    }
    fn end(&mut self) {
        if self.n > 0 {
            self.out.push(self.held as u8);
        }
        (self.held, self.n) = (0, 0);
    }
}
/// Lengths of codes for things that come up so often, none longer than most.
fn lengths(often: &[u32], most: usize) -> Vec<u8> {
    let mut l = vec![0u8; often.len()];
    let mut used: Vec<(u32, usize)> = often.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, &n)| (n, i)).collect();
    used.sort_unstable();
    if used.len() < 3 {
        // a table needs two codes to be complete
        used.iter().for_each(|u| l[u.1] = 1);
        if used.len() == 1 {
            l[usize::from(used[0].1 == 0)] = 1;
        }
        return l;
    }
    // package-merge
    let mut row: Vec<(u64, Vec<u16>)> = Vec::new();
    for _ in 0..most {
        let mut next: Vec<(u64, Vec<u16>)> = row.chunks_exact(2).map(|p| (p[0].0 + p[1].0, [p[0].1.as_slice(), &p[1].1].concat())).collect();
        next.extend(used.iter().map(|&(n, i)| (n as u64, vec![i as u16])));
        next.sort_by_key(|p| p.0);
        row = next;
    }
    row.iter().take(2 * used.len() - 2).flat_map(|p| &p.1).for_each(|&i| l[i as usize] += 1);
    l
}
/// The codes that belong to lengths, turned round as they are written.
fn codes(l: &[u8]) -> Vec<u32> {
    let mut next = [0u32; 17];
    for n in 1..16 {
        next[n + 1] = (next[n] + l.iter().filter(|&&x| x as usize == n).count() as u32) << 1;
    }
    l.iter()
        .map(|&n| {
            if n == 0 {
                return 0;
            }
            let c = next[n as usize];
            next[n as usize] += 1;
            c.reverse_bits() >> (32 - n as u32)
        })
        .collect()
}
fn place(base: &[u16], v: usize) -> usize {
    base.partition_point(|&b| b as usize <= v) - 1
}
/// Writes what has been found: length and distance, or distance 0 and a byte.
fn block(w: &mut Writer, found: &[(u16, u16)], last: bool) {
    let (mut a, mut b) = (vec![0u32; 286], vec![0u32; 30]);
    a[256] = 1;
    for &(n, d) in found {
        if d == 0 {
            a[n as usize] += 1;
        } else {
            a[257 + place(&LEN_BASE, n as usize)] += 1;
            b[place(&FAR_BASE, d as usize)] += 1;
        }
    }
    if b.iter().all(|&n| n == 0) {
        b[0] = 1;
    }
    let (la, lb) = (lengths(&a, 15), lengths(&b, 15));
    let ends = |l: &[u8], least: usize| (l.iter().rposition(|&x| x > 0).unwrap() + 1).max(least);
    let (n, m) = (ends(&la, 257), ends(&lb, 1));
    let all = [&la[..n], &lb[..m]].concat();
    // the lengths themselves, with runs
    let mut runs: Vec<(usize, u32, u32)> = Vec::new();
    let mut i = 0;
    while i < all.len() {
        let v = all[i];
        let run = all[i..].iter().take_while(|&&x| x == v).count();
        let (s, more, bits, used) = if v == 0 && run >= 11 {
            (18, run.min(138) - 11, 7, run.min(138))
        } else if v == 0 && run >= 3 {
            (17, run - 3, 3, run)
        } else if i > 0 && all[i - 1] == v && run >= 3 {
            (16, run.min(6) - 3, 2, run.min(6))
        } else {
            (v as usize, 0, 0, 1)
        };
        runs.push((s, more as u32, bits));
        i += used;
    }
    let mut c = vec![0u32; 19];
    runs.iter().for_each(|r| c[r.0] += 1);
    let lc = lengths(&c, 7);
    let k = (ORDER.iter().rposition(|&o| lc[o] > 0).unwrap() + 1).max(4);
    w.put(u32::from(last) | 2 << 1, 3);
    w.put(n as u32 - 257, 5);
    w.put(m as u32 - 1, 5);
    w.put(k as u32 - 4, 4);
    ORDER[..k].iter().for_each(|&o| w.put(lc[o] as u32, 3));
    let cc = codes(&lc);
    for (s, more, bits) in runs {
        w.put(cc[s], lc[s] as u32);
        w.put(more, bits);
    }
    let (ca, cb) = (codes(&la), codes(&lb));
    for &(n, d) in found {
        if d == 0 {
            w.put(ca[n as usize], la[n as usize] as u32);
            continue;
        }
        let k = place(&LEN_BASE, n as usize);
        w.put(ca[257 + k], la[257 + k] as u32);
        w.put((n - LEN_BASE[k]) as u32, LEN_MORE[k] as u32);
        let k = place(&FAR_BASE, d as usize);
        w.put(cb[k], lb[k] as u32);
        w.put((d - FAR_BASE[k]) as u32, FAR_MORE[k] as u32);
    }
    w.put(ca[256], la[256] as u32);
}
pub fn pack(data: &[u8]) -> Vec<u8> {
    const NONE: u32 = u32::MAX;
    const FAR: usize = 32768;
    let mut w = Writer { out: vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0], held: 0, n: 0 };
    let hash = |i: usize| (u32::from_le_bytes([data[i], data[i + 1], data[i + 2], 0]).wrapping_mul(0x9e37_79b1) >> 17) as usize;
    let (mut head, mut before) = (vec![NONE; 1 << 15], vec![NONE; FAR]);
    let mut found: Vec<(u16, u16)> = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let (mut best, mut far) = (2, 0);
        if i + 3 <= data.len() {
            let most = (data.len() - i).min(258);
            let mut at = head[hash(i)];
            for _ in 0..48 {
                if at == NONE || i - at as usize > FAR {
                    break;
                }
                let k = at as usize;
                if best >= most {
                    break;
                }
                if data[k + best] == data[i + best] {
                    let n = data[k..k + most].iter().zip(&data[i..]).take_while(|(a, b)| a == b).count();
                    if n > best {
                        (best, far) = (n, i - k);
                    }
                }
                let older = before[k % FAR];
                if older != NONE && older >= at {
                    break; // that place has been taken by something newer
                }
                at = older;
            }
        }
        let n = if far > 0 { best } else { 1 };
        found.push(if far > 0 { (n as u16, far as u16) } else { (data[i] as u16, 0) });
        for k in i..(i + n).min(data.len().saturating_sub(2)) {
            let h = hash(k);
            before[k % FAR] = head[h];
            head[h] = k as u32;
        }
        i += n;
        if found.len() == 1 << 15 && i < data.len() {
            block(&mut w, &found, false);
            found.clear();
        }
    }
    block(&mut w, &found, true);
    w.end();
    w.out.extend(crc(data).to_le_bytes());
    w.out.extend((data.len() as u32).to_le_bytes());
    w.out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() {
        let mut x = 12345u32;
        let mut r = move || {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            x >> 8
        };
        for n in [0, 1, 2, 3, 5, 257, 258, 259, 1000, 32768, 32769, 70000, 400_000] {
            for kind in 0..5 {
                let d: Vec<u8> = (0..n).map(|i| match kind { 0 => 0, 1 => r() as u8, 2 => (i / 7 % 5) as u8, 3 => if r() % 9 == 0 { r() as u8 } else { 3 }, _ => (r() % 3 * (i as u32 / 1000)) as u8 }).collect();
                let p = pack(&d);
                assert_eq!(unpack(&p).unwrap(), d, "{n} {kind}");
                if n > 10 {
                    assert!(unpack(&p[..p.len() - 9]).is_err());
                }
            }
        }
        assert_eq!(crc(b"123456789"), 0xcbf4_3926);
    }
}
