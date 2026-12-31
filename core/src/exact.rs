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

const S: [f64; 6] = [-0.16666666666666632, 0.00833333333332249, -0.0001984126982985795, 2.7557313707070068e-06, -2.5050760253406863e-08, 1.58969099521155e-10];
const C: [f64; 6] = [0.0416666666666666, -0.001388888888887411, 2.480158728947673e-05, -2.7557314351390663e-07, 2.087572321298175e-09, -1.1359647557788195e-11];
/// The high words of the multiples of a quarter turn, near which the quick reduction is not good enough.
const TURNS: [i32; 32] = [0x3FF921FB, 0x400921FB, 0x4012D97C, 0x401921FB, 0x401F6A7A, 0x4022D97C, 0x4025FDBB, 0x402921FB, 0x402C463A, 0x402F6A7A, 0x4031475C, 0x4032D97C, 0x40346B9C, 0x4035FDBB, 0x40378FDB, 0x403921FB, 0x403AB41B, 0x403C463A, 0x403DD85A, 0x403F6A7A, 0x40407E4C, 0x4041475C, 0x4042106C, 0x4042D97C, 0x4043A28C, 0x40446B9C, 0x404534AC, 0x4045FDBB, 0x4046C6CB, 0x40478FDB, 0x404858EB, 0x404921FB];

fn sine(x: f64, y: f64, whole: bool) -> f64 {
    if high(x) & 0x7fff_ffff < 0x3e40_0000 {
        return x;
    }
    let z = x * x;
    let v = z * x;
    let r = S[1] + z * (S[2] + z * (S[3] + z * (S[4] + z * S[5])));
    if whole { x + v * (S[0] + z * r) } else { x - ((z * (0.5 * y - v * r) - y) - v * S[0]) }
}

fn cosine(x: f64, y: f64) -> f64 {
    let size = high(x) & 0x7fff_ffff;
    if size < 0x3e40_0000 {
        return 1.;
    }
    let z = x * x;
    let r = z * (C[0] + z * (C[1] + z * (C[2] + z * (C[3] + z * (C[4] + z * C[5])))));
    if size < 0x3fd3_3333 {
        return 1. - (0.5 * z - (z * r - x * y));
    }
    let q = if size > 0x3fe9_0000 { 0.28125 } else { only_high(size - 0x0020_0000) };
    let hz = 0.5 * z - q;
    let a = 1. - q;
    a - (hz - (z * r - x * y))
}

/// 2 / pi in pieces of 24 bits.
const OVER_PI: [i32; 18] = [0xA2F983, 0x6E4E44, 0x1529FC, 0x2757D1, 0xF534DD, 0xC0DB62, 0x95993C, 0x439041, 0xFE5163, 0xABDEBB, 0xC561B7, 0x246E3A, 0x424DD2, 0xE00649, 0x2EEA09, 0xD1921C, 0xFE1DEB, 0x1CB129];
/// Half a turn's half in pieces.
const PIECES: [f64; 5] = [1.570796251296997, 7.549789415861596e-08, 5.390302529957765e-15, 3.282003415807913e-22, 1.270655753080676e-29];

