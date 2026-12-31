#[allow(unused_imports)]
use crate::prelude::*;

/// Small sound files, about a fifth of plain samples, quick to unpack: the open "Quite OK Audio" method (qoaformat.org) in our own words.
/// A file is a list of frames of 5120 samples per channel; every frame can be unpacked on its own, so music is read piece by piece.
#[derive(Default)]
#[repr(C)]
pub struct Qoa {
    pub d: Fin<Arr<i8>>,
    pub channels: Fin<i32>,
    pub rate: Fin<i32>,
    pub samples: Fin<i32>,
}
impl rt::Obj for Qoa {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 68, name: "engine.audio.Qoa", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.d, to); }
}
/// What all of `Qoa` share.
#[derive(Default)]
pub struct QoaStatics {
    pub SCALE: Fin<Arr<i32>>,
    pub DQ: Fin<Arr<Arr<i32>>>,
    pub Q: Fin<Arr<i32>>,
}
static QOA_STATICS: rt::shared::Statics<QoaStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Qoa {
    pub const SLICE: i32 = 20;
    pub const SLICES: i32 = 256;
    pub const FRAME: i32 = Qoa::SLICE * Qoa::SLICES;
    #[inline]
    pub fn st() -> &'static QoaStatics { QOA_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static QoaStatics) {
        Fin::init(&st.SCALE, arr![1, 7, 21, 45, 84, 138, 211, 304, 421, 562, 731, 928, 1157, 1419, 1715, 2048]);
        Fin::init(&st.DQ, grid![i32; 16, 8]);
        {
            let q: Arr<f64> = arr![0.75, -0.75, 2.5, -2.5, 4.5, -4.5, 7., -7.];
            for s in 0..16 {
                for i in 0..8 {
                    let v: f64 = Qoa::st().SCALE[s] as f64 * q[i];
                    Qoa::st().DQ[s].set(i, (if v < 0. { (v - 0.5).ceil() } else { (v + 0.5).floor() }) as i32);
                }
            }
        }
        Fin::init(&st.Q, arr![7, 7, 7, 5, 5, 3, 3, 1, 0, 0, 2, 2, 4, 4, 6, 6, 6]);
    }
    pub fn new(d: &Arr<i8>) -> Ref<Qoa> {
        let it = Ref::<Qoa>::alloc(); it.construct(d); it
    }
    pub fn construct(&self, d: &Arr<i8>) {
        Fin::init(&self.d, d.clone());
        if d.len() < 16 || d[0] as i32 != 'q' as u16 as i32 || d[1] as i32 != 'o' as u16 as i32 || d[2] as i32 != 'a' as u16 as i32
            || d[3] as i32 != 'f' as u16 as i32 { Ex::text(ExKind::Io, &s!("not a sound file of this kind")).throw(); }
        let b: Buf = Buf::of(d);
        Fin::init(&self.samples, b.get_int_at(4));
        let h: i32 = b.get_int_at(8);
        Fin::init(&self.channels, (h as u32 >> 24) as i32);
        Fin::init(&self.rate, h & 0xffffff);
        if self.channels.get() < 1 || self.channels.get() > 2 || self.samples.get() <= 0 { Ex::text(ExKind::Io, &s!("damaged sound file")).throw(); }
    }
    /// Opens a packed sound; nothing is unpacked yet.
    pub fn open(file: &Arr<i8>) -> Ref<Qoa> { Qoa::new(file) }
    pub fn frames(&self) -> i32 { (self.samples.get() + Qoa::FRAME - 1) / Qoa::FRAME }
    /// Bytes of a full frame.
    pub fn size(&self) -> i32 { 8 + self.channels.get() * 16 + Qoa::SLICES * 8 * self.channels.get() }
    /// Unpacks one frame, channels in turn, and returns how many samples per channel it held.
    pub fn frame(&self, n: i32, out: &Arr<i16>, at: i32) -> i32 {
        let b: Buf = Buf::of(&self.d);
        let mut p: i32 = 8 + n * self.size();
        let len: i32 = min(Qoa::FRAME, self.samples.get() - n * Qoa::FRAME);
        if len <= 0 || p + 8 > self.d.len() { return 0; }
        p += 8;
        let h: Arr<Arr<i32>> = grid![i32; self.channels.get(), 4];
        let w: Arr<Arr<i32>> = grid![i32; self.channels.get(), 4];
        for c in 0..self.channels.get() {
            for i in 0..4 {
                h[c].clone().set(i, b.get_short_at(p) as i32);
                p += 2;
            }
            for i in 0..4 {
                w[c].clone().set(i, b.get_short_at(p) as i32);
                p += 2;
            }
        }
        {
            let mut s: i32 = 0;
            while s < len {
                for c in 0..self.channels.get() {
                    let v: i64 = b.get_long_at(p);
                    p += 8;
                    let dq: Arr<i32> = Qoa::st().DQ[(v as u64 >> 60) as i64 as i32].clone();
                    let hh: Arr<i32> = h[c].clone();
                    let ww: Arr<i32> = w[c].clone();
                    let e: i32 = min(Qoa::SLICE, len - s);
                    for i in 0..e {
                        let pr: i32 = hh[0] * ww[0] + hh[1] * ww[1] + hh[2] * ww[2] + hh[3] * ww[3] >> 13;
                        let r: i32 = dq[(v as u64 >> 57 - 3 * i) as i64 as i32 & 7];
                        let x: i32 = Qoa::clamp(pr + r);
                        out.set(at + (s + i) * self.channels.get() + c, x as i16);
                        Qoa::learn(&hh, &ww, x, r);
                    }
                }
                s += Qoa::SLICE;
            }
        }
        len
    }
    pub fn all(&self) -> Arr<i16> {
        let o: Arr<i16> = Arr::<i16>::new(self.samples.get() * self.channels.get());
        {
            let mut i: i32 = 0;
            let n: i32 = self.frames();
            while i < n {
                self.frame(i, &o, i * Qoa::FRAME * self.channels.get());
                i += 1;
            }
        }
        o
    }
    pub fn clamp(v: i32) -> i32 { if v < -32768 { -32768 } else { min(v, 32767) } }
    pub fn learn(h: &Arr<i32>, w: &Arr<i32>, x: i32, r: i32) {
        let d: i32 = r >> 4;
        for i in 0..4 { w.add(i, if h[i] < 0 { -d } else { d }); }
        h.set(0, h[1]);
        h.set(1, h[2]);
        h.set(2, h[3]);
        h.set(3, x);
    }
    /// Packs samples, channels in turn.
    pub fn pack(s: &Arr<i16>, channels: i32, rate: i32) -> Arr<i8> {
        let n: i32 = s.len() / channels;
        let fr: i32 = (n + Qoa::FRAME - 1) / Qoa::FRAME;
        let mut size: i32 = 8;
        for f in 0..fr {
            let len: i32 = min(Qoa::FRAME, n - f * Qoa::FRAME);
            size += 8 + 16 * channels + (len + Qoa::SLICE - 1) / Qoa::SLICE * 8 * channels;
        }
        let b: Buf = Buf::new_big(size);
        b.put('q' as u16 as i8).put('o' as u16 as i8).put('a' as u16 as i8).put('f' as u16 as i8).put_int(n);
        let h: Arr<Arr<i32>> = grid![i32; channels, 4];
        let w: Arr<Arr<i32>> = grid![i32; channels, 4];
        let last: Arr<i32> = Arr::<i32>::new(channels);
        for c in 0..channels {
            w[c].set(2, -(1_i32 << 13));
            w[c].set(3, 1_i32 << 14);
        }
        for f in 0..fr {
            let from: i32 = f * Qoa::FRAME;
            let len: i32 = min(Qoa::FRAME, n - from);
            b.put_int(channels << 24 | rate).put_short(len as i16).put_short((8 + 16 * channels + (len + Qoa::SLICE - 1) / Qoa::SLICE * 8 * channels) as i16);
            for c in 0..channels {
                for i in 0..4 { b.put_short(h[c][i] as i16); }
                for i in 0..4 {
                    w[c].set(i, w[c][i] as i16 as i32);
                    b.put_short(w[c][i] as i16);
                }
            }
            {
                let mut o: i32 = 0;
                while o < len {
                    for c in 0..channels {
                        let e: i32 = min(Qoa::SLICE, len - o);
                        let mut best: i64 = i64::MAX;
                        let mut word: i64 = 0;
                        let mut bh: Arr<i32> = Arr::NULL;
                        let mut bw: Arr<i32> = Arr::NULL;
                        let mut bs: i32 = 0;
                        for t in 0..16 {
                            let sf: i32 = (t + last[c]) % 16;
                            let hh: Arr<i32> = h[c].copy();
                            let ww: Arr<i32> = w[c].copy();
                            let dq: Arr<i32> = Qoa::st().DQ[sf].clone();
                            let mut err: i64 = 0;
                            let mut v: i64 = sf as i64;
                            let mut i: i32 = 0;
                            {
                                while i < e {
                                    let x: i32 = s[(from + o + i) * channels + c] as i32;
                                    let pr: i32 = hh[0] * ww[0] + hh[1] * ww[1] + hh[2] * ww[2] + hh[3] * ww[3] >> 13;
                                    let res: i32 = x - pr;
                                    let k: f64 = res as f64 / Qoa::st().SCALE[sf] as f64;
                                    let q: i32 = Qoa::st().Q[max(-8, min(8, round(k))) as i32 + 8];
                                    let r: i32 = dq[q];
                                    let y: i32 = Qoa::clamp(pr + r);
                                    let d: i64 = (x - y) as i64;
                                    let mut wp: i64 = ww[0] as i64 * ww[0] as i64 + ww[1] as i64 * ww[1] as i64 + ww[2] as i64 * ww[2] as i64
                                        + ww[3] as i64 * ww[3] as i64;
                                    wp = (wp >> 18) - 0x8ff as i64;
                                    if wp < 0 { wp = 0; }
                                    err += d * d + wp * wp;
                                    if err > best { break; }
                                    Qoa::learn(&hh, &ww, y, r);
                                    v = v << 3 | q as i64;
                                    i += 1;
                                }
                            }
                            if i < e { continue; }
                            best = err;
                            word = v << (Qoa::SLICE - e) * 3;
                            bh = hh.clone();
                            bw = ww.clone();
                            bs = sf;
                        }
                        b.put_long(word);
                        h.set(c, bh.clone());
                        w.set(c, bw.clone());
                        last.set(c, bs);
                    }
                    o += Qoa::SLICE;
                }
            }
        }
        b.array()
    }
}

