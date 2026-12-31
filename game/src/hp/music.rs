#[allow(unused_imports)]
use crate::prelude::*;

/// The player's own music: files in art/music, OGG (Vorbis) or WAV, named after where they belong ("Forest" is a land, "Boss 2" a second piece for bosses).
/// They are packed once, in the background,
/// and take the place of the piece that came with the game. See MUSIC LIST.txt in that folder.
pub struct Music;
/// What all of `Music` share.
#[derive(Default)]
pub struct MusicStatics {
    /// What a file may be called, and the moment it is for.
    pub MOMENT: Fin<Map<Str, Str>>,
    pub OWN: Fin<Set<Str>>,
}
static MUSIC_STATICS: rt::shared::Statics<MusicStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Music {
    #[inline]
    pub fn st() -> &'static MusicStatics { MUSIC_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MusicStatics) {
        Fin::init(&st.MOMENT, Map::new());
        Fin::init(&st.OWN, Set::new());
        {
            let m: Arr<Arr<Str>> = arr![arr![s!("tune_title"), s!("title"), s!("menu"), s!("mainmenu"), s!("maintheme"), s!("theme")], arr![s!("tune_day"),
                s!("day"), s!("explore"), s!("exploring"), s!("world"), s!("overworld")], arr![s!("tune_night"), s!("night")], arr![s!("tune_town"),
                s!("town"), s!("village"), s!("city")], arr![s!("tune_inn"), s!("townnight"), s!("villagenight"), s!("inn"), s!("tavern")],
                arr![s!("tune_cave"), s!("cave"), s!("caves"), s!("mine"), s!("underground")], arr![s!("tune_dungeon"), s!("dungeon"), s!("crypt"),
                s!("lair")], arr![s!("tune_battle"), s!("battle"), s!("fight"), s!("combat")], arr![s!("tune_boss"), s!("boss"), s!("bossfight"),
                s!("bossbattle")], arr![s!("tune_deepwell"), s!("deepwell"), s!("lizardvillage"), s!("lizards")], arr![s!("tune_snow"), s!("snow")],
                arr![s!("tune_desert"), s!("desert")], arr![s!("tune_forest"), s!("forest")]];
            for a in m.iter() {
                for i in 1..a.len() { Music::st().MOMENT.put_quiet(a[i].clone(), a[0].clone()); }
            }
            for i in 0..Gen::st().BIOMES.len() {
                let k: Str = Music::key(&Gen::st().BIOMES[i].clone());
                Music::st().MOMENT.put_quiet(k.clone(), cat!("tune_", k));
                Music::st().MOMENT.put_quiet(cat!(k, "night"), cat!("tune_", k, "night"));
            }
            for k in actor::Kind::values().iter() { Music::st().MOMENT.put_if_absent(Music::key(&k.model), cat!("tune_", Music::key(&k.model))); }
        }
    }
    pub fn key(s: &Str) -> Str { s.to_lower_case().replace_all(&s!("[^a-z]"), &s!("")) }
    pub fn has(tune: &Str) -> bool { Music::st().OWN.contains(tune) }
    /// For which moment a file is, or null: numbers and brackets at the end only tell pieces apart.
    pub fn moment(file: &Str) -> Str { Music::st().MOMENT.get(&Music::key(&file.replace_all(&s!("\\.[^.]*$"), &s!("")))) }
    pub fn load(j: &Ref<Jobs>, a: &Ref<Audio>, m: &Map<Str, List<Path>>) {
        let dir: Path = Path::of(&rt::text::setting_or(&s!("engine.music"), &Pictures::st().dir.get().resolve(&s!("music")).to_str()));
        if !Files::is_directory(&dir) { return; }
        let got: Map<Str, List<Path>> = Map::sorted();
        {
            let end = attempt(|| -> Flow<()> {
                let f: List<Path> = Files::walk(&dir, 2);
                let end = attempt(|| -> Flow<()> {
                    for p in f.sorted().iter() {
                        let n: Str = p.get_file_name().to_str();
                        let e: Str = n.to_lower_case();
                        if !Files::is_regular_file(&p) || e.ends_with(&s!(".txt")) { continue; }
                        if !e.ends_with(&s!(".ogg")) && !e.ends_with(&s!(".wav")) {
                            Log::info(&cat!("music: ", n, " is not OGG or WAV, please save it as one of them"));
                            continue;
                        }
                        let t: Str = Music::moment(&n);
                        if t.is_null() {
                            Log::info(&cat!("music: nobody knows when to play ", n, ", see MUSIC LIST.txt"));
                            continue;
                        }
                        got.compute_if_absent(t.clone(), |k: &Str| List::new()).add(p.clone());
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Log::info(&cat!("cannot read the music: ", e)); }
                Err(e) => e.throw(),
            }
        }
        for e in got.entries().iter() {
            j.submit(20, &{
                let e = e.clone();
                let a = a.clone();
                fun!(move || {
                    let l: List<Path> = List::new();
                    for p in e.get_value().iter() {
                        {
                            let end = attempt(|| -> Flow<()> {
                                l.add(Music::packed(&p));
                                #[allow(unreachable_code)] Flow::On
                            });
                            match end {
                                Ok(Flow::On) => {}
                                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                                Err(x) if x.is(Catch::Exception) => { Log::info(&cat!("music: cannot read ", p.get_file_name(), ": ", x.get_message())); }
                                Err(e) => e.throw(),
                            }
                        }
                    }
                    if l.is_empty() { return; }
                    a.stream(&e.get_key(), &l.to_arr());
                    Music::st().OWN.add(e.get_key());
                    Log::info(&cat!("music of your own: ", e.get_key().substring(5), " (", l.size(), ")"));
                })
            });
        }
    }
    /// The packed copy of a piece, made once and again when the file changes.
    pub fn packed(p: &Path) -> Path {
        let mut home: Path = Store::dir();
        if home.is_null() { home = Path::of(&rt::text::setting(&s!("java.io.tmpdir"))); }
        let to: Path = home.resolve(&cat!("music_", Music::key(&p.get_file_name().to_str()), "_", say!(s!("%x"), Files::size(p) * 31 + Files::modified(p)),
            ".qoa"));
        if Files::exists(&to) { return to; }
        let b: Arr<i8> = if p.to_str().to_lower_case().ends_with(&s!(".ogg")) { Music::ogg(p) } else { Music::wav(&Files::read_all_bytes(p)) };
        Files::create_directories(&to.get_parent());
        let part: Path = Files::create_temp_file(&to.get_parent(), &s!("music"), &s!(".part"));
        Files::write(&part, &b);
        Files::replace(&part, &to);
        to
    }
    pub fn ogg(p: &Path) -> Arr<i8> {
        let (v, ch, rate) = crate::vorbis::read(Files::read_all_bytes(p).as_u8()).unwrap_or_else(|_| rt::fail(ExKind::Io,
            "it is not OGG Vorbis (Opus inside an OGG is not known)"));
        let q = ch.min(2); Qoa::pack(&Arr::from_vec(v.chunks_exact(ch).flat_map(|c| c[..q].to_vec()).collect()), q as i32, rate)
    }
    /// Plain samples of 8, 16, 24 or 32 bits, whole numbers or fractions.
    pub fn wav(a: &Arr<i8>) -> Arr<i8> {
        let b: Buf = Buf::of(a).little();
        if a.len() < 44 || b.get_int_at(0) != 0x46464952 || b.get_int_at(8) != 0x45564157 { Ex::text(ExKind::Io, &s!("it is not a WAV file")).throw(); }
        let mut o: i32 = 12;
        let mut form: i32 = 0;
        let mut ch: i32 = 0;
        let mut rate: i32 = 0;
        let mut bits: i32 = 0;
        while o + 8 <= a.len() {
            let id: i32 = b.get_int_at(o);
            let mut l: i32 = b.get_int_at(o + 4);
            o += 8;
            if id == 0x20746d66 {
                form = b.get_short_at(o) as i32 & 0xffff;
                ch = b.get_short_at(o + 2) as i32;
                rate = b.get_int_at(o + 4);
                bits = b.get_short_at(o + 14) as i32;
                if form == 0xfffe && l >= 26 { form = b.get_short_at(o + 24) as i32 & 0xffff; }
            } else if id == 0x61746164 {
                if ch < 1 || rate < 1 || !(form == 1 && (bits == 8 || bits == 16 || bits == 24 || bits == 32) || form == 3
                    && bits == 32) { Ex::text(ExKind::Io, &cat!("this kind of WAV is not known (", form, ", ", bits, " bits)")).throw(); }
                if l < 0 || l > a.len() - o { l = a.len() - o; }
                let w: i32 = bits / 8;
                let n: i32 = l / (w * ch);
                let q: i32 = min(2, ch);
                let v: Arr<i16> = Arr::<i16>::new(n * q);
                for i in 0..n {
                    for k in 0..q {
                        let p: i32 = o + (i * ch + k) * w;
                        v.set(i * q + k, (if form == 3 { max(-32768, min(32767, round_f(b.get_float_at(p) * 32767.))) } else if w == 1 { (a[p] as i32 & 255) - 128 << 8 } else {
                            (if w == 2 { b.get_short_at(p) } else if w == 3 { b.get_short_at(p + 1) } else { b.get_short_at(p + 2) }) as i32
                        }) as i16);
                    }
                }
                return Qoa::pack(&v, q, rate);
            }
            o += max(0, l) + (l & 1);
        }
        Ex::text(ExKind::Io, &s!("there is no sound in it")).throw();
    }
}