/// The same for angles beyond 820 thousand, which the seeds of towns are: only what survives a whole number of turns is worked out.
fn many(x: f64) -> (i32, f64, f64) {
    const UP: f64 = 16777216.;
    let two = |e: i32| f64::from_bits(((1023 + e) as u64) << 52);
    let e0 = (high(x) >> 20) - 1046;
    assert!(e0 < 40, "an angle beyond anything in a world");
    let mut z = x * two(-e0);
    let mut parts = [0f64; 3];
    for p in &mut parts[..2] {
        *p = z.trunc();
        z = (z - *p) * UP;
    }
    parts[2] = z;
    let last = parts.iter().rposition(|p| *p != 0.).unwrap();
    let first = ((e0 - 3) / 24).max(0);
    let mut q0 = e0 - 24 * (first + 1);
    let over = |i: i32| if i < 0 { 0. } else { OVER_PI[i as usize] as f64 };
    // digit i of the product
    let digit = |i: usize| (0..=last).fold(0., |a, j| a + parts[j] * over(first + i as i32 - j as i32));
    let mut q: Vec<f64> = (0..5).map(digit).collect();
    let mut iq = [0i32; 20];
    let (mut n, mut half, mut jz);
    loop {
        jz = q.len() - 1;
        z = q[jz];
        for (i, j) in (1..=jz).rev().enumerate() {
            let fw = (z * (1. / UP)).trunc();
            iq[i] = (z - UP * fw) as i32;
            z = q[j - 1] + fw;
        }
        z *= two(q0);
        z -= 8. * (z * 0.125).floor();
        n = z as i32;
        z -= n as f64;
        half = 0;
        if q0 > 0 {
            let i = iq[jz - 1] >> (24 - q0);
            n += i;
            iq[jz - 1] -= i << (24 - q0);
            half = iq[jz - 1] >> (23 - q0);
        } else if q0 == 0 {
            half = iq[jz - 1] >> 23;
        } else if z >= 0.5 {
            half = 2;
        }
        if half > 0 {
            n += 1;
            let mut carry = false;
            for d in &mut iq[..jz] {
                if carry {
                    *d = 0xff_ffff - *d;
                } else if *d != 0 {
                    carry = true;
                    *d = 0x100_0000 - *d;
                }
            }
            match q0 {
                1 => iq[jz - 1] &= 0x7f_ffff,
                2 => iq[jz - 1] &= 0x3f_ffff,
                _ => {}
            }
            if half == 2 {
                z = 1. - z;
                if carry {
                    z -= two(q0);
                }
            }
        }
        if z != 0. || iq[4..jz].iter().any(|d| *d != 0) {
            break;
        }
        // everything has cancelled out: more digits
        let more = 1 + iq[..4].iter().rev().take_while(|d| **d == 0).count();
        for i in jz + 1..=jz + more {
            q.push(digit(i));
        }
    }
    if z == 0. {
        jz -= 1;
        q0 -= 24;
        while iq[jz] == 0 {
            jz -= 1;
            q0 -= 24;
        }
    } else {
        z *= two(-q0);
        if z >= UP {
            let fw = (z * (1. / UP)).trunc();
            iq[jz] = (z - UP * fw) as i32;
            jz += 1;
            q0 += 24;
            iq[jz] = fw as i32;
        } else {
            iq[jz] = z as i32;
        }
    }
    let mut digits = [0f64; 20];
    let mut fw = two(q0);
    for i in (0..=jz).rev() {
        digits[i] = fw * iq[i] as f64;
        fw *= 1. / UP;
    }
    let sums: Vec<f64> = (0..=jz).rev().map(|i| (0..=(jz - i).min(4)).fold(0., |a, k| a + PIECES[k] * digits[i + k])).collect();
    let y = sums.iter().rev().fold(0., |a, v| a + v);
    let rest = sums[1..].iter().fold(sums[0] - y, |a, v| a + v);
    if half == 0 { (n & 7, y, rest) } else { (n & 7, -y, -rest) }
}

/// Takes quarter turns off an angle: how many, and what is left in two parts.
fn quarter(x: f64) -> (i32, f64, f64) {
    const INV: f64 = 0.6366197723675814;
    const P: [[f64; 2]; 3] = [[1.5707963267341256, 6.077100506506192e-11], [6.077100506303966e-11, 2.0222662487959506e-21], [2.0222662487111665e-21, 8.4784276603689e-32]];
    let size = high(x) & 0x7fff_ffff;
    if size > 0x4139_21fb {
        let (n, y, rest) = many(x.abs());
        return if high(x) < 0 { (-n, -y, -rest) } else { (n, y, rest) };
    }
    if size < 0x4002_d97c {
        let sign = if high(x) > 0 { 1. } else { -1. };
        let mut z = x.abs() - P[0][0];
        let k = if size != 0x3ff9_21fb { 0 } else { 1 };
        if k == 1 {
            z -= P[1][0];
        }
        let y = z - P[k][1];
        return (sign as i32, sign * y, sign * ((z - y) - P[k][1]));
    }
    let t = x.abs();
    let n = (t * INV + 0.5) as i32;
    let f = n as f64;
    let mut r = t - f * P[0][0];
    let mut w = f * P[0][1];
    let mut y = r - w;
    if !(n < 32 && size != TURNS[n as usize - 1]) {
        let lost = |y: f64| (size >> 20) - ((high(y) >> 20) & 0x7ff);
        if lost(y) > 16 {
            let t = r;
            w = f * P[1][0];
            r = t - w;
            w = f * P[1][1] - ((t - r) - w);
            y = r - w;
            if lost(y) > 49 {
                let t = r;
                w = f * P[2][0];
                r = t - w;
                w = f * P[2][1] - ((t - r) - w);
                y = r - w;
            }
        }
    }
    let rest = (r - y) - w;
    if high(x) < 0 { (-n, -y, -rest) } else { (n, y, rest) }
}

