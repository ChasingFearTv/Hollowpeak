#[allow(unused_imports)]
use crate::prelude::*;

pub struct StoryCheck;
#[allow(dead_code)]
impl StoryCheck {
    /// Check packaged dialogue and subtitles without a graphics or audio device.
    pub fn main(args: &Arr<Str>) {
        if !StoryCheck::all() { Ex::text(ExKind::Error, &cat!(s!("Invalid achievement definitions"))).throw(); }
        let dir: Path = Gpu::st().res.peek().resolve(&s!("voices"));
        let mut total: i32 = 0;
        for voice in List::of([s!("m3"), s!("w3")]).iter() {
            let q: Ref<Qoa> = Qoa::open(&Files::read_all_bytes(&dir.resolve(&cat!(voice, ".qoa"))));
            let samples: Arr<i16> = q.all();
            let kinds: Set<Str> = Set::new();
            let mut end: i32 = 0;
            for line in Files::read_all_lines(&dir.resolve(&cat!(voice, ".txt"))).iter() {
                let p: Arr<Str> = line.split_most(&s!("\\|"), 4);
                if p.len() != 4 || p[3].is_blank() { Ex::text(ExKind::Error, &cat!(line)).throw(); }
                let start: i32 = parse_int(&p[1].clone());
                let stop: i32 = parse_int(&p[2].clone());
                if start < end || stop > samples.len() || stop - start < 400 { Ex::text(ExKind::Error, &cat!(line)).throw(); }
                let mut peak: i32 = 0;
                for i in start..stop { peak = max(peak, (samples[i] as i32).abs()); }
                if peak < 100 { Ex::text(ExKind::Error, &cat!(cat!("Silent recording for ", p[3].clone()))).throw(); }
                kinds.add(p[0].clone());
                end = stop;
                total += 1;
            }
            if !kinds.contains_all(&List::of([s!("hello"), s!("grumble"), s!("haste"), s!("rude"), s!("friend"), s!("hurt"),
                s!("bye")])) { Ex::text(ExKind::Error, &cat!(cat!("Missing interactions in ", voice))).throw(); }
        }
        let heard: i32 = StoryCheck::loudness(&dir);
        let songs: i32 = StoryCheck::songs();
        println!("{}", &cat!(Achievement::st().ALL.len(), " achievements and ", total, " voiced lines checked, ", heard,
            " lines neither too loud nor cut off, ", songs, " song parts found"));
    }
    /// Whatever voice people speak with, there is a recording of every song in the voice they sing with, sung and hummed.
    pub fn songs() -> i32 {
        let dir: Path = Gpu::st().res.peek().resolve(&s!("sing"));
        let mut n: i32 = 0;
        for voice in [s!("m1"), s!("m2"), s!("m3"), s!("g1"), s!("w1"), s!("w2"), s!("w3"), s!("l1"), s!("l2")].iter() {
            for songs in [Choir::st().TOWN.clone(), Choir::st().DEEP.clone()].iter() {
                for song in songs.iter() {
                    for before in [s!(""), s!("h_")].iter() {
                        let part: Str = cat!(before.clone(), Choir::tune(voice), "_", song[0].clone(), ".qoa");
                        if !Files::exists(&dir.resolve(&part)) { Ex::text(ExKind::Error, &cat!("No song recording ", part)).throw(); }
                        n += 1;
                    }
                }
            }
        }
        n
    }
    /// Every line of every voice: a badly packed recording is a loud noise, with its peaks pressed flat against the limit.
    pub fn loudness(dir: &Path) -> i32 {
        let mut texts: List<Path> = Default::default();
        {
            let end = attempt(|| -> Flow<()> {
                let files: List<Path> = Files::list(dir);
                let end = attempt(|| -> Flow<()> {
                    texts = files.filter(|f: &Path| f.to_str().ends_with(&s!(".txt"))).sorted();
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        let mut n: i32 = 0;
        for text in texts.iter() {
            let voice: Str = text.get_file_name().to_str().replace(&s!(".txt"), &s!(""));
            let samples: Arr<i16> = Qoa::open(&Files::read_all_bytes(&dir.resolve(&cat!(voice, ".qoa")))).all();
            for line in Files::read_all_lines(&text).iter() {
                let p: Arr<Str> = line.split_most(&s!("\\|"), 4);
                if p.len() < 4 { continue; }
                let start: i32 = parse_int(&p[1].clone());
                let stop: i32 = min(samples.len(), parse_int(&p[2].clone()));
                let mut full: i32 = 0;
                let mut sum: f64 = 0.;
                for i in start..stop {
                    sum += samples[i] as f64 * samples[i] as f64;
                    if (samples[i] as i32).abs() >= 32700 { full += 1; }
                }
                let level: f64 = 10. * (sum / max(1, stop - start) as f64 / (32768_f64 * 32768.) + 1e-12).log10();
                if level > -14. || full > 20 {
                    Ex::text(ExKind::Error, &say!(&s!("%s is too loud or cut off (%.1f dB, %d samples at the limit): %s"), voice, level, full, p[3])).throw();
                }
                n += 1;
            }
        }
        n
    }
    pub fn all() -> bool {
        let keys: Set<Str> = Set::new();
        for a in Achievement::st().ALL.slice() {
            if !keys.add(a.key.clone()) || a.xp < 1 || a.icon <= 0 { return false; }
            if !a.key.equals(&s!("foal")) && !List::of_arr(&Game::st().GOALS).any_match(|row: &Arr<Str>| row[0].equals(&a.key)) { return false; }
        }
        keys.size() == 24
    }
    pub fn choose(g: &Ref<Game>, m: &Ref<Mob>, woman: bool) -> bool {
        m.years.set(32);
        for k in 1..=100 {
            m.set_npc_key(k as i64);
            if (if woman { s!("w3") } else { s!("m3") }).equals(&g.voices.of(m)) { return true; }
        }
        false
    }
    pub fn words(m: &Ref<Mob>) -> Str { m.response.get() }
    pub fn recorded(g: &Ref<Game>, m: &Ref<Mob>) -> bool {
        for said in g.voices.now.look() {
            if said.who.get().same_as(m) && !said.name.peek().is_null() && said.text.peek().equals(&m.response.get()) { return true; }
        }
        false
    }
}

