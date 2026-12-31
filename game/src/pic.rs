//! Reads PNG and JPEG and writes PNG.
use crate::prelude::*;

/// Red, green, blue and opacity, row by row from the top.
pub struct Pic {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
    /// Made of greys only.
    pub grey: bool,
}
type Read<T> = Result<T, &'static str>;
impl Pic {
    /// A smaller copy, in which every pixel is the mean of what it covers.
    pub fn smaller(&self, w: usize, h: usize) -> Pic {
        let mut px = vec![0; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let (x0, x1) = (x as f64 * self.w as f64 / w as f64, (x + 1) as f64 * self.w as f64 / w as f64);
                let (y0, y1) = (y as f64 * self.h as f64 / h as f64, (y + 1) as f64 * self.h as f64 / h as f64);
                let (mut c, mut all, mut a) = ([0.; 3], 0., 0.);
                for j in y0 as usize..(y1.ceil() as usize).min(self.h) {
                    for i in x0 as usize..(x1.ceil() as usize).min(self.w) {
                        let part = ((i + 1) as f64).min(x1) - (i as f64).max(x0);
                        let part = part * (((j + 1) as f64).min(y1) - (j as f64).max(y0));
                        let p = &self.px[(j * self.w + i) * 4..][..4];
                        all += part;
                        a += part * p[3] as f64;
                        (0..3).for_each(|k| c[k] += part * p[3] as f64 * p[k] as f64);
                    }
                }
                let to = &mut px[(y * w + x) * 4..][..4];
                (0..3).for_each(|k| to[k] = if a > 0. { (c[k] / a + 0.5) as u8 } else { 0 });
                to[3] = (a / all + 0.5) as u8;
            }
        }
        Pic { w, h, px, grey: self.grey }
    }
}

pub fn read(b: &[u8]) -> Read<Pic> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        png(b)
    } else if b.starts_with(&[0xff, 0xd8]) {
        Jpeg::read(b)
    } else {
        Err("neither PNG nor JPEG")
    }
}
/// Width and height, without unpacking anything.
pub fn size(b: &[u8]) -> Option<(usize, usize)> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") && b.len() > 24 {
        return Some((be(b, 16), be(b, 20)));
    }
    let mut i = 2;
    while b.starts_with(&[0xff, 0xd8]) && i + 9 < b.len() {
        if b[i] != 0xff {
            i += 1;
            continue;
        }
        match b[i + 1] {
            0xc0..=0xc2 => return Some(((b[i + 7] as usize) << 8 | b[i + 8] as usize, (b[i + 5] as usize) << 8 | b[i + 6] as usize)),
            0xff => i += 1,
            _ => i += 2 + ((b[i + 2] as usize) << 8 | b[i + 3] as usize),
        }
    }
    None
}
fn be(b: &[u8], i: usize) -> usize {
    u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize
}

