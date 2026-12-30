//! Functions that Java's StrictMath defines to the last bit, after Sun's freely distributable fdlibm. The ones of Rust's
//! standard library round differently now and then, and then land would not be the same with Java and with Rust.

fn high(x: f64) -> i32 {
    (x.to_bits() >> 32) as i32
}

fn only_high(h: i32) -> f64 {
    f64::from_bits((h as u32 as u64) << 32)
}

const LN2_HI: f64 = 6.93147180369123816490e-01;
const LN2_LO: f64 = 1.90821492927058770002e-10;
const INV_LN2: f64 = 1.44269504088896338700e+00;
const P: [f64; 5] = [1.66666666666666019037e-01, -2.77777777770155933842e-03, 6.61375632143793436117e-05, -1.65339022054652515390e-06, 4.13813679705723846039e-08];

/// StrictMath.exp for numbers from -700 to 700.
pub fn exp(x: f64) -> f64 {
    let size = high(x) & 0x7fff_ffff;
    let below = x < 0.;
    let (mut hi, mut lo, mut k) = (0., 0., 0);
    let mut r = x;
    if size > 0x3fd6_2e42 {
        if size < 0x3ff0_a2b2 {
            (hi, lo, k) = if below { (x + LN2_HI, -LN2_LO, -1) } else { (x - LN2_HI, LN2_LO, 1) };
        } else {
            k = (INV_LN2 * x + if below { -0.5 } else { 0.5 }) as i32;
            let t = k as f64;
            hi = x - t * LN2_HI;
            lo = t * LN2_LO;
        }
        r = hi - lo;
    } else if size < 0x3e30_0000 {
        return 1. + x;
    }
    let t = r * r;
    let c = r - t * (P[0] + t * (P[1] + t * (P[2] + t * (P[3] + t * P[4]))));
    if k == 0 {
        return 1. - ((r * c) / (c - 2.) - r);
    }
    let y = 1. - ((lo - (r * c) / (2. - c)) - hi);
    f64::from_bits(y.to_bits().wrapping_add((k as i64 as u64) << 52))
}

/// Math.hypot for lengths of ordinary size, which are all there are in a world. Others are left to the caller's fallback.
pub fn hypot(x: f64, y: f64) -> f64 {
    let (x, y) = (x.abs(), y.abs());
    let (a, b) = if y > x { (y, x) } else { (x, y) };
    let (ha, hb) = (high(a), high(b));
    if ha - hb > 0x3c0_0000 {
        return a + b;
    }
    if b == 0. {
        return a;
    }
    let w = a - b;
    if w > b {
        let t1 = only_high(ha);
        let t2 = a - t1;
        (t1 * t1 - (b * (-b) - t2 * (a + t1))).sqrt()
    } else {
        let a = a + a;
        let y1 = only_high(hb);
        let y2 = b - y1;
        let t1 = only_high(ha + 0x0010_0000);
        let t2 = a - t1;
        (t1 * y1 - (w * (-w) - (t1 * y2 + t2 * b))).sqrt()
    }
}