/// StrictMath.sin.
pub fn sin(x: f64) -> f64 {
    if high(x) & 0x7fff_ffff <= 0x3fe9_21fb {
        return sine(x, 0., true);
    }
    let (n, a, b) = quarter(x);
    match n & 3 {
        0 => sine(a, b, false),
        1 => cosine(a, b),
        2 => -sine(a, b, false),
        _ => -cosine(a, b),
    }
}

/// StrictMath.cos.
pub fn cos(x: f64) -> f64 {
    if high(x) & 0x7fff_ffff <= 0x3fe9_21fb {
        return cosine(x, 0.);
    }
    let (n, a, b) = quarter(x);
    match n & 3 {
        0 => cosine(a, b),
        1 => -sine(a, b, false),
        2 => -cosine(a, b),
        _ => sine(a, b, false),
    }
}

/// StrictMath.atan.
pub fn atan(x: f64) -> f64 {
    const HI: [f64; 4] = [0.4636476090008061, 0.7853981633974483, 0.982793723247329, 1.5707963267948966];
    const LO: [f64; 4] = [2.2698777452961687e-17, 3.061616997868383e-17, 1.3903311031230998e-17, 6.123233995736766e-17];
    const T: [f64; 11] = [0.3333333333333293, -0.19999999999876483, 0.14285714272503466, -0.11111110405462356, 0.09090887133436507, -0.0769187620504483, 0.06661073137387531, -0.058335701337905735, 0.049768779946159324, -0.036531572744216916, 0.016285820115365782];
    let below = high(x) < 0;
    let size = high(x) & 0x7fff_ffff;
    if size >= 0x4410_0000 {
        return if x.is_nan() { x } else if below { -HI[3] - LO[3] } else { HI[3] + LO[3] };
    }
    let (id, x) = if size < 0x3fdc_0000 {
        if size < 0x3e20_0000 {
            return x;
        }
        (4, x)
    } else {
        let x = x.abs();
        if size < 0x3fe6_0000 {
            (0, (2. * x - 1.) / (2. + x))
        } else if size < 0x3ff3_0000 {
            (1, (x - 1.) / (x + 1.))
        } else if size < 0x4003_8000 {
            (2, (x - 1.5) / (1. + 1.5 * x))
        } else {
            (3, -1. / x)
        }
    };
    let z = x * x;
    let w = z * z;
    let a = z * (T[0] + w * (T[2] + w * (T[4] + w * (T[6] + w * (T[8] + w * T[10])))));
    let b = w * (T[1] + w * (T[3] + w * (T[5] + w * (T[7] + w * T[9]))));
    if id == 4 {
        return x - x * (a + b);
    }
    let z = HI[id] - ((x * (a + b) - LO[id]) - x);
    if below { -z } else { z }
}