// ---- PNG
fn png(b: &[u8]) -> Read<Pic> {
    let (mut i, mut data, mut palette, mut clear): (usize, Vec<u8>, &[u8], &[u8]) = (8, vec![], &[], &[]);
    let (mut w, mut h, mut bits, mut kind, mut woven) = (0, 0, 0, 0, false);
    while i + 12 <= b.len() {
        let n = be(b, i);
        let d = b.get(i + 8..i + 8 + n).ok_or("cut off")?;
        match &b[i + 4..i + 8] {
            b"IHDR" => (w, h, bits, kind, woven) = (be(d, 0), be(d, 4), d[8] as usize, d[9], d[12] == 1),
            b"PLTE" => palette = d,
            b"tRNS" => clear = d,
            b"IDAT" => data.extend_from_slice(d),
            b"IEND" => break,
            _ => {}
        }
        i += 12 + n;
    }
    let many = match kind {
        0 | 3 => 1,
        2 => 3,
        4 => 2,
        6 => 4,
        _ => return Err("an unknown kind of PNG"),
    };
    if w == 0 || h == 0 || w * h > 1 << 28 {
        return Err("no size");
    }
    let raw = hpcore::gzip::unzlib(&data).map_err(|_| "broken")?;
    let mut o = vec![0; w * h * 4];
    let mut at = 0;
    let steps: &[[usize; 4]] = if woven { &[[0, 0, 8, 8], [4, 0, 8, 8], [0, 4, 4, 8], [2, 0, 4, 4], [0, 2, 2, 4], [1, 0, 2, 2], [0, 1, 1, 2]] } else { &[[0, 0, 1, 1]] };
    for &[x0, y0, dx, dy] in steps {
        let (pw, ph) = ((w + dx - 1 - x0) / dx, (h + dy - 1 - y0) / dy);
        if pw == 0 || ph == 0 {
            continue;
        }
        let (row, step) = ((pw * many * bits).div_ceil(8), (many * bits / 8).max(1));
        let mut last = vec![0u8; row];
        for y in 0..ph {
            let f = *raw.get(at).ok_or("too short")?;
            let mut l = raw.get(at + 1..at + 1 + row).ok_or("too short")?.to_vec();
            at += 1 + row;
            for k in 0..row {
                let (a, u, c) = (if k >= step { l[k - step] } else { 0 }, last[k], if k >= step { last[k - step] } else { 0 });
                let add = match f {
                    0 => 0,
                    1 => a,
                    2 => u,
                    3 => ((a as u32 + u as u32) / 2) as u8,
                    _ => {
                        let (a, u, c) = (a as i32, u as i32, c as i32);
                        let (pa, pb, pc) = ((u - c).abs(), (a - c).abs(), (a + u - 2 * c).abs());
                        (if pa <= pb && pa <= pc { a } else if pb <= pc { u } else { c }) as u8
                    }
                };
                l[k] = l[k].wrapping_add(add);
            }
            for x in 0..pw {
                // whole numbers as they are stored, and as 8 bits
                let part = |c: usize| -> (u32, u8) {
                    let k = x * many + c;
                    match bits {
                        8 => (l[k] as u32, l[k]),
                        16 => ((l[k * 2] as u32) << 8 | l[k * 2 + 1] as u32, l[k * 2]),
                        _ => {
                            let v = (l[k * bits / 8] >> (8 - bits - k * bits % 8)) as u32 & ((1 << bits) - 1);
                            (v, (v * 255 / ((1 << bits) - 1)) as u8)
                        }
                    }
                };
                let gone = |n: usize| clear.len() >= n * 2 && (0..n).all(|c| part(c).0 == (clear[c * 2] as u32) << 8 | clear[c * 2 + 1] as u32);
                let p = match kind {
                    0 => [part(0).1, part(0).1, part(0).1, if gone(1) { 0 } else { 255 }],
                    2 => [part(0).1, part(1).1, part(2).1, if gone(3) { 0 } else { 255 }],
                    3 => {
                        let k = part(0).0 as usize;
                        let c = palette.get(k * 3..k * 3 + 3).ok_or("no such colour")?;
                        [c[0], c[1], c[2], clear.get(k).copied().unwrap_or(255)]
                    }
                    4 => [part(0).1, part(0).1, part(0).1, part(1).1],
                    _ => [part(0).1, part(1).1, part(2).1, part(3).1],
                };
                let to = ((y0 + y * dy) * w + x0 + x * dx) * 4;
                o[to..to + 4].copy_from_slice(&p);
            }
            last = l;
        }
    }
    Ok(Pic { w, h, px: o, grey: kind == 0 || kind == 4 })
}
/// A PNG of red, green and blue, with opacity if `many` is 4.
pub fn write_png(w: usize, h: usize, many: usize, px: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * many + 1) * h);
    for y in 0..h {
        let row = &px[y * w * many..(y + 1) * w * many];
        let up = |k: usize| if y > 0 { px[(y - 1) * w * many + k] } else { 0 };
        raw.push(if y > 0 { 2 } else { 1 });
        for k in 0..row.len() {
            raw.push(row[k].wrapping_sub(if y > 0 { up(k) } else if k >= many { row[k - many] } else { 0 }));
        }
    }
    // the same stream as in a gzip file, with another head and sum
    let g = hpcore::gzip::pack(&raw);
    let (mut a, mut b) = (1u32, 0u32);
    for v in &raw {
        a = (a + *v as u32) % 65521;
        b = (b + a) % 65521;
    }
    let mut z = vec![0x78, 0x9c];
    z.extend_from_slice(&g[10..g.len() - 8]);
    z.extend_from_slice(&(b << 16 | a).to_be_bytes());
    let mut o = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |name: &[u8], d: &[u8]| {
        o.extend_from_slice(&(d.len() as u32).to_be_bytes());
        let from = o.len();
        o.extend_from_slice(name);
        o.extend_from_slice(d);
        let c = hpcore::gzip::crc(&o[from..]);
        o.extend_from_slice(&c.to_be_bytes());
    };
    let mut head = vec![];
    head.extend_from_slice(&(w as u32).to_be_bytes());
    head.extend_from_slice(&(h as u32).to_be_bytes());
    head.extend_from_slice(&[8, if many == 4 { 6 } else { 2 }, 0, 0, 0]);
    chunk(b"IHDR", &head);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    o
}

