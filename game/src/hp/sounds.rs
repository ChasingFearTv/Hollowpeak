#[allow(unused_imports)]
use crate::prelude::*;

/// Every sound and tune in the game, made in code when the game starts.
pub struct Sounds;
/// What all of `Sounds` share.
#[derive(Default)]
pub struct SoundsStatics {
    pub real: Var<Set<Str>>,
    pub LONG: Fin<Set<Str>>,
}
static SOUNDS_STATICS: rt::shared::Statics<SoundsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Sounds {
    #[inline]
    pub fn st() -> &'static SoundsStatics { SOUNDS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static SoundsStatics) {
        st.real.set(Set::new());
        Fin::init(&st.LONG, Set::of([s!("wind"), s!("birds"), s!("dawn"), s!("night"), s!("cave"), s!("dungeon"), s!("river"), s!("falls"), s!("sea"),
            s!("under")]));
    }
    pub fn s(j: &Ref<Jobs>, a: &Ref<Audio>, name: &Str, len: f64, peak: f64, f: &Fun<dyn Fn(&Ref<Synth>) -> Fun<dyn Fn(f64) -> f64>>) {
        if !Sounds::has(name) {
            j.submit(30, &{
                let a = a.clone();
                let name = name.clone();
                let f = f.clone();
                fun!(move || { a.define(&name, &Synth::render(len, peak, &(f)(&Synth::new(name.hash_code() as i64)))); })
            });
        }
    }
    /// A voice: a buzzing tone shaped by two throat filters.
    pub fn voice(hz: &Fun<dyn Fn(f64) -> f64>, f1: f64, f2: f64, env: &Fun<dyn Fn(f64) -> f64>) -> Fun<dyn Fn(f64) -> f64> {
        let src: Fun<dyn Fn(f64) -> f64> = Synth::tone(hz, 2);
        let a: Fun<dyn Fn(f64) -> f64> = Synth::band(&src, f1, 0.18);
        let b: Fun<dyn Fn(f64) -> f64> = Synth::band(&Synth::tone(hz, 2), f2, 0.22);
        {
            let a = a.clone();
            let b = b.clone();
            let env = env.clone();
            fun!(move |t: f64| ((a)(t) + (b)(t) * 0.6) * (env)(t))
        }
    }
    pub fn ring(base: f64, part: &Arr<f64>, fall: f64) -> Fun<dyn Fn(f64) -> f64> {
        let w: Arr<Fun<dyn Fn(f64) -> f64>> = Arr::<Fun<dyn Fn(f64) -> f64>>::new(part.len());
        for i in 0..w.len() { w.set(i, Synth::tone_2(base * part[i], 0)); }
        {
            let w = w.clone();
            fun!(move |t: f64| {
                let mut v: f64 = 0.;
                for i in 0..w.len() { v += (w[i].clone())(t) * Synth::fall(t, fall * (1. + i as f64 * 0.5)) / (1. + i as f64 * 0.6); }
                return v;
            })
        }
    }
    /// Is there a recording for this name (or for its woman's and man's voice)?
    pub fn has(n: &Str) -> bool { Sounds::st().real.peek().contains(n) || Sounds::st().real.peek().contains(&cat!(n, "_f")) }
    /// Loads the recordings in res/sounds (name.number.qoa, made by tools/snd; where they come from is written in CREDITS.txt). Long ones are read while they
    /// play. Whatever has no recording is drawn.
    pub fn load(j: &Ref<Jobs>, a: &Ref<Audio>) {
        let m: Map<Str, List<Path>> = Map::sorted();
        let dir: Path = Gpu::st().res.peek().resolve(&s!("sounds"));
        if Files::is_directory(&dir) {
            {
                let end = attempt(|| -> Flow<()> {
                    let f: List<Path> = Files::list(&dir);
                    let end = attempt(|| -> Flow<()> {
                        f.sorted().for_each(|p: &Path| {
                            let n: Str = p.get_file_name().to_str();
                            if n.ends_with(&s!(".qoa")) && !n.equals(&s!("tune_town.2.qoa")) {
                                m.compute_if_absent(n.substring_to(0, n.index_of('.' as u16 as i32)), |k: &Str| List::new()).add(p.clone());
                            }
                        });
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => {}
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Io) => { Log::info(&cat!("cannot read the sounds: ", e)); }
                    Err(e) => e.throw(),
                }
            }
        }
        for e in m.entries().iter() {
            let l: List<Path> = e.get_value();
            if Sounds::st().LONG.contains(&e.get_key()) || e.get_key().starts_with(&s!("tune_")) || e.get_key().starts_with(&s!("choir_")) {
                a.stream(&e.get_key(), &l.to_arr());
                continue;
            }
            j.submit(28, &{
                let l = l.clone();
                let a = a.clone();
                let e = e.clone();
                fun!(move || {
                    {
                        let end = attempt(|| -> Flow<()> {
                            let s: Arr<Arr<i16>> = Arr::<Arr<i16>>::new(l.size());
                            for i in 0..s.len() {
                                let q: Ref<Qoa> = Qoa::open(&Files::read_all_bytes(&l.get(i)));
                                s.set(i, q.all());
                                if q.channels.get() == 2 {
                                    let o: Arr<i16> = Arr::<i16>::new(s[i].len() / 2);
                                    for k in 0..o.len() { o.set(k, ((s[i][k * 2] as i32 + s[i][k * 2 + 1] as i32) / 2) as i16); }
                                    s.set(i, o.clone());
                                }
                            }
                            a.define_2(&e.get_key(), &s);
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => {}
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(x) if x.is(Catch::Exception) => { Log::info(&cat!("cannot read the sound ", e.get_key(), ": ", x)); }
                            Err(e) => e.throw(),
                        }
                    }
                })
            });
        }
        Music::load(j, a, &m);
        Sounds::st().real.set(Set::copy(&m.keys()));
        Sounds::drawn(j, a);
        Log::info(&cat!(m.size(), " sounds from recordings"));
    }
    /// The drawn sounds: they stand in for a recording that is missing.
    pub fn drawn(j: &Ref<Jobs>, a: &Ref<Audio>) {
        // footsteps and landing
        Sounds::s(j, a, &s!("step_grass"), 0.16, 0.5, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 1500. - t * 5000.), 0.8, 1);
            let m: Fun<dyn Fn(f64) -> f64> = y.noise_3(3800., 0.9, 1);
            return {
                let n = n.clone();
                let m = m.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.02, 0.13) + (m)(t) * 0.4 * Synth::hump(t - 0.03, 0.02, 0.09))
            };
        }));
        Sounds::s(j, a, &s!("step_stone"), 0.12, 0.5, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(2100., 0.35, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone_2(150., 0);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 60.) + (b)(t) * Synth::fall(t, 45.) * 0.6)
            };
        }));
        Sounds::s(j, a, &s!("step_wood"), 0.14, 0.55, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(700., 0.3, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 190. - t * 300.), 0);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 50.) + (b)(t) * Synth::fall(t, 34.) * 0.9)
            };
        }));
        Sounds::s(j, a, &s!("step_sand"), 0.2, 0.4, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 2600. - t * 8000.), 1., 1);
            return {
                let n = n.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.04, 0.18))
            };
        }));
        Sounds::s(j, a, &s!("step_snow"), 0.2, 0.45, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(1100., 0.5, 1);
            return {
                let n = n.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.05, 0.18) * (0.6 + 0.4 * (t * 420.).sin()))
            };
        }));
        Sounds::s(j, a, &s!("land"), 0.3, 0.8, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(500., 0.7, 0);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 110. - t * 160.), 0);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 20.) + (b)(t) * Synth::fall(t, 16.))
            };
        }));
        Sounds::s(j, a, &s!("splash"), 0.8, 0.7, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 900. + 2200. * Synth::fall(t, 6.)), 0.7, 1);
            let m: Fun<dyn Fn(f64) -> f64> = y.noise_3(5000., 0.8, 1);
            return {
                let n = n.clone();
                let m = m.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.03, 0.7) + (m)(t) * 0.4 * Synth::hump(t - 0.08, 0.08, 0.6))
            };
        }));
        // blades and blows
        Sounds::s(j, a, &s!("swing"), 0.28, 0.5, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 600. + 2600. * Synth::hump(t, 0.12, 0.26)), 0.35, 1);
            return {
                let n = n.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.11, 0.26))
            };
        }));
        Sounds::s(j, a, &s!("bigswing"), 0.45, 0.7, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 260. + 1100. * Synth::hump(t, 0.2, 0.42)), 0.3, 1);
            return {
                let n = n.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.19, 0.43))
            };
        }));
        Sounds::s(j, a, &s!("hit"), 0.28, 0.9, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 1400. * Synth::fall(t, 12.) + 200.), 0.6, 0);
            let m: Fun<dyn Fn(f64) -> f64> = y.noise_3(4200., 0.5, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 160. - t * 300.), 0);
            return {
                let n = n.clone();
                let m = m.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 18.) + (m)(t) * Synth::fall(t, 45.) * 0.7 + (b)(t) * Synth::fall(t, 18.) * 0.8)
            };
        }));
        Sounds::s(j, a, &s!("smash"), 0.4, 0.95, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(420., 0.6, 0);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 120. * Synth::fall(t, 3.)), 0);
            let k: Fun<dyn Fn(f64) -> f64> = y.noise_3(1600., 0.4, 1);
            return {
                let n = n.clone();
                let b = b.clone();
                let k = k.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 12.) + (b)(t) * Synth::fall(t, 9.) + (k)(t) * Synth::fall(t, 50.) * 0.6)
            };
        }));
        Sounds::s(j, a, &s!("punch"), 0.2, 0.8, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(900., 0.6, 0);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 170. - t * 400.), 0);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 32.) + (b)(t) * Synth::fall(t, 24.))
            };
        }));
        Sounds::s(j, a, &s!("slice"), 0.4, 0.8, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 5200. - t * 9000.), 0.3, 1);
            let w: Fun<dyn Fn(f64) -> f64> = y.noise_3(700., 0.5, 0);
            return {
                let n = n.clone();
                let w = w.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 13.) + (w)(t) * Synth::hump(t - 0.06, 0.05, 0.25))
            };
        }));
        Sounds::s(j, a, &s!("clang"), 0.5, 0.8, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(740., &arr![1., 2.32, 3.87, 5.1, 6.8], 9.);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(5000., 0.5, 1);
            return {
                let r = r.clone();
                let n = n.clone();
                fun!(move |t: f64| (r)(t) + (n)(t) * Synth::fall(t, 60.))
            };
        }));
        Sounds::s(j, a, &s!("parry"), 0.9, 0.95, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(1180., &arr![1., 1.51, 2.76, 4.07, 5.4], 5.);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(6000., 0.5, 1);
            return {
                let r = r.clone();
                let n = n.clone();
                fun!(move |t: f64| (r)(t) + (n)(t) * Synth::fall(t, 45.))
            };
        }));
        Sounds::s(j, a, &s!("slowtime"), 0.9, 0.7, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 520. * Synth::fall(t, 1.8) + 60.), 0);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 3000. * Synth::fall(t, 3.) + 100.), 0.4, 1);
            return {
                let b = b.clone();
                let n = n.clone();
                fun!(move |t: f64| (b)(t) * Synth::hump(t, 0.05, 0.85) + (n)(t) * 0.5 * Synth::hump(t, 0.02, 0.6))
            };
        }));
        Sounds::s(j, a, &s!("cloth"), 0.35, 0.5, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 1800. + 900. * (t * 40.).sin()), 0.5, 1);
            return {
                let n = n.clone();
                fun!(move |t: f64| (n)(t) * (Synth::hump(t, 0.05, 0.16) + 0.7 * Synth::hump(t - 0.14, 0.05, 0.18)))
            };
        }));
        // magic
        Sounds::s(j, a, &s!("spell_bolt"), 0.45, 0.7, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 1500. * Synth::fall(t, 6.) + 300.), 1);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 5000. * Synth::fall(t, 5.) + 600.), 0.3, 1);
            return {
                let b = b.clone();
                let n = n.clone();
                fun!(move |t: f64| (b)(t) * Synth::hump(t, 0.02, 0.3) * 0.6 + (n)(t) * Synth::hump(t, 0.03, 0.4) * 0.7)
            };
        }));
        Sounds::s(j, a, &s!("spell_fire"), 0.8, 0.85, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 500. + 1700. * Synth::hump(t, 0.12, 0.5)), 0.5, 0);
            let m: Fun<dyn Fn(f64) -> f64> = y.noise_3(2600., 0.7, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 90. + 60. * Synth::fall(t, 4.)), 0);
            return {
                let n = n.clone();
                let m = m.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.10, 0.7) + (m)(t) * 0.35 * Synth::hump(t, 0.05, 0.6) * (0.6 + 0.4 * (t * 90.).sin())
                    + (b)(t) * 0.5 * Synth::hump(t, 0.06, 0.5))
            };
        }));
        Sounds::s(j, a, &s!("spell_soft"), 1.6, 0.6, &fun!(move |y: &Ref<Synth>| {
            let n: Arr<f64> = arr![659.3, 880., 1174.7, 1568.];
            let w: Arr<Fun<dyn Fn(f64) -> f64>> = Arr::<Fun<dyn Fn(f64) -> f64>>::new(4);
            for i in 0..4 { w.set(i, Sounds::ring(n[i], &arr![1., 2.01, 3.5], 3.)); }
            return {
                let w = w.clone();
                fun!(move |t: f64| {
                    let mut v: f64 = 0.;
                    for i in 0..4 {
                        if t > i as f64 * 0.07 { v += (w[i].clone())(t - i as f64 * 0.07) * 0.8; }
                    }
                    return v * min(1., t * 20.);
                })
            };
        }));
        Sounds::s(j, a, &s!("spell_frost"), 1.2, 0.8, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 7000. * Synth::fall(t, 1.5) + 800.), 0.2, 1);
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(2093., &arr![1., 1.41, 2.2, 3.1], 5.);
            let q: Fun<dyn Fn(f64) -> f64> = Sounds::ring(1567., &arr![1., 1.6, 2.7], 4.);
            return {
                let n = n.clone();
                let r = r.clone();
                let q = q.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.06, 1.) * 0.6 + (r)(t) * 0.5 + (if t > 0.09 { (q)(t - 0.09) * 0.5 } else { 0. }))
            };
        }));
        Sounds::s(j, a, &s!("spell_thunder"), 1.3, 0.95, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 6000. * Synth::fall(t, 14.) + 300.), 0.6, 0);
            let c: Fun<dyn Fn(f64) -> f64> = y.noise_3(5200., 0.8, 1);
            let l: Fun<dyn Fn(f64) -> f64> = y.noise_3(180., 0.7, 0);
            return {
                let c = c.clone();
                let n = n.clone();
                let l = l.clone();
                fun!(move |t: f64| (c)(t) * Synth::fall(t, 30.) + (n)(t) * Synth::fall(t, 6.) * (0.7 + 0.3 * (t * 220.).sin()) + (l)(t) * Synth::hump(t, 0.15,
                    1.2) * 0.9)
            };
        }));
        Sounds::s(j, a, &s!("spell_blink"), 0.6, 0.7, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 300. + 2600. * t * t * 4.), 1);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 1200. + 6000. * t), 0.3, 1);
            return {
                let b = b.clone();
                let n = n.clone();
                fun!(move |t: f64| (b)(t) * Synth::hump(t, 0.22, 0.42) * 0.5 + (n)(t) * Synth::hump(t, 0.25, 0.5))
            };
        }));
        Sounds::s(j, a, &s!("spell_boom"), 1.2, 1., &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 1800. * Synth::fall(t, 5.) + 120.), 0.7, 0);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 84. * Synth::fall(t, 1.6) + 26.), 0);
            let c: Fun<dyn Fn(f64) -> f64> = y.noise_3(3400., 0.8, 1);
            return {
                let n = n.clone();
                let b = b.clone();
                let c = c.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 4.5) + (b)(t) * Synth::fall(t, 3.4) * 1.1 + (c)(t) * Synth::fall(t, 22.) * 0.5)
            };
        }));
        Sounds::s(j, a, &s!("lock"), 0.12, 0.35, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| (if t < 0.05 { 880 } else { 1320 }) as f64), 1);
            return {
                let b = b.clone();
                fun!(move |t: f64| (b)(t) * Synth::hump(t, 0.01, 0.11))
            };
        }));
        Sounds::s(j, a, &s!("thud"), 0.25, 0.7, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(300., 0.8, 0);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 90. - t * 120.), 0);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 22.) + (b)(t) * Synth::fall(t, 18.))
            };
        }));
        // digging and building
        Sounds::s(j, a, &s!("dig_stone"), 0.16, 0.7, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(1650., &arr![1., 1.62, 2.41], 55.);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(1300., 0.5, 1);
            return {
                let r = r.clone();
                let n = n.clone();
                fun!(move |t: f64| (r)(t) * 0.5 + (n)(t) * Synth::fall(t, 42.))
            };
        }));
        Sounds::s(j, a, &s!("dig_soil"), 0.18, 0.6, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 900. - t * 2600.), 0.7, 1);
            return {
                let n = n.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.02, 0.16))
            };
        }));
        Sounds::s(j, a, &s!("dig_wood"), 0.18, 0.75, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(1000., 0.35, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 260. - t * 500.), 1);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 38.) + (b)(t) * Synth::fall(t, 30.) * 0.7)
            };
        }));
        Sounds::s(j, a, &s!("dig_leaf"), 0.2, 0.4, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(4200., 0.8, 1);
            return {
                let n = n.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.04, 0.18) * (0.6 + 0.4 * (t * 260.).sin()))
            };
        }));
        Sounds::s(j, a, &s!("break"), 0.32, 0.8, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 1300. - t * 2800.), 0.5, 1);
            let m: Fun<dyn Fn(f64) -> f64> = y.noise_3(2800., 0.5, 1);
            return {
                let n = n.clone();
                let m = m.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 14.) + (m)(t) * (Synth::fall(t, 40.) + Synth::fall(t - 0.06, 40.) + Synth::fall(t - 0.11,
                    40.)) * 0.5)
            };
        }));
        Sounds::s(j, a, &s!("place"), 0.14, 0.6, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(800., 0.5, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 240. - t * 500.), 0);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 45.) + (b)(t) * Synth::fall(t, 32.))
            };
        }));
        Sounds::s(j, a, &s!("tree"), 1.9, 0.95, &fun!(move |y: &Ref<Synth>| {
            let c: Fun<dyn Fn(f64) -> f64> = y.noise_3(1100., 0.25, 1);
            let l: Fun<dyn Fn(f64) -> f64> = y.noise_3(3400., 0.8, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 75. - t * 10.), 0);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(300., 0.7, 0);
            return {
                let c = c.clone();
                let l = l.clone();
                let b = b.clone();
                let n = n.clone();
                fun!(move |t: f64| {
                    let mut v: f64 = 0.;
                    for i in 0..6 { v += Synth::fall(t - 0.1 * i as f64 * i as f64 * 0.55, 55.); }
                    return (c)(t) * v + (l)(t) * Synth::hump(t - 0.2, 0.9, 1.5) * 0.5 + ((b)(t) + (n)(t) * 1.4) * Synth::fall(t - 1.15, 7.);
                })
            };
        }));
        Sounds::s(j, a, &s!("crumble"), 1.2, 0.9, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(420., 0.5, 0);
            let m: Fun<dyn Fn(f64) -> f64> = y.noise_3(1500., 0.4, 1);
            return {
                let n = n.clone();
                let m = m.clone();
                fun!(move |t: f64| {
                    let mut v: f64 = 0.;
                    for i in 0..9 { v += Synth::fall(t - 0.09 * i as f64 - (i % 3) as f64 * 0.03, 26.) * (1. - i as f64 * 0.08); }
                    return (n)(t) * v + (m)(t) * v * 0.6;
                })
            };
        }));
        Sounds::s(j, a, &s!("door"), 0.35, 0.55, &fun!(move |y: &Ref<Synth>| {
            let c: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 260. + 90. * (t * 21.).sin()), 2);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(600., 0.5, 1);
            let f: Fun<dyn Fn(f64) -> f64> = Synth::band(&c, 900., 0.2);
            return {
                let f = f.clone();
                let n = n.clone();
                fun!(move |t: f64| (f)(t) * Synth::hump(t, 0.1, 0.25) * 0.5 + (n)(t) * Synth::fall(t - 0.24, 40.))
            };
        }));
        Sounds::s(j, a, &s!("chest"), 0.35, 0.55, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(700., 0.4, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 170. + t * 220.), 1);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 30.) + (b)(t) * Synth::hump(t, 0.1, 0.3) * 0.5)
            };
        }));
        Sounds::s(j, a, &s!("pluck"), 1.4, 0.45, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(330., &arr![1., 2., 3.01, 4.02, 5.05], 3.2);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(2600., 0.5, 1);
            return {
                let r = r.clone();
                let n = n.clone();
                fun!(move |t: f64| (r)(t) * min(1., t * 400.) + (n)(t) * Synth::fall(t, 120.) * 0.3)
            };
        }));
        Sounds::s(j, a, &s!("clink"), 0.5, 0.5, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(1480., &arr![1., 2.71, 4.6], 11.);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(4200., 0.5, 1);
            return {
                let r = r.clone();
                let n = n.clone();
                fun!(move |t: f64| (r)(t) + (n)(t) * Synth::fall(t, 90.) * 0.7)
            };
        }));
        Sounds::s(j, a, &s!("bell"), 3.2, 0.9, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(392., &arr![0.5, 1., 1.19, 1.5, 2., 2.66, 3.01, 4.1], 1.5);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(3000., 0.5, 1);
            return {
                let r = r.clone();
                let n = n.clone();
                fun!(move |t: f64| (r)(t) * min(1., t * 300.) + (n)(t) * Synth::fall(t, 70.) * 0.4)
            };
        }));
        Sounds::s(j, a, &s!("gate"), 1.1, 0.8, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(210., &arr![1., 1.7, 2.9], 6.);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(700., 0.5, 1);
            let m: Fun<dyn Fn(f64) -> f64> = y.noise_3(1900., 0.3, 1);
            return {
                let m = m.clone();
                let r = r.clone();
                let n = n.clone();
                fun!(move |t: f64| {
                    let mut v: f64 = 0.;
                    for i in 0..7 { v += Synth::fall(t - 0.12 * i as f64, 40.); }
                    return (m)(t) * v * 0.5 + (if t > 0.84 { (r)(t - 0.84) * 0.8 + (n)(t - 0.84) * Synth::fall(t - 0.84, 20.) } else { 0. });
                })
            };
        }));
        Sounds::s(j, a, &s!("bubble"), 0.6, 0.4, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 180. + 420. * (t * 4.2 % 1.)), 0);
            return {
                let b = b.clone();
                fun!(move |t: f64| (b)(t) * (PI * (t * 4.2 % 1.)).sin().powf(2.) * Synth::fall(t, 2.5))
            };
        }));
        Sounds::s(j, a, &s!("hammer"), 1.1, 0.9, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(920., &arr![1., 2.7, 4.1, 5.9], 14.);
            let q: Fun<dyn Fn(f64) -> f64> = Sounds::ring(1010., &arr![1., 2.7, 4.1, 5.9], 12.);
            let u: Fun<dyn Fn(f64) -> f64> = Sounds::ring(1240., &arr![1., 2.7, 4.1, 5.9], 7.);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(4000., 0.5, 1);
            return {
                let r = r.clone();
                let q = q.clone();
                let u = u.clone();
                let n = n.clone();
                fun!(move |t: f64| (if t < 0.28 { (r)(t) } else if t < 0.56 { (q)(t - 0.28) } else { (u)(t - 0.56) }) + (n)(t) * (Synth::fall(t, 70.)
                    + Synth::fall(t - 0.28, 70.) + Synth::fall(t - 0.56, 70.)))
            };
        }));
        Sounds::s(j, a, &s!("fire"), 0.6, 0.5, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 500. + 900. * Synth::hump(t, 0.1, 0.5)), 0.7, 1);
            let c: Fun<dyn Fn(f64) -> f64> = y.noise_3(3000., 0.4, 1);
            return {
                let n = n.clone();
                let c = c.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.06, 0.55) + (c)(t) * (Synth::fall(t - 0.12, 80.) + Synth::fall(t - 0.3, 80.)) * 0.7)
            };
        }));
        // guns
        Sounds::s(j, a, &s!("shot_pistol"), 0.6, 0.95, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 5200. * Synth::fall(t, 14.) + 300.), 0.7, 0);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 190. * Synth::fall(t, 9.) + 40.), 0);
            let c: Fun<dyn Fn(f64) -> f64> = y.noise_3(6000., 0.6, 1);
            return {
                let n = n.clone();
                let b = b.clone();
                let c = c.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 13.) + (b)(t) * Synth::fall(t, 13.) + (c)(t) * Synth::fall(t, 90.))
            };
        }));
        Sounds::s(j, a, &s!("shot_rifle"), 0.9, 0.98, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 4200. * Synth::fall(t, 9.) + 220.), 0.7, 0);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 150. * Synth::fall(t, 7.) + 35.), 0);
            let c: Fun<dyn Fn(f64) -> f64> = y.noise_3(5200., 0.6, 1);
            return {
                let n = n.clone();
                let b = b.clone();
                let c = c.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 7.5) + (b)(t) * Synth::fall(t, 10.) + (c)(t) * Synth::fall(t, 80.))
            };
        }));
        Sounds::s(j, a, &s!("shot_scatter"), 1.1, 1., &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 3000. * Synth::fall(t, 7.) + 160.), 0.7, 0);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 120. * Synth::fall(t, 6.) + 30.), 0);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 6.) + (b)(t) * Synth::fall(t, 7.) * 1.2)
            };
        }));
        Sounds::s(j, a, &s!("empty"), 0.08, 0.4, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(3200., 0.3, 1);
            return {
                let n = n.clone();
                fun!(move |t: f64| (n)(t) * Synth::fall(t, 90.))
            };
        }));
        Sounds::s(j, a, &s!("reload"), 0.7, 0.55, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(2400., 0.3, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone_2(420., 1);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * (Synth::fall(t, 70.) + Synth::fall(t - 0.3, 60.) * Synth::hump(t - 0.29, 0.001, 1.) + Synth::fall(t - 0.52, 55.))
                    + (b)(t) * Synth::fall(t - 0.52, 60.) * 0.5)
            };
        }));
        Sounds::s(j, a, &s!("ricochet"), 0.4, 0.4, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 2600. - t * 3400.), 0);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(2400., 0.4, 1);
            return {
                let b = b.clone();
                let n = n.clone();
                fun!(move |t: f64| (b)(t) * Synth::fall(t, 12.) * 0.5 + (n)(t) * Synth::fall(t, 50.))
            };
        }));
        // creatures
        Sounds::s(j, a, &s!("sheep"), 0.75, 0.7, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 340. + 16. * (t * 50.).sin() - t * 60.), 820.,
            1750., &fun!(move |t: f64| Synth::hump(t, 0.08, 0.7) * (0.65 + 0.35 * (t * 50.).sin())))));
        Sounds::s(j, a, &s!("boar"), 0.5, 0.8, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 82. + 18. * (t * 34.).sin()), 340., 900., &fun!(move |t: f64| Synth::hump(t,
                0.06, 0.45) * (0.6 + 0.4 * (t * 74.).sin())));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(700., 0.4, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t, 0.06, 0.4) * 0.35)
            };
        }));
        Sounds::s(j, a, &s!("hen"), 0.5, 0.5, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| (560 + (if t > 0.25 { 260 } else { 0 })) as f64
            + 30. * (t * 70.).sin()), 1100., 2300., &fun!(move |t: f64| Synth::hump(t, 0.02, 0.1) + Synth::hump(t - 0.13, 0.02, 0.1) + Synth::hump(t - 0.26,
            0.03, 0.22)))));
        Sounds::s(j, a, &s!("deer"), 0.5, 0.5, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 480. + 260. * Synth::hump(t, 0.15, 0.5)), 900.,
            2100., &fun!(move |t: f64| Synth::hump(t, 0.08, 0.45)))));
        Sounds::s(j, a, &s!("cow"), 1.5, 0.8, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 128. + 34. * Synth::hump(t, 0.5,
            1.4) - (if t > 1. { (t - 1.) * 60. } else { 0. })), 330., 760., &fun!(move |t: f64| Synth::hump(t, 0.22, 1.4)))));
        Sounds::s(j, a, &s!("pig"), 0.55, 0.7, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 190. + 50. * (t * 24.).sin()), 560., 1350., &fun!(move |t: f64| Synth::hump(t,
                0.04, 0.2) + Synth::hump(t - 0.24, 0.04, 0.26)));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(1300., 0.4, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) * (0.6 + 0.4 * (t * 190.).sin()) + (n)(t) * (Synth::hump(t, 0.04, 0.2) + Synth::hump(t - 0.24, 0.04, 0.26)) * 0.5)
            };
        }));
        Sounds::s(j, a, &s!("sniff"), 0.4, 0.16, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(3400., 0.5, 1);
            return {
                let n = n.clone();
                fun!(move |t: f64| (n)(t) * (Synth::hump(t, 0.02, 0.08) + Synth::hump(t - 0.13, 0.02, 0.08) + Synth::hump(t - 0.24, 0.02, 0.1)))
            };
        }));
        Sounds::s(j, a, &s!("squeak"), 0.3, 0.55, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 1300. + 500. * Synth::hump(t, 0.05, 0.25)),
            2300., 3600., &fun!(move |t: f64| Synth::hump(t, 0.02, 0.26)))));
        Sounds::s(j, a, &s!("horse"), 1.3, 0.75, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(1500., 0.6, 1);
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 820. - 420. * t + 60. * (t * 78.).sin() * min(1., t * 3.)), 1100., 2500.,
                &fun!(move |t: f64| Synth::hump(t, 0.12, 1.15) * (0.7 + 0.3 * (t * 78.).sin())));
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t - 0.85, 0.1, 0.4) * 0.6)
            };
        }));
        Sounds::s(j, a, &s!("donkey"), 1.7, 0.75, &fun!(move |y: &Ref<Synth>| {
            let hee: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 560. + 60. * (t * 60.).sin()), 1200., 2500.,
                &fun!(move |t: f64| Synth::hump(t, 0.08, 0.42) + Synth::hump(t - 0.86, 0.08, 0.36)));
            let haw: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 205. + 14. * (t * 90.).sin()), 620., 1250.,
                &fun!(move |t: f64| Synth::hump(t - 0.42, 0.06, 0.40) + Synth::hump(t - 1.2, 0.06, 0.44)));
            return {
                let hee = hee.clone();
                let haw = haw.clone();
                fun!(move |t: f64| (hee)(t) * 0.8 + (haw)(t))
            };
        }));
        Sounds::s(j, a, &s!("camel"), 1.4, 0.7, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 112. + 30. * (t * 5.).sin() + 14. * (t * 88.).sin()), 430., 980.,
                &fun!(move |t: f64| Synth::hump(t, 0.3, 1.3) * (0.65 + 0.35 * (t * 52.).sin())));
            return v.clone();
        }));
        Sounds::s(j, a, &s!("gator"), 1.2, 0.8, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 52. + 8. * (t * 7.).sin()), 260., 640., &fun!(move |t: f64| Synth::hump(t, 0.2,
                1.1) * (0.5 + 0.5 * (t * 118.).sin())));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(2600., 0.6, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t - 0.1, 0.3, 1.) * 0.3)
            };
        }));
        Sounds::s(j, a, &s!("bear"), 1.5, 0.95, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 92. + 50. * Synth::hump(t, 0.35, 1.3)), 480., 1050.,
                &fun!(move |t: f64| Synth::hump(t, 0.18, 1.35) * (0.55 + 0.45 * (t * 132.).sin())));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(620., 0.5, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t, 0.2, 1.3) * 0.5)
            };
        }));
        Sounds::s(j, a, &s!("cat"), 1.1, 0.9, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 150. + 190. * Synth::hump(t, 0.2, 0.9)), 700., 1600.,
                &fun!(move |t: f64| Synth::hump(t, 0.1, 1.) * (0.55 + 0.45 * (t * 205.).sin())));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(1900., 0.5, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t, 0.12, 0.9) * 0.45)
            };
        }));
        Sounds::s(j, a, &s!("ogre"), 1.1, 0.95, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 62. + 26. * Synth::hump(t, 0.3, 0.9)), 360., 820.,
                &fun!(move |t: f64| Synth::hump(t, 0.14, 0.95) * (0.6 + 0.4 * (t * 96.).sin())));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(420., 0.5, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t, 0.15, 0.9) * 0.4)
            };
        }));
        Sounds::s(j, a, &s!("troll"), 1., 0.9, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 96. - 34. * t + 10. * (t * 23.).sin()), 640., 1250.,
                &fun!(move |t: f64| Synth::hump(t, 0.10, 0.9) * (0.5 + 0.5 * (t * 118.).sin())));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(900., 0.6, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t, 0.1, 0.8) * 0.35)
            };
        }));
        Sounds::s(j, a, &s!("bull"), 1.2, 0.95, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 86. + 60. * Synth::hump(t, 0.5, 1.1)), 420., 900.,
                &fun!(move |t: f64| Synth::hump(t, 0.22, 1.1)));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(1300., 0.8, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t, 0.06, 0.3) * 0.6)
            };
        }));
        Sounds::s(j, a, &s!("creak"), 0.9, 0.7, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 210. + 120. * t + 40. * (t * 31.).sin()), 900., 2100.,
                &fun!(move |t: f64| Synth::hump(t, 0.2, 0.8) * (if (t * 74.).sin() > 0.1 { 1. } else { 0.1 })));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(700., 0.3, 0);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) * 0.8 + (n)(t) * Synth::hump(t, 0.3, 0.8) * 0.3)
            };
        }));
        Sounds::s(j, a, &s!("hiss"), 0.8, 0.6, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 5200. - 1800. * t), 0.5, 1);
            let m: Fun<dyn Fn(f64) -> f64> = y.noise_3(2600., 0.4, 1);
            return {
                let n = n.clone();
                let m = m.clone();
                fun!(move |t: f64| ((n)(t) + (m)(t) * 0.5) * Synth::hump(t, 0.12, 0.75) * (0.7 + 0.3 * (t * 160.).sin()))
            };
        }));
        Sounds::s(j, a, &s!("chitter"), 0.7, 0.6, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 520. + 160. * (t * 40.).sin()), 2200., 3900., &fun!(move |t: f64| Synth::hump(t,
                0.1, 0.62) * (if (t * 190.).sin() > 0.2 { 1 } else { 0 }) as f64));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(4200., 0.4, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t, 0.08, 0.6) * (if (t * 190.).sin() > 0.2 { 0.5 } else { 0. }))
            };
        }));
        Sounds::s(j, a, &s!("wraith"), 1.8, 0.6, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 330. - 90. * t + 14. * (t * 11.).sin()), 700., 1500.,
                &fun!(move |t: f64| Synth::hump(t, 0.6, 1.7)));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 1400. - 400. * t), 0.2, 0);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) * 0.6 + (n)(t) * Synth::hump(t, 0.7, 1.7) * 0.7)
            };
        }));
        Sounds::s(j, a, &s!("dragon"), 2.6, 1., &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 58. + 64. * Synth::hump(t, 0.6, 2.3)), 380., 980.,
                &fun!(move |t: f64| Synth::hump(t, 0.35, 2.4) * (0.6 + 0.4 * (t * 84.).sin())));
            let u: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 121. + 90. * Synth::hump(t, 0.7, 2.2)), 900., 2300.,
                &fun!(move |t: f64| Synth::hump(t, 0.5, 2.2) * (0.5 + 0.5 * (t * 151.).sin())));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(700., 0.4, 1);
            return {
                let v = v.clone();
                let u = u.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (u)(t) * 0.45 + (n)(t) * Synth::hump(t, 0.5, 2.4) * 0.6)
            };
        }));
        Sounds::s(j, a, &s!("breath"), 2., 0.9, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 620. + 500. * Synth::hump(t, 0.5, 1.9)), 0.7, 1);
            let m: Fun<dyn Fn(f64) -> f64> = y.noise_3(180., 0.6, 0);
            return {
                let n = n.clone();
                let m = m.clone();
                fun!(move |t: f64| ((n)(t) + (m)(t) * 0.8) * Synth::hump(t, 0.12, 1.95) * (0.85 + 0.15 * (t * 47.).sin()))
            };
        }));
        Sounds::s(j, a, &s!("flap"), 0.6, 0.8, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 420. - 420. * t), 0.7, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 74. - 40. * t), 0);
            return {
                let n = n.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.10, 0.5) + (b)(t) * Synth::hump(t, 0.08, 0.4) * 0.6)
            };
        }));
        Sounds::s(j, a, &s!("horn"), 2.4, 0.95, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 146. * (1. + 0.004 * (t * 30.).sin()) - 6. * Synth::hump(t, 0.1, 0.3)), 560.,
                1150., &fun!(move |t: f64| Synth::hump(t, 0.18, 2.3)));
            let u: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 219.), 700., 1500., &fun!(move |t: f64| Synth::hump(t, 0.6, 2.3)));
            return {
                let v = v.clone();
                let u = u.clone();
                fun!(move |t: f64| (v)(t) + (u)(t) * 0.4)
            };
        }));
        Sounds::s(j, a, &s!("growl"), 0.9, 0.7, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 74. + 8. * (t * 9.).sin()), 420., 1050., &fun!(move |t: f64| Synth::hump(t,
                0.15, 0.85) * (0.5 + 0.5 * (t * 160.).sin())));
            return v.clone();
        }));
        Sounds::s(j, a, &s!("bark"), 0.38, 0.8, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 260. + 210. * Synth::hump(t, 0.05, 0.2) - t * 180.), 640., 1500.,
                &fun!(move |t: f64| Synth::hump(t, 0.025, 0.22)));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(1500., 0.5, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t, 0.015, 0.16) * 0.7)
            };
        }));
        Sounds::s(j, a, &s!("snarl"), 1.1, 0.75, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 104. + 40. * Synth::hump(t, 0.4, 1.) + 8. * (t * 13.).sin()), 560., 1380.,
                &fun!(move |t: f64| Synth::hump(t, 0.25, 1.05) * (0.45 + 0.55 * (t * 205.).sin())));
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(1700., 0.5, 1);
            return {
                let v = v.clone();
                let n = n.clone();
                fun!(move |t: f64| (v)(t) + (n)(t) * Synth::hump(t, 0.3, 1.05) * 0.35)
            };
        }));
        Sounds::s(j, a, &s!("chomp"), 0.3, 0.8, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 2600. - 5200. * t), 0.4, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 150. - 240. * t), 1);
            let c: Fun<dyn Fn(f64) -> f64> = y.noise_3(900., 0.3, 0);
            return {
                let n = n.clone();
                let b = b.clone();
                let c = c.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.012, 0.06) + (b)(t) * Synth::hump(t, 0.015, 0.16) * 0.8 + (c)(t) * Synth::hump(t - 0.05, 0.02,
                    0.16) * 0.6)
            };
        }));
        Sounds::s(j, a, &s!("claw"), 0.34, 0.7, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 3400. - 3000. * t), 0.45, 1);
            let m: Fun<dyn Fn(f64) -> f64> = y.noise_3(1200., 0.6, 1);
            return {
                let n = n.clone();
                let m = m.clone();
                fun!(move |t: f64| (n)(t) * (Synth::hump(t, 0.03, 0.09) + Synth::hump(t - 0.045, 0.02, 0.09) + Synth::hump(t - 0.09, 0.02, 0.12))
                    + (m)(t) * Synth::hump(t, 0.05, 0.28) * 0.4)
            };
        }));
        Sounds::s(j, a, &s!("whip"), 0.5, 0.8, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 380. + 1500. * Synth::hump(t, 0.2, 0.42)), 0.5, 1);
            let k: Fun<dyn Fn(f64) -> f64> = y.noise_3(2800., 0.4, 1);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 96. - 60. * t), 0);
            return {
                let n = n.clone();
                let k = k.clone();
                let b = b.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.19, 0.4) + (k)(t) * Synth::hump(t - 0.20, 0.008, 0.07) * 0.9 + (b)(t) * Synth::hump(t - 0.19,
                    0.02, 0.2) * 0.8)
            };
        }));
        Sounds::s(j, a, &s!("croak"), 0.7, 0.8, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 118. + 34. * Synth::hump(t, 0.2, 0.6)), 420.,
            1180., &fun!(move |t: f64| Synth::hump(t, 0.08, 0.6) * (if (t * 118.).sin() > -0.1 { 1. } else { 0.12 })))));
        Sounds::s(j, a, &s!("howling"), 2.6, 0.8, &fun!(move |y: &Ref<Synth>| {
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 260. + 250. * Synth::hump(t, 0.7, 2.5) + 7. * (t * 34.).sin() * min(1., t)),
                620., 1250., &fun!(move |t: f64| Synth::hump(t, 0.5, 2.5)));
            let u: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 521. + 498. * Synth::hump(t, 0.7, 2.5)), 1100., 2100.,
                &fun!(move |t: f64| Synth::hump(t, 0.7, 2.4)));
            return {
                let v = v.clone();
                let u = u.clone();
                fun!(move |t: f64| (v)(t) + (u)(t) * 0.18)
            };
        }));
        Sounds::s(j, a, &s!("yelp"), 0.35, 0.7, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 700. + 520. * Synth::hump(t, 0.06, 0.3)), 1200.,
            2400., &fun!(move |t: f64| Synth::hump(t, 0.03, 0.32)))));
        Sounds::s(j, a, &s!("blob"), 0.4, 0.6, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 180. + 240. * Synth::hump(t, 0.12, 0.36)), 0);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise(&fun!(move |t: f64| 400. + 900. * Synth::hump(t, 0.1, 0.3)), 0.3, 1);
            return {
                let b = b.clone();
                let n = n.clone();
                fun!(move |t: f64| ((b)(t) + (n)(t) * 0.6) * Synth::hump(t, 0.04, 0.37))
            };
        }));
        Sounds::s(j, a, &s!("hop"), 0.22, 0.4, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 150. + 500. * t), 0);
            return {
                let b = b.clone();
                fun!(move |t: f64| (b)(t) * Synth::hump(t, 0.03, 0.2))
            };
        }));
        Sounds::s(j, a, &s!("gruk"), 0.55, 0.75, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 150. + 60. * (t * 13.).sin()
            + (if t > 0.28 { 50 } else { 0 }) as f64), 520., 1150., &fun!(move |t: f64| (Synth::hump(t, 0.04, 0.22) + Synth::hump(t - 0.26, 0.04, 0.27)) * (0.7
            + 0.3 * (t * 180.).sin())))));
        Sounds::s(j, a, &s!("grukhurt"), 0.4, 0.8, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 300. - t * 330.), 700., 1500.,
            &fun!(move |t: f64| Synth::hump(t, 0.02, 0.38)))));
        Sounds::s(j, a, &s!("bones"), 0.5, 0.7, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(1250., &arr![1., 1.7], 60.);
            let q: Fun<dyn Fn(f64) -> f64> = Sounds::ring(980., &arr![1., 1.9], 60.);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(2200., 0.3, 1);
            return {
                let n = n.clone();
                let r = r.clone();
                let q = q.clone();
                fun!(move |t: f64| {
                    let mut v: f64 = 0.;
                    for i in 0..6 { v += Synth::fall(t - i as f64 * 0.07, 75.); }
                    return (n)(t) * v + (r)(t) + (if t > 0.14 { (q)(t - 0.14) } else { 0. });
                })
            };
        }));
        Sounds::s(j, a, &s!("rock"), 0.8, 0.9, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(260., 0.5, 0);
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 62. + 10. * (t * 20.).sin()), 2);
            let f: Fun<dyn Fn(f64) -> f64> = Synth::low(&b, 300.);
            return {
                let n = n.clone();
                let f = f.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.1, 0.75) * (0.7 + 0.3 * (t * 60.).sin()) + (f)(t) * Synth::hump(t, 0.1, 0.7))
            };
        }));
        Sounds::s(j, a, &s!("folk"), 0.5, 0.45, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 215. + 40. * (t * 17.).sin()
            + (if t > 0.2 { 25 } else { 0 }) as f64), 620., 1500., &fun!(move |t: f64| Synth::hump(t, 0.03, 0.16) + Synth::hump(t - 0.17, 0.03, 0.13)
            + Synth::hump(t - 0.31, 0.03, 0.18)))));
        Sounds::s(j, a, &s!("laugh"), 1.1, 0.5, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 262. - 38. * t + 26. * (t * 38.).sin()), 760.,
            1500., &fun!(move |t: f64| {
            let mut v: f64 = 0.;
            for i in 0..6 { v += Synth::hump(t - i as f64 * 0.165, 0.02, 0.115) * (1. - i as f64 * 0.11); }
            return v;
        }))));
        Sounds::s(j, a, &s!("gasp"), 0.42, 0.5, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = Synth::band(&y.noise_3(1500., 0.6, 0), 1500., 0.5);
            let v: Fun<dyn Fn(f64) -> f64> = Sounds::voice(&fun!(move |t: f64| 270. + 330. * t), 820., 1700., &fun!(move |t: f64| Synth::hump(t, 0.03,
                0.22) * 0.5));
            return {
                let n = n.clone();
                let v = v.clone();
                fun!(move |t: f64| (n)(t) * Synth::hump(t, 0.05, 0.34) * 1.6 + (v)(t))
            };
        }));
        Sounds::s(j, a, &s!("sob"), 1.2, 0.5, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 300. - 70. * (t * 2.4 % 1.)
            + 14. * (t * 44.).sin()), 560., 1200., &fun!(move |t: f64| Synth::hump(t, 0.05, 0.32) + Synth::hump(t - 0.42, 0.05, 0.30) * 0.8
            + Synth::hump(t - 0.82, 0.05, 0.30) * 0.6))));
        Sounds::s(j, a, &s!("folkhurt"), 0.4, 0.6, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 330. - t * 260.), 780., 1600.,
            &fun!(move |t: f64| Synth::hump(t, 0.02, 0.36)))));
        Sounds::s(j, a, &s!("oof"), 0.28, 0.55, &fun!(move |y: &Ref<Synth>| Sounds::voice(&fun!(move |t: f64| 250. - t * 330.), 560., 1150.,
            &fun!(move |t: f64| Synth::hump(t, 0.015, 0.26)))));
        // interface
        Sounds::s(j, a, &s!("click"), 0.06, 0.3, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone_2(1250., 0);
            return {
                let b = b.clone();
                fun!(move |t: f64| (b)(t) * Synth::fall(t, 80.))
            };
        }));
        Sounds::s(j, a, &s!("open"), 0.18, 0.3, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| (if t < 0.07 { 660 } else { 990 }) as f64), 0);
            return {
                let b = b.clone();
                fun!(move |t: f64| (b)(t) * (Synth::hump(t, 0.01, 0.1) + Synth::hump(t - 0.07, 0.01, 0.1)))
            };
        }));
        Sounds::s(j, a, &s!("pickup"), 0.16, 0.35, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 620. + 2600. * t), 0);
            return {
                let b = b.clone();
                fun!(move |t: f64| (b)(t) * Synth::hump(t, 0.01, 0.15))
            };
        }));
        Sounds::s(j, a, &s!("coin"), 0.5, 0.4, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(1980., &arr![1., 1.5], 12.);
            return {
                let r = r.clone();
                fun!(move |t: f64| (r)(t))
            };
        }));
        Sounds::s(j, a, &s!("eat"), 0.5, 0.5, &fun!(move |y: &Ref<Synth>| {
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(1400., 0.4, 1);
            return {
                let n = n.clone();
                fun!(move |t: f64| (n)(t) * (Synth::hump(t, 0.02, 0.1) + Synth::hump(t - 0.17, 0.02, 0.1) + Synth::hump(t - 0.34, 0.02, 0.1)))
            };
        }));
        Sounds::s(j, a, &s!("craft"), 0.4, 0.5, &fun!(move |y: &Ref<Synth>| {
            let r: Fun<dyn Fn(f64) -> f64> = Sounds::ring(780., &arr![1., 1.5, 2.], 11.);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(900., 0.4, 1);
            return {
                let r = r.clone();
                let n = n.clone();
                fun!(move |t: f64| (r)(t) * 0.7 + (n)(t) * Synth::fall(t, 50.))
            };
        }));
        Sounds::s(j, a, &s!("nope"), 0.2, 0.3, &fun!(move |y: &Ref<Synth>| {
            let b: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| (if t < 0.09 { 220 } else { 175 }) as f64), 1);
            return {
                let b = b.clone();
                fun!(move |t: f64| (b)(t) * Synth::hump(t, 0.01, 0.19))
            };
        }));
        Sounds::s(j, a, &s!("goal"), 1.5, 0.5, &fun!(move |y: &Ref<Synth>| {
            let n: Arr<f64> = arr![523.3, 659.3, 784., 1046.5];
            let w: Arr<Fun<dyn Fn(f64) -> f64>> = Arr::<Fun<dyn Fn(f64) -> f64>>::new(4);
            for i in 0..4 { w.set(i, Sounds::ring(n[i], &arr![1., 2., 3.], 3.4)); }
            return {
                let w = w.clone();
                fun!(move |t: f64| {
                    let mut v: f64 = 0.;
                    for i in 0..4 {
                        if t > i as f64 * 0.11 { v += (w[i].clone())(t - i as f64 * 0.11); }
                    }
                    return v;
                })
            };
        }));
        Sounds::s(j, a, &s!("level"), 2.8, 0.62, &fun!(move |y: &Ref<Synth>| {
            let n: Arr<f64> = arr![392., 523.3, 659.3, 784., 1046.5, 1318.5, 1568., 2093.];
            let w: Arr<Fun<dyn Fn(f64) -> f64>> = Arr::<Fun<dyn Fn(f64) -> f64>>::new(8);
            for i in 0..8 { w.set(i, Sounds::ring(n[i], &arr![1., 2., 3.01], 2.4)); }
            let air: Fun<dyn Fn(f64) -> f64> = y.noise_3(5200., 0.5, 1);
            return {
                let air = air.clone();
                let w = w.clone();
                fun!(move |t: f64| {
                    let mut v: f64 = (air)(t) * Synth::hump(t, 0.5, 1.6) * 0.10;
                    for i in 0..8 {
                        if t > i as f64 * 0.085 { v += (w[i].clone())(t - i as f64 * 0.085) * (0.55 + i as f64 * 0.05); }
                    }
                    return v * (1. + 0.10 * (t * 34.).sin());
                })
            };
        }));
        Sounds::s(j, a, &s!("glitter"), 2.2, 0.5, &fun!(move |y: &Ref<Synth>| {
            let n: Arr<f64> = arr![1046.5, 1174.7, 1318.5, 1568., 1760., 2093., 2349.3, 2637.];
            let w: Arr<Fun<dyn Fn(f64) -> f64>> = Arr::<Fun<dyn Fn(f64) -> f64>>::new(14);
            let at: Arr<f64> = Arr::<f64>::new(14);
            let q: Random = Random::new(5);
            for i in 0..14 {
                w.set(i, Sounds::ring(n[(i * 3 + q.next_int_below(2)) % 8], &arr![1., 2.76, 5.4], 5.5));
                at.set(i, i as f64 * 0.075 + q.next_double() * 0.05);
            }
            let air: Fun<dyn Fn(f64) -> f64> = y.noise_3(6800., 0.4, 1);
            return {
                let air = air.clone();
                let at = at.clone();
                let w = w.clone();
                fun!(move |t: f64| {
                    let mut v: f64 = (air)(t) * Synth::hump(t, 0.3, 1.3) * 0.08;
                    for i in 0..14 {
                        if t > at[i] { v += (w[i].clone())(t - at[i]) * (0.30 + 0.25 * (i as f64 * 1.9).sin() * (i as f64 * 1.9).sin()); }
                    }
                    return v;
                })
            };
        }));
        Sounds::s(j, a, &s!("wake"), 1.8, 0.4, &fun!(move |y: &Ref<Synth>| {
            let n: Arr<f64> = arr![392., 523.3, 659.3, 784.];
            let w: Arr<Fun<dyn Fn(f64) -> f64>> = Arr::<Fun<dyn Fn(f64) -> f64>>::new(4);
            for i in 0..4 { w.set(i, Synth::tone_2(n[i], 0)); }
            return {
                let w = w.clone();
                fun!(move |t: f64| {
                    let mut v: f64 = 0.;
                    for i in 0..4 { v += (w[i].clone())(t) * Synth::hump(t - i as f64 * 0.16, 0.3, 1.2); }
                    return v;
                })
            };
        }));
        if !Sounds::st().real.peek().contains_all(&Sounds::st().LONG.to_list()) {
            j.submit(31, &{
                let a = a.clone();
                fun!(move || { Sounds::ambience(&a); })
            });
        }
        if !Sounds::has(&s!("tune_day")) || !Sounds::has(&s!("tune_night")) {
            j.submit(32, &{
                let a = a.clone();
                fun!(move || { Sounds::tunes(&a); })
            });
        }
        if !Sounds::has(&s!("tune_battle")) {
            j.submit(33, &{
                let a = a.clone();
                fun!(move || { Sounds::battle(&a); })
            });
        }
    }
    pub fn ambience(a: &Ref<Audio>) {
        let y: Ref<Synth> = Synth::new(4);
        let n: i32 = 16 * Audio::RATE;
        let w: Arr<f32> = Arr::<f32>::new(n * 2);
        let c: Arr<f32> = Arr::<f32>::new(n * 2);
        let b: Arr<f32> = Arr::<f32>::new(n * 2);
        let u: Arr<f32> = Arr::<f32>::new(n * 2);
        let r: Arr<f32> = Arr::<f32>::new(n * 2);
        let L: f64 = 16.;
        let P: f64 = 2. * PI;
        for ch in 0..2 {
            let k: i32 = ch;
            let q: f64 = ch as f64 * 1.7;
            Sounds::loop_noise(&y, &w, k, &fun!(move |t: f64| 330. + 190. * (P * t / L * 2. + q).sin() + 90. * (P * t / L * 5.).sin()), 0.5,
                &fun!(move |t: f64| 0.6 + 0.4 * (P * t / L * 3. + q).sin()));
            Sounds::loop_noise(&y, &c, k, &fun!(move |t: f64| 130. + 40. * (P * t / L + q).sin()), 0.6, &fun!(move |t: f64| 0.8));
            Sounds::loop_noise(&y, &u, k, &fun!(move |t: f64| 240. + 90. * (P * t / L * 3. + q).sin()), 0.4, &fun!(move |t: f64| 1.));
            Sounds::loop_noise(&y, &r, k, &fun!(move |t: f64| 700. + 200. * (P * t / L * 7. + q).sin()), 0.7, &fun!(move |t: f64| 0.8));
        }
        for i in 0..8 {
            let at: f64 = (i * 2) as f64 + y.r.next_double();
            let hz: f64 = (700 + y.r.next_int_below(6) * 130) as f64;
            let d: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| hz + 500. * Synth::fall(t, 60.)), 0);
            Synth::mix(&c, at, 0.5, 0.5, y.r.next_double() - 0.5, &{
                let d = d.clone();
                fun!(move |t: f64| (d)(t) * Synth::fall(t, 14.))
            });
        }
        for i in 0..26 {
            let at: f64 = y.r.next_double() * 15.;
            let base: f64 = 2100. + y.r.next_double() * 1700.;
            let pan: f64 = y.r.next_double() * 1.4 - 0.7;
            let kind: i32 = y.r.next_int_below(3);
            let rep: i32 = 2 + y.r.next_int_below(4);
            for k in 0..rep {
                let d: Fun<dyn Fn(f64) -> f64> = if kind == 0 { Synth::tone(&fun!(move |t: f64| base + 700. * (t * 60.).sin()),
                    0) } else if kind == 1 { Synth::tone(&fun!(move |t: f64| base * (1.25 - t * 3.)), 0) } else { Synth::tone(&fun!(move |t: f64| base * (0.9
                    + t * 2.4)), 0) };
                Synth::mix(&b, at + k as f64 * (0.13 + kind as f64 * 0.05), 0.12, 0.10, pan, &{
                    let d = d.clone();
                    fun!(move |t: f64| (d)(t) * Synth::hump(t, 0.02, 0.11))
                });
            }
        }
        let cr: Arr<f32> = Arr::<f32>::new(n * 2);
        for i in 0..40 {
            let at: f64 = i as f64 * 0.4 + (i % 3) as f64 * 0.06;
            let hz: f64 = (4100 + i % 4 * 160) as f64;
            let d: Fun<dyn Fn(f64) -> f64> = Synth::tone_2(hz, 0);
            Synth::mix(&cr, at, 0.3, 0.3, (i % 5) as f64 * 0.3 - 0.6, &{
                let d = d.clone();
                fun!(move |t: f64| (d)(t) * Synth::hump(t, 0.05, 0.28) * (0.5 + 0.5 * (t * 190.).sin()))
            });
        }
        for i in 0..3 {
            let at: f64 = 2. + i as f64 * 5.3;
            let d: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 330. + 30. * (t * 9.).sin()), 0);
            Synth::mix(&cr, at, 0.9, 0.5, 0.4 - i as f64 * 0.4, &{
                let d = d.clone();
                fun!(move |t: f64| (d)(t) * (Synth::hump(t, 0.05, 0.2) + Synth::hump(t - 0.3, 0.1, 0.55)))
            });
        }
        Synth::hall(&b, 0.7, 0.5);
        Synth::hall(&cr, 0.3, 0.4);
        Synth::hall(&c, 0.8, 0.6);
        Synth::hall(&w, 0., 0.6);
        Synth::hall(&u, 0., 0.6);
        Synth::hall(&r, 0., 0.5);
        a.define_stereo(&s!("wind"), &w);
        a.define_stereo(&s!("cave"), &c);
        a.define_stereo(&s!("birds"), &b);
        a.define_stereo(&s!("night"), &cr);
        a.define_stereo(&s!("under"), &u);
        a.define_stereo(&s!("river"), &r);
    }
    /// Filtered noise whose end is blended into its start, so it repeats without a click.
    pub fn loop_noise(y: &Ref<Synth>, lr: &Arr<f32>, ch: i32, hz: &Fun<dyn Fn(f64) -> f64>, q: f64, env: &Fun<dyn Fn(f64) -> f64>) {
        let n: i32 = lr.len() / 2;
        let f: i32 = Audio::RATE;
        let w: Fun<dyn Fn(f64) -> f64> = y.noise(hz, q, 1);
        let m: Arr<f32> = Arr::<f32>::new(n + f);
        for i in 0..m.len() { m.set(i, ((w)(i as f64 / Audio::RATE as f64) * (env)(i as f64 / Audio::RATE as f64)) as f32); }
        for i in 0..n {
            let mut v: f64 = m[i] as f64;
            if i < f {
                let k: f64 = i as f64 / f as f64;
                v = v * k.sqrt() + m[n + i] as f64 * (1. - k).sqrt();
            }
            lr.add(i * 2 + ch, v as f32);
        }
    }
    pub fn note(semi: i32) -> f64 { 220. * (2_f64).powf(semi as f64 / 12.) }
    /// Two calm pieces for plucked strings over slow chords: one for daylight, one for night and caves.
    pub fn tunes(a: &Ref<Audio>) {
        let song: Arr<Arr<Arr<i32>>> = arr![arr![arr![5, 9, 12, 16], arr![0, 4, 7, 11], arr![2, 5, 9, 14], arr![7, 11, 14, 17], arr![5, 9, 12, 19], arr![4, 7,
            11, 16], arr![2, 9, 12, 17], arr![7, 11, 14, 19]], arr![arr![0, 3, 7, 14], arr![-4, 0, 3, 10], arr![-7, 0, 5, 8], arr![-5, -1, 2, 7], arr![0, 3, 7,
            12], arr![-2, 2, 5, 10], arr![-4, 3, 7, 12], arr![-5, 2, 7, 11]]];
        for p in 0_i32..2 {
            let y: Ref<Synth> = Synth::new((90 + p) as i64);
            let bar: f64 = if p == 0 { 4. } else { 5.6 };
            let bars: i32 = 16;
            let lr: Arr<f32> = Arr::<f32>::new((bar * bars as f64 * Audio::RATE as f64) as i32 * 2);
            let mut last: i32 = 12;
            for b in 0_i32..bars {
                let c: Arr<i32> = song[p][b % 8].clone();
                let at: f64 = b as f64 * bar;
                for k in 0..4 {
                    y.pad(&lr, at - 0.4 + (if b == 0 { 0.4 } else { 0. }), bar * 1.35, Sounds::note(c[k] - (if k == 0 { 12 } else { 0 })), 0.030,
                        k as f64 * 0.3 - 0.45);
                }
                y.pluck(&lr, at, Sounds::note(c[0] - 12), 0.30, -0.1, 0.35, 3.4);
                let pat: Arr<i32> = if p == 0 { arr![0, 1, 2, 3, 2, 1, 3, 2] } else { arr![0, 2, 1, 3] };
                for k in 1..pat.len() {
                    if y.r.next_int_below(6) > 0 {
                        y.pluck(&lr, at + k as f64 * bar / pat.len() as f64, Sounds::note(c[pat[k]]), 0.15 + y.r.next_double() * 0.05,
                            0.35 - (k % 3) as f64 * 0.3, 0.4, 2.6);
                    }
                }
                if b % 4 != 3 || p == 0 {
                    let m: i32 = if p == 0 { 3 } else { 2 };
                    for k in 0_i32..m {
                        let mut best: i32 = c[y.r.next_int_below(4)] + 12;
                        if (best - last).abs() > 9 { best += if best > last { -12 } else { 12 }; }
                        last = best;
                        if y.r.next_int_below(4) > 0 {
                            y.pluck(&lr, at + (k as f64 + (if k == 2 { 0.5 } else { 0. })) * bar / m as f64, Sounds::note(best), 0.30, 0.1, 0.75, 3.2);
                        }
                    }
                }
            }
            Synth::hall(&lr, 0.9, 0.62);
            a.define_stereo(&(if p == 0 { s!("tune_day") } else { s!("tune_night") }), &lr);
        }
    }
    pub fn battle(a: &Ref<Audio>) {
        let y: Ref<Synth> = Synth::new(7);
        let beat: f64 = 0.42;
        let beats: i32 = 32;
        let lr: Arr<f32> = Arr::<f32>::new((beat * beats as f64 * Audio::RATE as f64) as i32 * 2);
        let root: Arr<i32> = arr![0, 0, -4, -2];
        for b in 0..beats {
            let r: i32 = root[b / 8];
            let at: f64 = b as f64 * beat;
            let big: bool = b % 4 == 0 || b % 8 == 3;
            let d: Fun<dyn Fn(f64) -> f64> = Synth::tone(&fun!(move |t: f64| 52. + 70. * Synth::fall(t, 22.)), 0);
            let n: Fun<dyn Fn(f64) -> f64> = y.noise_3(240., 0.7, 0);
            Synth::mix(&lr, at, 0.5, if big { 0.8 } else { 0.28 }, if b % 2 == 0 { -0.2 } else { 0.25 }, &{
                let d = d.clone();
                let n = n.clone();
                fun!(move |t: f64| (d)(t) * Synth::fall(t, 8.) + (n)(t) * Synth::fall(t, 20.))
            });
            if b % 2 == 1 {
                let k: Fun<dyn Fn(f64) -> f64> = y.noise_3(3600., 0.5, 1);
                Synth::mix(&lr, at, 0.12, 0.16, 0.3, &{
                    let k = k.clone();
                    fun!(move |t: f64| (k)(t) * Synth::fall(t, 40.))
                });
            }
            for h in 0..2 {
                y.pluck(&lr, at + h as f64 * beat / 2., Sounds::note(r - 12 + (if h == 1 && b % 4 == 2 { 7 } else if h == 1 && b % 4 == 3 { 3 } else { 0 })),
                    0.20, h as f64 * 0.4 - 0.2, 0.5, 0.7);
            }
            if b % 8 == 0 {
                for s in arr![0, 3, 7].iter() { y.pad(&lr, at, beat * 8.6, Sounds::note(r + s), 0.045, s as f64 * 0.1 - 0.3); }
            }
            if b % 8 == 4 || b % 8 == 6 { y.pluck(&lr, at, Sounds::note(r + (if b % 8 == 4 { 15 } else { 14 })), 0.28, 0., 0.8, 1.6); }
        }
        Synth::hall(&lr, 0.4, 0.6);
        a.define_stereo(&s!("tune_battle"), &lr);
    }
}