/// StrictMath.asin for numbers between -1 and 1, without both ends.
pub fn asin(x: f64) -> f64 {
    const P: [f64; 6] = [1.66666666666666657415e-01, -3.25565818622400915405e-01, 2.01212532134862925881e-01, -4.00555345006794114027e-02, 7.91534994289814532176e-04, 3.47933107596021167570e-05];
    const Q: [f64; 4] = [-2.40339491173441421878e+00, 2.02094576023350569471e+00, -6.88283971605453293030e-01, 7.70381505559019352791e-02];
    const HALF: f64 = 1.57079632679489655800e+00;
    const HALF_LOW: f64 = 6.12323399573676603587e-17;
    const QUARTER: f64 = 7.85398163397448278999e-01;
    assert!(x.abs() < 1.);
    let part = |t: f64| t * (P[0] + t * (P[1] + t * (P[2] + t * (P[3] + t * (P[4] + t * P[5]))))) / (1. + t * (Q[0] + t * (Q[1] + t * (Q[2] + t * Q[3]))));
    let size = high(x) & 0x7fff_ffff;
    if size < 0x3e40_0000 {
        return x;
    }
    if size < 0x3fe0_0000 {
        return x + x * part(x * x);
    }
    let t = (1. - x.abs()) * 0.5;
    let r = part(t);
    let s = t.sqrt();
    let a = if size >= 0x3fef_3333 {
        HALF - (2. * (s + s * r) - HALF_LOW)
    } else {
        let w = only_high(high(s));
        let c = (t - w * w) / (s + w);
        let p = 2. * s * r - (HALF_LOW - 2. * c);
        QUARTER - (p - (QUARTER - 2. * w))
    };
    if x > 0. { a } else { -a }
}

/// Math.atan2 for finite numbers.
pub fn atan2(y: f64, x: f64) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI};
    const LO: f64 = 1.2246467991473532e-16;
    if x == 1. {
        return atan(y);
    }
    let left = x.is_sign_negative();
    if y == 0. {
        return if !left { y } else if y.is_sign_negative() { -PI } else { PI };
    }
    if x == 0. {
        return if y < 0. { -FRAC_PI_2 } else { FRAC_PI_2 };
    }
    let k = ((high(y) & 0x7fff_ffff) - (high(x) & 0x7fff_ffff)) >> 20;
    let z = if k > 60 {
        FRAC_PI_2 + 0.5 * LO
    } else if left && k < -60 {
        0.
    } else {
        atan((y / x).abs())
    };
    match (left, y < 0.) {
        (false, false) => z,
        (false, true) => -z,
        (true, false) => PI - (z - LO),
        (true, true) => (z - LO) - PI,
    }
}

fn no_low(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & 0xffff_ffff_0000_0000)
}

