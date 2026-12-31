//! The same lines as tools/port/Truth.java, made by the runtime of the Rust game.
use rt::list::Heap;
use rt::text::{Say, Str, format, s};
use rt::text::Parted;
use rt::*;
thread_local!(static O: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) });
macro_rules! p { ($($v:expr),* $(,)?) => { O.with(|o| { let mut o = o.borrow_mut(); $( Say::say_to(&$v, &mut o); o.push(' '); )* o.push('\n'); }) }; }
fn arr(a: Arr<Str>) -> String {
    format!("[{}]", a.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", "))
}
fn main() {
    let r = Random::new(42);
    for i in 0..300 {
        p!(r.next_int(), r.next_int_below(1 + i * 7), r.next_long(), r.next_double(), r.next_float(), r.next_boolean(), r.next_gaussian(), r.next_int_below(64));
    }
    for _ in 0..4000 {
        let d = r.next_double() - 0.5;
        let d = d * TEN[r.next_int_below(24) as usize];
        let f = d as f32;
        p!(d, f, say!(s("%.0f %.1f %.2f %.3f %5.1f %+.1f %06.2f %,.1f"), d, d, d, d, d, d, d, d), say!(s("%.2f"), f));
        p!(round(d), round_f(f), rint(d), d.floor(), signum(d), d as i32, d as i64, d as i32 as i8, d as i32 as i16, (d as i32 as u16 as i32) >> 1);
    }
    for _ in 0..400 {
        let d = round(r.next_double() * 1000.) as f64 / 40.0;
        p!(d, say!(s("%.0f %.1f %.2f"), d, d, d));
    }
    let odd = [0., -0.0, 1., -1., 0.5, -0.5, 1.5, 2.5, 0.49999999999999994, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e-300, 1e300, 5e-324, f64::MAX, 4503599627370497.5, 1e7, 9999999., 1e-3, 9.999e-4, 100., 123456789012.0];
    for x in odd {
        p!(x, x as f32, x as i32, x as i64, round(x), round_f(x as f32), signum(x), x.hash(), (x as f32).hash());
        for y in odd {
            p!(max(x, y), min(x, y), compare(x, y), ieee_remainder(x, y), x % y, hypot(x, y));
        }
    }
    for _ in 0..500 {
        let x = r.next_int();
        let mut y = r.next_int_below(200) - 100;
        if y == 0 {
            y = 7
        }
        p!(floor_mod(x, y), floor_div(x, y), x.wrapping_div(y), x.wrapping_rem(y), x >> 3, ((x as u32) >> 5) as i32, x.wrapping_shl(y as u32), x.wrapping_shr(y as u32), bit_count(x), format(&s("%x"), &[x.part()]), highest_one_bit(x), trailing_zeros(x));
        let (u, v) = (r.next_gaussian() * 50., r.next_gaussian() * 9.);
        p!(ieee_remainder(u, v), u % v, hypot(u, v), hypot(u, v));
    }
    for k in 0..40 {
        let (m, t, l, n, q) = (Map::<i32, i32>::new(), Map::<Str, i32>::new(), Set::<i64>::new(), Map::<Str, i32>::linked(), Map::<Str, i32>::sorted());
        for i in 0..20 + k * 30 {
            let v = r.next_int_below(if k % 2 == 0 { 200 } else { 1 << 30 });
            let w = cat!("w", v % 311, "_x");
            m.put(v, i);
            t.put(w.clone(), i);
            l.add((v as i64) << 20 ^ i as i64);
            n.put(w.clone(), i);
            q.put(w, i);
            if r.next_int_below(4) == 0 {
                let w = cat!("w", v % 97, "_x");
                m.remove(&(v / 2));
                t.remove(&w);
                n.remove(&w);
                q.remove(&w);
            }
        }
        p!(m.keys());
        p!(m.values());
        p!(t.keys());
        p!(l);
        p!(n.keys());
        p!(q.keys());
        p!(Set::copy(&t.keys()));
        p!(m.copy().keys());
        let c = Set::new();
        c.add_all(&t.keys());
        p!(c);
        let z = m.keys();
        z.shuffle(&Random::new(k as i64));
        p!(z);
        z.sort(|a, b| compare_i(a % 10, b % 10));
        p!(z);
        p!(z.hash_code());
        let h: Heap<Arr<i32>> = Heap::by(|x: &Arr<i32>, y: &Arr<i32>| compare_i(x[0], y[0]));
        for i in 0..60 {
            h.add(arr![r.next_int_below(8), i]);
            if i % 3 == 2 {
                let q = h.poll();
                p!(q[0], q[1]);
            }
        }
        while !h.is_empty() {
            let q = h.poll();
            p!(q[0], q[1]);
        }
    }
    let words = ["Hollowpeak", "", "a,b,,c,,", " lead and  trail ", "Straße ünd Öl", "x=1;y=2", "Ab", "aB", "abc", "\u{1F600}smile"].map(s);
    for w in &words {
        p!(w.len(), w.hash_code(), w.to_upper_case(), w.to_lower_case(), cat!("<", w.trim(), ">"), w.index_of('a' as i32), w.last_index_of('a' as i32), w.index_of_str(&s("l")), w.is_blank());
        p!(arr(w.split(&s(","))));
        p!(arr(w.split_most(&s(" "), 2)));
        p!(arr(w.split(&s("\\s+"))));
        p!(arr(w.split(&s(""))));
        for q in &words {
            p!(w.compare_to(q).signum(), w.compare_to(q), w.contains(q), w.starts_with(q), w.equals_ignore_case(q));
        }
    }
    let h = [1.hash(), 2.5.hash(), s("x").hash(), true.hash()].into_iter().fold(1, key::mix);
    p!(arr![1.5, -0.0, 3e9].hash_code(), arr![4, -9, 77].hash_code(), arr![4i8, -9, 77].hash_code(), List::of([s("a"), s("b")]).hash_code(), h);
    use std::io::Write;
    O.with(|o| std::io::stdout().write_all(o.borrow().as_bytes()).unwrap());
}
/// Math.pow(10, n - 10)
const TEN: [f64; 24] = [1e-10, 1e-9, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1, 1., 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13];