// ---- JPEG, with the same rounding as stb_image, which read the models' pictures before
const ZIGZAG: [u8; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37,
    44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];
#[derive(Clone, Default)]
struct Huff {
    /// For each 16 bits that may come: length << 8 | value; 0 for none.
    table: Vec<u16>,
}
#[derive(Clone, Default)]
struct Part {
    id: u8,
    h: usize,
    v: usize,
    quant: usize,
    dc: usize,
    ac: usize,
    pred: i32,
    /// Blocks in a row and rows of blocks, with those beyond the border.
    bw: usize,
    bh: usize,
    /// Pixels that belong to the picture.
    w: usize,
    hh: usize,
    coef: Vec<i16>,
    px: Vec<u8>,
}
struct Jpeg<'a> {
    b: &'a [u8],
    at: usize,
    bits: u32,
    have: u32,
    end: bool,
    w: usize,
    h: usize,
    progressive: bool,
    quant: [[u16; 64]; 4],
    dc: [Huff; 4],
    ac: [Huff; 4],
    parts: Vec<Part>,
    restart: usize,
    eob: i32,
    rgb: Option<bool>,
}
impl<'a> Jpeg<'a> {
    fn read(b: &'a [u8]) -> Read<Pic> {
        let mut j = Jpeg {
            b,
            at: 2,
            bits: 0,
            have: 0,
            end: false,
            w: 0,
            h: 0,
            progressive: false,
            quant: [[0; 64]; 4],
            dc: Default::default(),
            ac: Default::default(),
            parts: vec![],
            restart: 0,
            eob: 0,
            rgb: None,
        };
        j.go()?;
        j.finish()
    }
    fn word(&self, i: usize) -> Read<usize> {
        Ok((*self.b.get(i).ok_or("cut off")? as usize) << 8 | *self.b.get(i + 1).ok_or("cut off")? as usize)
    }
    fn go(&mut self) -> Read<()> {
        loop {
            while self.at < self.b.len() && self.b[self.at] != 0xff {
                self.at += 1;
            }
            while self.at < self.b.len() && self.b[self.at] == 0xff {
                self.at += 1;
            }
            let Some(&m) = self.b.get(self.at) else { return if self.parts.is_empty() { Err("cut off") } else { Ok(()) } };
            self.at += 1;
            if m == 0xd9 {
                return Ok(());
            }
            if m == 0 || (0xd0..=0xd8).contains(&m) {
                continue;
            }
            let n = self.word(self.at)?;
            let d = self.b.get(self.at + 2..self.at + n).ok_or("cut off")?;
            self.at += n;
            match m {
                0xdb => {
                    let mut i = 0;
                    while i < d.len() {
                        let (wide, t) = (d[i] >> 4 != 0, (d[i] & 3) as usize);
                        i += 1;
                        for z in ZIGZAG {
                            self.quant[t][z as usize] = if wide { (d[i] as u16) << 8 | d[i + 1] as u16 } else { d[i] as u16 };
                            i += if wide { 2 } else { 1 };
                        }
                    }
                }
                0xc4 => {
                    let mut i = 0;
                    while i + 17 <= d.len() {
                        let (kind, t) = (d[i] >> 4, (d[i] & 3) as usize);
                        let counts = &d[i + 1..i + 17];
                        i += 17;
                        let mut table = vec![0u16; 65536];
                        let mut code = 0usize;
                        for (l, &c) in counts.iter().enumerate() {
                            for _ in 0..c {
                                let from = code << (15 - l);
                                let v = *d.get(i).ok_or("cut off")?;
                                table.get_mut(from..from + (1 << (15 - l))).ok_or("bad codes")?.fill(((l + 1) << 8) as u16 | v as u16);
                                code += 1;
                                i += 1;
                            }
                            code <<= 1;
                        }
                        (if kind == 0 { &mut self.dc } else { &mut self.ac })[t] = Huff { table };
                    }
                }
                0xc0..=0xc2 => {
                    self.progressive = m == 0xc2;
                    if d[0] != 8 {
                        return Err("only 8 bits");
                    }
                    (self.h, self.w) = ((d[1] as usize) << 8 | d[2] as usize, (d[3] as usize) << 8 | d[4] as usize);
                    if self.w == 0 || self.h == 0 {
                        return Err("no size");
                    }
                    self.parts = d[6..].chunks_exact(3).take(d[5] as usize).map(|c| Part { id: c[0], h: (c[1] >> 4) as usize, v: (c[1] & 15) as usize, quant: (c[2] & 3) as usize, ..Default::default() }).collect();
                    let (hm, vm) = self.most();
                    if self.parts.iter().any(|p| p.h == 0 || p.v == 0) || hm == 0 {
                        return Err("bad parts");
                    }
                    let (mx, my) = (self.w.div_ceil(hm * 8), self.h.div_ceil(vm * 8));
                    for p in &mut self.parts {
                        p.w = (self.w * p.h).div_ceil(hm);
                        p.hh = (self.h * p.v).div_ceil(vm);
                        p.bw = mx * p.h;
                        p.bh = my * p.v;
                        p.coef = vec![0; p.bw * p.bh * 64];
                    }
                }
                0xc3 | 0xc5..=0xcf => return Err("this kind of JPEG is not read"),
                0xdd => self.restart = (d[0] as usize) << 8 | d[1] as usize,
                0xee if d.starts_with(b"Adobe") && d.len() > 11 => self.rgb = Some(d[11] == 0),
                0xda => self.scan(d)?,
                _ => {}
            }
        }
    }
    fn most(&self) -> (usize, usize) {
        (self.parts.iter().map(|p| p.h).max().unwrap_or(0), self.parts.iter().map(|p| p.v).max().unwrap_or(0))
    }
    fn fill(&mut self) {
        while self.have <= 24 {
            let mut v = 0;
            if !self.end {
                match self.b.get(self.at) {
                    Some(0xff) => {
                        let mut k = self.at + 1;
                        while self.b.get(k) == Some(&0xff) {
                            k += 1;
                        }
                        if self.b.get(k) == Some(&0) {
                            v = 0xff;
                            self.at = k + 1;
                        } else {
                            self.end = true
                        }
                    }
                    Some(x) => {
                        v = *x;
                        self.at += 1
                    }
                    None => self.end = true,
                }
            }
            self.bits |= (v as u32) << (24 - self.have);
            self.have += 8;
        }
    }
    fn bits(&mut self, n: u32) -> i32 {
        if n == 0 {
            return 0;
        }
        if self.have < n {
            self.fill();
        }
        let v = self.bits >> (32 - n);
        self.bits <<= n;
        self.have -= n;
        v as i32
    }
    /// A number of n bits, whose first bit says whether it is above 0.
    fn signed(&mut self, n: u32) -> i32 {
        let v = self.bits(n);
        if n > 0 && v < 1 << (n - 1) { v - (1 << n) + 1 } else { v }
    }
    fn code(&mut self, ac: bool, t: usize) -> Read<usize> {
        if self.have < 16 {
            self.fill();
        }
        let h = if ac { &self.ac[t] } else { &self.dc[t] };
        let v = *h.table.get((self.bits >> 16) as usize).ok_or("no codes")?;
        if v == 0 {
            return Err("bad code");
        }
        self.bits <<= v >> 8;
        self.have -= (v >> 8) as u32;
        Ok((v & 255) as usize)
    }
    fn scan(&mut self, d: &[u8]) -> Read<()> {
        let n = d[0] as usize;
        let mut on = vec![];
        for c in d[1..1 + n * 2].chunks_exact(2) {
            let k = self.parts.iter().position(|p| p.id == c[0]).ok_or("no such part")?;
            self.parts[k].dc = (c[1] >> 4 & 3) as usize;
            self.parts[k].ac = (c[1] & 3) as usize;
            on.push(k);
        }
        let (from, to, hi, lo) = (d[1 + n * 2] as usize, d[2 + n * 2] as usize, d[3 + n * 2] >> 4, d[3 + n * 2] & 15);
        self.fresh();
        let (hm, vm) = self.most();
        let mut left = if self.restart == 0 { usize::MAX } else { self.restart };
        let mut one = |s: &mut Self, k: usize, x: usize, y: usize| s.block(k, (y * s.parts[k].bw + x) * 64, from, to, hi, lo);
        // one part alone lies there without what is beyond the border
        let single = on.len() == 1;
        let (nx, ny) = if single { (self.parts[on[0]].w.div_ceil(8), self.parts[on[0]].hh.div_ceil(8)) } else { (self.w.div_ceil(hm * 8), self.h.div_ceil(vm * 8)) };
        for y in 0..ny {
            for x in 0..nx {
                if single {
                    one(self, on[0], x, y)?;
                } else {
                    for &k in &on {
                        for v in 0..self.parts[k].v {
                            for h in 0..self.parts[k].h {
                                let (h2, v2) = (self.parts[k].h, self.parts[k].v);
                                one(self, k, x * h2 + h, y * v2 + v)?;
                            }
                        }
                    }
                }
                left -= 1;
                if left == 0 {
                    // the next marker says that everything begins anew
                    while self.at + 1 < self.b.len() && !(self.b[self.at] == 0xff && self.b[self.at + 1] != 0 && self.b[self.at + 1] != 0xff) {
                        self.at += 1;
                    }
                    if !(0xd0..=0xd7).contains(self.b.get(self.at + 1).unwrap_or(&0)) {
                        return Ok(());
                    }
                    self.at += 2;
                    self.fresh();
                    left = self.restart;
                }
            }
        }
        Ok(())
    }
    fn fresh(&mut self) {
        (self.bits, self.have, self.end, self.eob) = (0, 0, false, 0);
        for p in &mut self.parts {
            p.pred = 0;
        }
    }
    fn block(&mut self, k: usize, at: usize, from: usize, to: usize, hi: u8, lo: u8) -> Read<()> {
        let (dc, ac) = (self.parts[k].dc, self.parts[k].ac);
        if !self.progressive {
            let t = self.code(false, dc)? as u32;
            let v = self.signed(t);
            self.parts[k].pred += v;
            self.parts[k].coef[at] = self.parts[k].pred as i16;
            let mut i = 1;
            while i < 64 {
                let c = self.code(true, ac)?;
                let (r, s) = (c >> 4, c & 15);
                if s == 0 {
                    if c != 0xf0 {
                        break;
                    }
                    i += 16;
                    continue;
                }
                i += r;
                let v = self.signed(s as u32);
                self.parts[k].coef[at + *ZIGZAG.get(i).ok_or("bad code")? as usize] = v as i16;
                i += 1;
            }
            return Ok(());
        }
        if from == 0 {
            if hi == 0 {
                let t = self.code(false, dc)? as u32;
                let v = self.signed(t);
                self.parts[k].pred += v;
                self.parts[k].coef[at] = (self.parts[k].pred << lo) as i16;
            } else if self.bits(1) != 0 {
                self.parts[k].coef[at] += 1 << lo;
            }
            return Ok(());
        }
        if hi == 0 {
            if self.eob > 0 {
                self.eob -= 1;
                return Ok(());
            }
            let mut i = from;
            while i <= to {
                let c = self.code(true, ac)?;
                let (r, s) = (c >> 4, c & 15);
                if s == 0 {
                    if r < 15 {
                        self.eob = (1 << r) - 1 + self.bits(r as u32);
                        break;
                    }
                    i += 16;
                } else {
                    i += r;
                    let v = self.signed(s as u32);
                    self.parts[k].coef[at + *ZIGZAG.get(i).ok_or("bad code")? as usize] = (v << lo) as i16;
                    i += 1;
                }
            }
            return Ok(());
        }
        // one more bit for what is there already
        let bit = 1i16 << lo;
        let mut i = from;
        if self.eob == 0 {
            while i <= to {
                let c = self.code(true, ac)?;
                let (mut r, s) = (c >> 4, c & 15);
                let mut v = 0;
                if s == 0 {
                    if r < 15 {
                        self.eob = (1 << r) + self.bits(r as u32);
                        break;
                    }
                } else {
                    v = if self.bits(1) != 0 { bit } else { -bit };
                }
                while i <= to {
                    let q = at + ZIGZAG[i] as usize;
                    i += 1;
                    if self.parts[k].coef[q] != 0 {
                        self.more(k, q, bit);
                    } else {
                        if r == 0 {
                            self.parts[k].coef[q] = v;
                            break;
                        }
                        r -= 1;
                    }
                }
            }
        }
        if self.eob > 0 {
            self.eob -= 1;
            while i <= to {
                let q = at + ZIGZAG[i] as usize;
                if self.parts[k].coef[q] != 0 {
                    self.more(k, q, bit);
                }
                i += 1;
            }
        }
        Ok(())
    }
    fn more(&mut self, k: usize, q: usize, bit: i16) {
        if self.bits(1) != 0 {
            let c = &mut self.parts[k].coef[q];
            if *c & bit == 0 {
                *c += if *c > 0 { bit } else { -bit };
            }
        }
    }
    fn finish(mut self) -> Read<Pic> {
        if self.parts.is_empty() {
            return Err("nothing in it");
        }
        for p in &mut self.parts {
            let q = &self.quant[p.quant];
            let wide = p.bw * 8;
            p.px = vec![0; wide * p.bh * 8];
            for by in 0..p.bh {
                for bx in 0..p.bw {
                    let c = &p.coef[(by * p.bw + bx) * 64..][..64];
                    let d: [i32; 64] = std::array::from_fn(|i| c[i].wrapping_mul(q[i] as i16) as i32);
                    cosines(&d, &mut p.px[by * 8 * wide + bx * 8..], wide);
                }
            }
        }
        let (w, h, (hm, vm), n) = (self.w, self.h, self.most(), self.parts.len());
        let mut o = vec![255; w * h * 4];
        let rgb = n == 3 && (self.parts.iter().map(|p| p.id).eq(*b"RGB") || self.rgb == Some(true));
        let mut state: Vec<(usize, usize, usize, usize)> = self.parts.iter().map(|p| (vm / p.v / 2, 0, 0, 0)).collect();
        let mut line = vec![vec![0u8; w + 8]; n];
        for y in 0..h {
            for (k, p) in self.parts.iter().enumerate() {
                let (hs, vs, wide) = (hm / p.h, vm / p.v, p.bw * 8);
                let (step, pos, l0, l1) = &mut state[k];
                let bottom = *step >= vs / 2;
                let (near, far) = if bottom { (*l1, *l0) } else { (*l0, *l1) };
                larger(&mut line[k], &p.px[near * wide..], &p.px[far * wide..], w.div_ceil(hs), hs, vs);
                *step += 1;
                if *step >= vs {
                    *step = 0;
                    *l0 = *l1;
                    *pos += 1;
                    if *pos < p.hh {
                        *l1 += 1;
                    }
                }
            }
            for x in 0..w {
                let to = &mut o[(y * w + x) * 4..][..3];
                if n < 3 {
                    to.fill(line[0][x]);
                } else if rgb {
                    to.copy_from_slice(&[line[0][x], line[1][x], line[2][x]]);
                } else {
                    let f = |v: f32| ((v * 4096. + 0.5) as i32) << 8;
                    let (l, cb, cr) = (((line[0][x] as i32) << 20) + (1 << 19), line[1][x] as i32 - 128, line[2][x] as i32 - 128);
                    let c = [l + cr * f(1.402), l + cr * -f(0.71414) + ((cb * -f(0.34414)) as u32 & 0xffff0000) as i32, l + cb * f(1.772)];
                    for i in 0..3 {
                        to[i] = (c[i] >> 20).clamp(0, 255) as u8;
                    }
                    if n == 4 {
                        // black on top, turned round
                        for v in to.iter_mut() {
                            let t = (if self.rgb == Some(false) { 255 - *v } else { *v }) as u32 * line[3][x] as u32 + 128;
                            *v = ((t + (t >> 8)) >> 8) as u8;
                        }
                    }
                }
            }
        }
        Ok(Pic { w, h, px: o, grey: n < 3 })
    }
}
/// A row in its full width.
fn larger(o: &mut [u8], near: &[u8], far: &[u8], w: usize, hs: usize, vs: usize) {
    let (n, f) = (|i: usize| near[i] as u32, |i: usize| far[i] as u32);
    let mut put = |i: usize, v: u32| {
        if let Some(p) = o.get_mut(i) {
            *p = v as u8
        }
    };
    match (hs, vs) {
        (1, 1) => (0..w).for_each(|i| put(i, n(i))),
        (1, 2) => (0..w).for_each(|i| put(i, (3 * n(i) + f(i) + 2) >> 2)),
        (2, 1) => {
            if w == 1 {
                put(0, n(0));
                put(1, n(0));
                return;
            }
            put(0, n(0));
            put(1, (n(0) * 3 + n(1) + 2) >> 2);
            for i in 1..w - 1 {
                put(i * 2, (3 * n(i) + 2 + n(i - 1)) >> 2);
                put(i * 2 + 1, (3 * n(i) + 2 + n(i + 1)) >> 2);
            }
            put(w * 2 - 2, (n(w - 2) * 3 + n(w - 1) + 2) >> 2);
            put(w * 2 - 1, n(w - 1));
        }
        (2, 2) => {
            let mut t = 3 * n(0) + f(0);
            put(0, (t + 2) >> 2);
            if w == 1 {
                put(1, (t + 2) >> 2);
                return;
            }
            for i in 1..w {
                let was = t;
                t = 3 * n(i) + f(i);
                put(i * 2 - 1, (3 * was + t + 8) >> 4);
                put(i * 2, (3 * t + was + 8) >> 4);
            }
            put(w * 2 - 1, (t + 2) >> 2);
        }
        _ => (0..w).for_each(|i| (0..hs).for_each(|k| put(i * hs + k, n(i)))),
    }
}
/// From 64 cosines to 8 by 8 pixels.
fn cosines(d: &[i32; 64], o: &mut [u8], wide: usize) {
    const fn f(v: f32) -> i32 {
        (v * 4096. + 0.5) as i32
    }
    let one = |s: [i32; 8]| -> [i32; 8] {
        let p1 = (s[2] + s[6]) * f(0.5411961);
        let (t2, t3) = (p1 + s[6] * f(-1.847759065), p1 + s[2] * f(0.765366865));
        let (t0, t1) = ((s[0] + s[4]) * 4096, (s[0] - s[4]) * 4096);
        let x = [t0 + t3, t1 + t2, t1 - t2, t0 - t3];
        let (t0, t1, t2, t3) = (s[7], s[5], s[3], s[1]);
        let (p3, p4, p1, p2) = (t0 + t2, t1 + t3, t0 + t3, t1 + t2);
        let p5 = (p3 + p4) * f(1.175875602);
        let (p1, p2, p3, p4) = (p5 + p1 * f(-0.899976223), p5 + p2 * f(-2.562915447), p3 * f(-1.961570560), p4 * f(-0.390180644));
        let t = [t3 * f(1.501321110) + p1 + p4, t2 * f(3.072711026) + p2 + p3, t1 * f(2.053119869) + p2 + p4, t0 * f(0.298631336) + p1 + p3];
        [x[0], x[1], x[2], x[3], t[0], t[1], t[2], t[3]]
    };
    let mut v = [0; 64];
    for i in 0..8 {
        let r = one(std::array::from_fn(|k| d[i + k * 8]));
        for k in 0..4 {
            v[i + k * 8] = (r[k] + 512 + r[4 + k]) >> 10;
            v[i + (7 - k) * 8] = (r[k] + 512 - r[4 + k]) >> 10;
        }
    }
    for y in 0..8 {
        let r = one(std::array::from_fn(|k| v[y * 8 + k]));
        let up = 65536 + (128 << 17);
        for k in 0..4 {
            o[y * wide + k] = ((r[k] + up + r[4 + k]) >> 17).clamp(0, 255) as u8;
            o[y * wide + 7 - k] = ((r[k] + up - r[4 + k]) >> 17).clamp(0, 255) as u8;
        }
    }
}