/// StrictMath.pow for numbers that are not negative and results of ordinary size.
pub fn pow(x: f64, y: f64) -> f64 {
    const L: [f64; 6] = [0.5999999999999946, 0.4285714285785502, 0.33333332981837743, 0.272728123808534, 0.23066074577556175, 0.20697501780033842];
    const CP: [f64; 3] = [0.9617966939259756, 0.9617967009544373, -7.028461650952758e-09];
    const DP: [[f64; 2]; 2] = [[0., 0.], [0.5849624872207642, 1.350039202129749e-08]];
    const LG2: [f64; 3] = [0.6931471805599453, 0.6931471824645996, -1.904654299957768e-09];
    if y == 0. {
        return 1.;
    }
    if y == 1. || x == 1. {
        return x;
    }
    if y == 2. {
        return x * x;
    }
    if y == 0.5 {
        return x.sqrt();
    }
    assert!(x >= 0. && x < f64::INFINITY && y.abs() < 1e6, "no ordinary power");
    if x == 0. {
        return if y < 0. { f64::INFINITY } else { 0. };
    }
    assert!(high(x) >= 0x0010_0000, "no ordinary power");
    let mut n = (high(x) >> 20) - 0x3ff;
    let j = high(x) & 0x000f_ffff;
    let mut ix = j | 0x3ff0_0000;
    let k = if j <= 0x3988e {
        0
    } else if j < 0xbb67a {
        1
    } else {
        n += 1;
        ix -= 0x0010_0000;
        0
    };
    let a = f64::from_bits((x.to_bits() & 0xffff_ffff) | ((ix as u32 as u64) << 32));
    let bp = [1., 1.5][k];
    let u = a - bp;
    let v = 1. / (a + bp);
    let ss = u * v;
    let s_h = no_low(ss);
    let t_h = only_high(((ix >> 1) | 0x2000_0000) + 0x0008_0000 + ((k as i32) << 18));
    let t_l = a - (t_h - bp);
    let s_l = v * ((u - s_h * t_h) - s_h * t_l);
    let s2 = ss * ss;
    let mut r = s2 * s2 * (L[0] + s2 * (L[1] + s2 * (L[2] + s2 * (L[3] + s2 * (L[4] + s2 * L[5])))));
    r += s_l * (s_h + ss);
    let s2 = s_h * s_h;
    let t_h = no_low(3. + s2 + r);
    let t_l = r - ((t_h - 3.) - s2);
    let u = s_h * t_h;
    let v = s_l * t_h + t_l * ss;
    let p_h = no_low(u + v);
    let p_l = v - (p_h - u);
    let z_h = CP[1] * p_h;
    let z_l = CP[2] * p_h + p_l * CP[0] + DP[k][1];
    let t = n as f64;
    let t1 = no_low(((z_h + z_l) + DP[k][0]) + t);
    let t2 = z_l - (((t1 - t) - DP[k][0]) - z_h);

    let y1 = no_low(y);
    let p_l = (y - y1) * t1 + y * t2;
    let mut p_h = y1 * t1;
    let z = p_l + p_h;
    assert!(z.abs() < 1000., "no ordinary power");
    let j = high(z);
    let i = j & 0x7fff_ffff;
    let mut n = 0;
    if i > 0x3fe0_0000 {
        n = j.wrapping_add(0x0010_0000 >> ((i >> 20) - 0x3ff + 1));
        let k = ((n & 0x7fff_ffff) >> 20) - 0x3ff;
        let t = only_high(n & !(0x000f_ffff >> k));
        n = ((n & 0x000f_ffff) | 0x0010_0000) >> (20 - k);
        if j < 0 {
            n = -n;
        }
        p_h -= t;
    }
    let t = no_low(p_l + p_h);
    let u = t * LG2[1];
    let v = (p_l - (t - p_h)) * LG2[0] + t * LG2[2];
    let z = u + v;
    let w = v - (z - u);
    let t = z * z;
    let t1 = z - t * (P[0] + t * (P[1] + t * (P[2] + t * (P[3] + t * P[4]))));
    let r = (z * t1) / (t1 - 2.) - (w + z * w);
    let z = 1. - (r - z);
    f64::from_bits(z.to_bits().wrapping_add((n as i64 as u64) << 52))
}

/// StrictMath.log for ordinary numbers above zero.
pub fn ln(x: f64) -> f64 {
    const L: [f64; 7] = [6.666666666666735130e-01, 3.999999999940941908e-01, 2.857142874366239149e-01, 2.222219843214978396e-01, 1.818357216161805012e-01, 1.531383769920937332e-01, 1.479819860511658591e-01];
    let mut h = high(x);
    let mut k = (h >> 20) - 1023;
    h &= 0xf_ffff;
    let i = (h + 0x9_5f64) & 0x10_0000;
    let x = f64::from_bits(((h | (i ^ 0x3ff0_0000)) as u64) << 32 | x.to_bits() & 0xffff_ffff);
    k += i >> 20;
    let f = x - 1.;
    let dk = k as f64;
    if 0xf_ffff & (2 + h) < 3 {
        if f == 0. {
            return if k == 0 { 0. } else { dk * LN2_HI + dk * LN2_LO };
        }
        let r = f * f * (0.5 - 0.33333333333333333 * f);
        return if k == 0 { f - r } else { dk * LN2_HI - ((r - dk * LN2_LO) - f) };
    }
    let s = f / (2. + f);
    let z = s * s;
    let w = z * z;
    let t1 = w * (L[1] + w * (L[3] + w * L[5]));
    let t2 = z * (L[0] + w * (L[2] + w * (L[4] + w * L[6])));
    let r = t2 + t1;
    if (h - 0x6_147a) | (0x6_b851 - h) > 0 {
        let q = 0.5 * f * f;
        if k == 0 { f - (q - s * (q + r)) } else { dk * LN2_HI - ((q - (s * (q + r) + dk * LN2_LO)) - f) }
    } else if k == 0 {
        f - s * (f - r)
    } else {
        dk * LN2_HI - ((s * (f - r) - dk * LN2_LO) - f)
    }
}