// ---- as the engine asks for them
/// Red, green, blue and opacity of a picture in memory, NULL when it cannot be read.
pub fn load(b: &Buf, w: &Arr<i32>, h: &Arr<i32>, parts: &Arr<i32>) -> Buf {
    match read(b.bytes()) {
        Ok(p) => {
            w.set(0, p.w as i32);
            h.set(0, p.h as i32);
            parts.set(0, 4);
            Buf::of_bytes(&p.px)
        }
        Err(_) => Buf::default(),
    }
}
/// Only its size.
pub fn info(b: &Buf, w: &Arr<i32>, h: &Arr<i32>, parts: &Arr<i32>) -> bool {
    match size(b.bytes()) {
        Some((x, y)) => {
            w.set(0, x as i32);
            h.set(0, y as i32);
            parts.set(0, 4);
            true
        }
        None => false,
    }
}

/// Pictures of greys only are stored with evenly growing light; this is how bright that looks.
pub fn grey(v: u8) -> i32 {
    const LOOKS: [u8; 256] = [0, 13, 22, 28, 34, 38, 42, 46, 50, 53, 56, 59, 61, 64, 66, 69, 71, 73, 75, 77, 79, 81, 83, 85, 86, 88, 90, 92, 93, 95, 96, 98, 99, 101, 102, 104, 105, 106, 108, 109, 110, 112, 113, 114, 115, 117, 118, 119, 120, 121, 122, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 148, 149, 150, 151, 152, 153, 154, 155, 155, 156, 157, 158, 159, 159, 160, 161, 162, 163, 163, 164, 165, 166, 167, 167, 168, 169, 170, 170, 171, 172, 173, 173, 174, 175, 175, 176, 177, 178, 178, 179, 180, 180, 181, 182, 182, 183, 184, 185, 185, 186, 187, 187, 188, 189, 189, 190, 190, 191, 192, 192, 193, 194, 194, 195, 196, 196, 197, 197, 198, 199, 199, 200, 200, 201, 202, 202, 203, 203, 204, 205, 205, 206, 206, 207, 208, 208, 209, 209, 210, 210, 211, 212, 212, 213, 213, 214, 214, 215, 215, 216, 216, 217, 218, 218, 219, 219, 220, 220, 221, 221, 222, 222, 223, 223, 224, 224, 225, 226, 226, 227, 227, 228, 228, 229, 229, 230, 230, 231, 231, 232, 232, 233, 233, 234, 234, 235, 235, 236, 236, 237, 237, 238, 238, 238, 239, 239, 240, 240, 241, 241, 242, 242, 243, 243, 244, 244, 245, 245, 246, 246, 246, 247, 247, 248, 248, 249, 249, 250, 250, 251, 251, 251, 252, 252, 253, 253, 254, 254, 255, 255];
    LOOKS[v as usize] as i32
}
