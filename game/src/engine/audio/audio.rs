#[allow(unused_imports)]
use crate::prelude::*;
use crate::engine::audio::output;

/// Positional sound, interface sound, looping ambience and music. Sounds are plain sample arrays, defined by the game from any thread.
#[derive(Default)]
#[repr(C)]
pub struct Audio {
    pub master: Var<f32>,
    pub effects: Var<f32>,
    pub music: Var<f32>,
    pub device: Var<i64>,
    pub context: Var<i64>,
    pub on: Fin<bool>,
    pub efx: Var<bool>,
    pub slot: Var<i32>,
    pub reverb: Var<i32>,
    pub source: Fin<Arr<i32>>,
    pub buffers: Fin<Map<Str, Arr<i32>>>,
    pub last_one: Fin<Map<Str, i32>>,
    pub streams: Fin<Map<Str, Arr<Path>>>,
    pub rnd: Fin<Random>,
    pub incoming: Fin<Deque<Arr<Any>>>,
    pub loops: Fin<Map<Str, Ref<Loop>>>,
    pub last_played: Fin<Map<Str, i64>>,
    pub lx: Var<f64>,
    pub ly: Var<f64>,
    pub lz: Var<f64>,
    pub room: Var<f32>,
    pub room_now: Var<f32>,
    pub live: Fin<List<Ref<Stream>>>,
    pub reader: Var<Thread>,
    pub fx: Var<f64>,
    pub fz: Var<f64>,
    pub rx: Var<f64>,
    pub rz: Var<f64>,
    /// Plays a piece of music once: it swells up within so many seconds and ends when it is over. One of the recordings of that name is chosen, never the one
    /// heard last. Whatever the
    /// channel played before is cut off, so fade it first. Returns false if there is nothing to play.
    pub hidden_songs: Fin<Set<Str>>,
    pub preferences: Var<Path>,
}
impl rt::Obj for Audio {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 65, name: "engine.audio.Audio", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.source, to);
        rt::cycles::see(&self.buffers, to);
        rt::cycles::see(&self.last_one, to);
        rt::cycles::see(&self.streams, to);
        rt::cycles::see(&self.rnd, to);
        rt::cycles::see(&self.incoming, to);
        rt::cycles::see(&self.loops, to);
        rt::cycles::see(&self.last_played, to);
        rt::cycles::see(&self.live, to);
        rt::cycles::see(&self.reader, to);
        rt::cycles::see(&self.hidden_songs, to);
        rt::cycles::see(&self.preferences, to);
    }
}
#[allow(dead_code)]
impl Audio {
    pub const RATE: i32 = 44100;
    /// Pass false for a silent instance, used by tests.
    pub fn new(wanted: bool) -> Ref<Audio> {
        let it = Ref::<Audio>::alloc(); it.construct(wanted); it
    }
    pub fn construct(&self, wanted: bool) {
        self.master.set(0.8);
        self.effects.set(1.);
        self.music.set(0.55);
        Fin::init(&self.source, Arr::<i32>::new(40));
        Fin::init(&self.buffers, Map::new());
        Fin::init(&self.last_one, Map::new());
        Fin::init(&self.streams, Map::new());
        Fin::init(&self.rnd, Random::fresh());
        Fin::init(&self.incoming, Deque::new());
        Fin::init(&self.loops, Map::new());
        Fin::init(&self.last_played, Map::new());
        self.room_now.set(-1.);
        Fin::init(&self.live, List::new());
        self.fz.set(-1.);
        self.rx.set(1.);
        Fin::init(&self.hidden_songs, Set::new());
        let mut good: bool = false;
        if wanted {
            {
                let end = attempt(|| -> Flow<()> {
                    self.device.set(output::open());
                    if self.device.get() != 0 {
                        self.context.set(al::alc_create_context(self.device.get(), &Arr::NULL));
                        al::alc_make_context_current(self.context.get());
                        ();
                        for i in 0..self.source.len() { self.source.set(i, al::al_gen_sources()); }
                        al::al_distance_model(alc::AL_INVERSE_DISTANCE_CLAMPED);
                        good = al::al_get_error() == alc::AL_NO_ERROR;
                        if al::effects(self.device.get()) {
                            self.slot.set(al::al_gen_auxiliary_effect_slots());
                            self.reverb.set(al::al_gen_effects());
                            al::al_effecti(self.reverb.get(), alc::AL_EFFECT_TYPE, alc::AL_EFFECT_REVERB);
                            al::al_effectf(self.reverb.get(), alc::AL_REVERB_DECAY_TIME, 2.8);
                            al::al_effectf(self.reverb.get(), alc::AL_REVERB_GAIN, 0.5);
                            al::al_effectf(self.reverb.get(), alc::AL_REVERB_LATE_REVERB_GAIN, 1.6);
                            al::al_auxiliary_effect_sloti(self.slot.get(), alc::AL_EFFECTSLOT_EFFECT, self.reverb.get());
                            al::al_auxiliary_effect_slotf(self.slot.get(), alc::AL_EFFECTSLOT_GAIN, 0.);
                            self.efx.set(al::al_get_error() == alc::AL_NO_ERROR);
                            if self.efx.get() {
                                for s in self.source.iter() { al::al_source3i(s, alc::AL_AUXILIARY_SEND_FILTER, self.slot.get(), 0, alc::AL_FILTER_NULL); }
                            }
                        }
                        output::watch(self.device.get());
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => {}
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(t) => { Log::info(&cat!("no sound: ", t)); }
                }
            }
        }
        Fin::init(&self.on, good);
    }
    pub fn read(&self) {
        while !self.reader.peek().is_null() {
            let mut busy: bool = false;
            for s in self.live.look() { busy |= s.fill(); }
            if !busy {
                {
                    let end = attempt(|| -> Flow<()> {
                        sleep(20);
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end {
                        Ok(Flow::On) => {}
                        #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                        Err(e) if e.is(Catch::Only(ExKind::Interrupted)) => { return; }
                        Err(e) => e.throw(),
                    }
                }
            }
        }
    }
    /// Registers a mono sound (samples from -1 to 1). May be called from a worker thread; it becomes playable shortly after.
    pub fn define(&self, name: &Str, mono: &Arr<f32>) {
        let s: Arr<i16> = Arr::<i16>::new(mono.len());
        for i in 0..s.len() { s.set(i, (max(-1., min(1., mono[i])) * 32000.) as i32 as i16); }
        self.incoming.add(arr![Any::of(name.clone()), Any::of(s.clone()), Any::of(false)]);
    }
    /// Registers several takes of a mono sound; every time another one is played.
    pub fn define_2(&self, name: &Str, takes: &Arr<Arr<i16>>) { self.incoming.add(arr![Any::of(name.clone()), Any::of(takes.clone()), Any::of(false)]); }
    /// Registers one take with a rate of its own, such as speech.
    pub fn define_3(&self, name: &Str, mono: &Arr<i16>, rate: i32) {
        self.incoming.add(arr![Any::of(name.clone()), Any::of(mono.clone()), Any::of(false), Any::of(rate)]);
    }
    /// Registers long recordings (packed files) that are read while they play; one of them is chosen each time the loop starts anew.
    pub fn stream(&self, name: &Str, files: &Arr<Path>) { self.streams.put_quiet(name.clone(), files.clone()); }
    /// Is there a sound of this name? Those still on their way count too.
    pub fn knows(&self, name: &Str) -> bool { self.streams.contains_key(name) || !self.takes(name).is_null() }
    /// A name ending in _something falls back to the one without it.
    pub fn takes(&self, name: &Str) -> Arr<i32> {
        let b: Arr<i32> = self.buffers.get(name);
        if !b.is_null() { return b; }
        let i: i32 = name.last_index_of('_' as u16 as i32);
        if i > 0 { self.buffers.get(&name.substring_to(0, i)) } else { Arr::NULL }
    }
    /// Registers a stereo sound, left and right interleaved.
    pub fn define_stereo(&self, name: &Str, lr: &Arr<f32>) {
        let s: Arr<i16> = Arr::<i16>::new(lr.len());
        for i in 0..s.len() { s.set(i, (max(-1., min(1., lr[i])) * 32000.) as i32 as i16); }
        self.incoming.add(arr![Any::of(name.clone()), Any::of(s.clone()), Any::of(true)]);
    }
    /// Plays a sound at a place in the world.
    pub fn at_7(&self, name: &Str, x: f64, y: f64, z: f64, gain: f64, pitch: f64, from: f64) {
        self.at(name, x, y, z, gain, pitch);
        if from > 0.02 {
            let s: i32 = self.playing1(name);
            if s >= 0 { al::al_sourcef(s, alc::AL_SEC_OFFSET, from as f32); }
        }
    }
    /// How loud a track is right now: for music that has a place in the world.
    pub fn level(&self, channel: &Str, gain: f64) {
        let l: Ref<Loop> = self.loops.get(channel);
        if !l.is_null() && l.track.get() && l.want.get() > 0. {
            l.want.set(max(0.0021, gain) as f32);
            l.peak.set(max(l.peak.get(), l.want.get()));
        }
    }
    pub fn at(&self, name: &Str, x: f64, y: f64, z: f64, gain: f64, pitch: f64) {
        let dx: f64 = x - self.lx.get();
        let dy: f64 = y - self.ly.get();
        let dz: f64 = z - self.lz.get();
        let d2: f64 = dx * dx + dy * dy + dz * dz;
        if !self.on.get() || d2 > (70 * 70) as f64 { return; }
        self.play(name, dx as f32, dy as f32, dz as f32, false, gain, pitch);
    }
    /// Plays a sound without a position: menus, pick-ups, messages.
    pub fn ui(&self, name: &Str, gain: f64, pitch: f64) {
        if self.on.get() { self.play(name, 0., 0., 0., true, gain, pitch); }
    }
    pub fn play(&self, name: &Str, x: f32, y: f32, z: f32, flat: bool, gain: f64, pitch: f64) {
        let all: Arr<i32> = self.takes(name);
        if all.is_null() { return; }
        let mut one: i32 = 0;
        if all.len() > 1 {
            let before: i32 = self.last_one.get_or_default(name, -1);
            loop {
                one = self.rnd.next_int_below(all.len());
                if !(one == before) { break; }
            }
            self.last_one.put_quiet(name.clone(), one);
        }
        let b: i32 = all[one];
        let now: i64 = nano_time();
        let l: Option<i64> = self.last_played.get(name);
        if !l.is_none() && now - l.unwrap_or_else(|| rt::shared::null()) < 25000000 { return; }
        // the same sound twice at once only gets louder
        self.last_played.put_quiet(name.clone(), now);
        let mut s: i32 = -1;
        for q in self.source.iter() {
            if al::al_get_sourcei(q, alc::AL_SOURCE_STATE) != alc::AL_PLAYING {
                s = q;
                break;
            }
        }
        if s < 0 { return; }
        al::al_sourcei(s, alc::AL_BUFFER, b);
        al::al_sourcei(s, alc::AL_SOURCE_RELATIVE, alc::AL_TRUE);
        if flat { al::al_source3f(s, alc::AL_POSITION, 0., 0., 0.); } else {
            al::al_source3f(s, alc::AL_POSITION, (x as f64 * self.rx.get() + z as f64 * self.rz.get()) as f32, y,
                (x as f64 * -self.fx.get() - z as f64 * self.fz.get()) as f32);
        }
        al::al_sourcef(s, alc::AL_REFERENCE_DISTANCE, 4.);
        al::al_sourcef(s, alc::AL_ROLLOFF_FACTOR, if flat { 0. } else { 1.3 });
        al::al_sourcef(s, alc::AL_GAIN, min(1., gain * self.effects.get() as f64) as f32);
        al::al_sourcef(s, alc::AL_PITCH, max(0.3, min(3., pitch)) as f32);
        al::al_source_play(s);
    }
    /// The source that plays this sound (with only one take), or -1.
    pub fn playing1(&self, name: &Str) -> i32 {
        let b: Arr<i32> = if self.on.get() { self.buffers.get(name) } else { Arr::NULL };
        if !b.is_null() {
            for s in self.source.iter() {
                if al::al_get_sourcei(s, alc::AL_BUFFER) == b[0] && al::al_get_sourcei(s, alc::AL_SOURCE_STATE) == alc::AL_PLAYING { return s; }
            }
        }
        -1
    }
    /// A sound goes on, but its source has moved: somebody who talks while walking.
    pub fn move_(&self, name: &Str, x: f64, y: f64, z: f64) {
        let s: i32 = self.playing1(name);
        if s < 0 { return; }
        let dx: f64 = x - self.lx.get();
        let dz: f64 = z - self.lz.get();
        al::al_source3f(s, alc::AL_POSITION, (dx * self.rx.get() + dz * self.rz.get()) as f32, (y - self.ly.get()) as f32,
            (dx * -self.fx.get() - dz * self.fz.get()) as f32);
    }
    /// Cuts a sound off.
    pub fn stop(&self, name: &Str) {
        let s: i32 = self.playing1(name);
        if s >= 0 { al::al_source_stop(s); }
    }
    /// Where the listener stands, which way they look (yaw 0 is -z), and how much the space echoes (0 open air, 1 cave).
    pub fn listener(&self, x: f64, y: f64, z: f64, yaw: f64, echo: f64) {
        self.lx.set(x);
        self.ly.set(y);
        self.lz.set(z);
        self.fx.set(yaw.sin());
        self.fz.set(-yaw.cos());
        self.rx.set(yaw.cos());
        self.rz.set(yaw.sin());
        self.room.set(echo as f32);
    }
    /// Keeps a looping sound on a channel at a volume; it fades to the new volume and cross-fades when the sound changes.
    pub fn loop_(&self, channel: &Str, name: &Str, gain: f64, is_music: bool) {
        if !self.on.get() { return; }
        let l: Ref<Loop> = self.loops.compute_if_absent(channel.clone(), |k: &Str| {
            let n: Ref<Loop> = Loop::new();
            n.src.set(al::al_gen_sources());
            n.music.set(is_music);
            al::al_sourcei(n.src.get(), alc::AL_SOURCE_RELATIVE, alc::AL_TRUE);
            al::al_sourcei(n.src.get(), alc::AL_LOOPING, alc::AL_TRUE);
            return n.clone();
        });
        let files: Arr<Path> = self.streams.get(name);
        // after a long rest something else is played
        let again: bool = name.equals(&l.name.get()) && !files.is_null() && files.len() > 1 && gain > 0. && l.now.get() < 0.002 && l.rest.get() > 20.;
        if !name.equals(&l.name.get()) || again {
            if l.now.get() > 0.01 && !l.name.peek().is_null() {
                l.want.set(0.);
                return;
            }
            let all: Arr<i32> = if files.is_null() { self.takes(name) } else { Arr::NULL };
            if files.is_null() && all.is_null() { return; }
            self.stop_1(&l);
            al::al_sourcef(l.src.get(), alc::AL_GAIN, 0.);
            l.name.set(name.clone());
            l.rest.set(0.);
            if files.is_null() {
                al::al_sourcei(l.src.get(), alc::AL_LOOPING, alc::AL_TRUE);
                al::al_sourcei(l.src.get(), alc::AL_BUFFER, all[0]);
                al::al_source_play(l.src.get());
            } else {
                let mut one: i32 = self.rnd.next_int_below(files.len());
                if files.len() > 1 && one == l.one.get() { one = (one + 1) % files.len(); }
                l.one.set(one);
                al::al_sourcei(l.src.get(), alc::AL_LOOPING, alc::AL_FALSE);
                let s: Ref<Stream> = l.stream.put(Stream::new(&files[one]));
                {
                    let mut i: i32 = 0;
                    while i < s.all.len() {
                        s.free.add(s.all.put(i, al::al_gen_buffers()));
                        i += 1;
                    }
                }
                self.live.add(s.clone());
                if self.reader.peek().is_null() {
                    self.reader.set(Thread::new({
                        let this = me(self);
                        fun!(move || { this.read(); })
                    }, &s!("sound")));
                    ();
                    self.reader.peek().start();
                }
            }
        }
        l.want.set(gain as f32);
    }
    pub fn music_preferences(&self, file: &Path) {
        self.preferences.set(file.clone());
        self.hidden_songs.clear();
        {
            let end = attempt(|| -> Flow<()> {
                if Files::is_regular_file(file) { self.hidden_songs.add_all(&Files::read_all_lines(file)); }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(ex) if ex.is(Catch::Io) => { Log::info(&cat!("Cannot read music preferences: ", ex)); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn current_song(&self) -> Str {
        let l: Ref<Loop> = self.loops.get(&s!("music"));
        if l.is_null() || !l.track.get() || l.stream.peek().is_null() || l.want.get() <= 0.
            || self.left(&s!("music")) <= 0. { Str::NULL } else { l.stream.peek().path.get_file_name().to_str() }
    }
    pub fn hidden_songs(&self) -> bool { !self.hidden_songs.is_empty() }
    pub fn hide_song(&self, name: &Str) -> bool {
        let next: Set<Str> = Set::copy_sorted(&self.hidden_songs);
        if name.is_null() { next.clear(); } else { next.add(name.clone()); }
        {
            let end = attempt(|| -> Flow<()> {
                Files::create_directories(&self.preferences.peek().get_parent());
                Files::write_lines(&self.preferences.get(), &next.to_list());
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(ex) if ex.is(Catch::Io) => {
                    Log::info(&cat!("Cannot save music preferences: ", ex));
                    return false;
                }
                Err(e) => e.throw(),
            }
        }
        self.hidden_songs.clear();
        self.hidden_songs.add_all(&next.to_list());
        if !name.is_null() && name.equals(&self.current_song()) { self.fade(&s!("music"), 0.35); }
        true
    }
    pub fn playable(&self, files: &Arr<Path>) -> Arr<Path> {
        if files.is_null() || self.hidden_songs.is_empty() { return files.clone(); }
        List::of_arr(files).filter(|f: &Path| !self.hidden_songs.contains(&f.get_file_name().to_str())).to_arr()
    }
    pub fn track(&self, channel: &Str, name: &Str, gain: f64, in_: f64) -> bool {
        if !self.on.get() { return false; }
        let mut files: Arr<Path> = self.streams.get(name);
        if channel.equals(&s!("music")) { files = self.playable(&files); }
        if !files.is_null() && files.len() == 0 { return false; }
        let all: Arr<i32> = if files.is_null() { self.takes(name) } else { Arr::NULL };
        if files.is_null() && all.is_null() { return false; }
        let l: Ref<Loop> = self.loops.compute_if_absent(channel.clone(), |k: &Str| {
            let n: Ref<Loop> = Loop::new();
            n.src.set(al::al_gen_sources());
            n.music.set(true);
            al::al_sourcei(n.src.get(), alc::AL_SOURCE_RELATIVE, alc::AL_TRUE);
            return n.clone();
        });
        self.stop_1(&l);
        al::al_sourcei(l.src.get(), alc::AL_LOOPING, alc::AL_FALSE);
        al::al_sourcef(l.src.get(), alc::AL_GAIN, 0.);
        let same: bool = name.equals(&l.name.get());
        l.name.set(name.clone());
        l.track.set(true);
        l.now.set(0.);
        l.want.set(l.peak.put(gain as f32));
        l.speed.set(gain / max(0.05, in_));
        l.time.set(l.length.put(l.rest.put(0.)));
        if files.is_null() {
            let b: i32 = all[self.rnd.next_int_below(all.len())];
            l.length.set(al::al_get_bufferi(b, alc::AL_SIZE) as f64 / (al::al_get_bufferi(b, alc::AL_CHANNELS) as f64 * 2. * al::al_get_bufferi(b,
                alc::AL_FREQUENCY) as f64));
            al::al_sourcei(l.src.get(), alc::AL_BUFFER, b);
            al::al_source_play(l.src.get());
        } else {
            let mut one: i32 = self.rnd.next_int_below(files.len());
            if same && files.len() > 1 && one == l.one.get() { one = (one + 1 + self.rnd.next_int_below(files.len() - 1)) % files.len(); }
            l.one.set(one);
            let s: Ref<Stream> = Stream::new(&files[one]);
            s.once.set(true);
            l.stream.set(s.clone());
            {
                let mut i: i32 = 0;
                while i < s.all.len() {
                    s.free.add(s.all.put(i, al::al_gen_buffers()));
                    i += 1;
                }
            }
            self.live.add(s.clone());
            if self.reader.peek().is_null() {
                self.reader.set(Thread::new({
                    let this = me(self);
                    fun!(move || { this.read(); })
                }, &s!("sound")));
                ();
                self.reader.peek().start();
            }
        }
        true
    }
    /// Lets the track of a channel die away within so many seconds.
    pub fn fade(&self, channel: &Str, seconds: f64) {
        let l: Ref<Loop> = self.loops.get(channel);
        if l.is_null() || !l.track.get() || l.want.get() == 0. { return; }
        l.want.set(0.);
        l.speed.set(l.peak.get() as f64 / max(0.05, seconds));
    }
    /// Seconds until the track of a channel is over: 0 when nothing plays, and a large number while it is not known yet.
    pub fn left(&self, channel: &Str) -> f64 {
        let l: Ref<Loop> = self.loops.get(channel);
        if l.is_null() || !l.track.get() || l.name.peek().is_null() || l.length.get() < 0. { 0. } else if l.length.get() == 0. { 999. } else { max(0.01,
            l.length.get() - l.time.get()) }
    }
    pub fn stop_1(&self, l: &Ref<Loop>) {
        al::al_source_stop(l.src.get());
        if !l.stream.peek().is_null() {
            l.stream.peek().dead.set(true);
            self.live.remove(&l.stream.get());
            al::al_sourcei(l.src.get(), alc::AL_BUFFER, 0);
            for b in l.stream.peek().all.iter() { al::al_delete_buffers(b); }
            l.stream.set(Ref::NULL);
        }
        al::al_sourcei(l.src.get(), alc::AL_BUFFER, 0);
    }
    /// Which recording a channel plays, for tests: its name, or null while it is silent.
    pub fn playing(&self, channel: &Str) -> Str {
        let l: Ref<Loop> = self.loops.get(channel);
        if l.is_null() || l.now.get() < 0.01 { Str::NULL } else if l.stream.peek().is_null() { l.name.get() } else { l.stream.peek().path.get_file_name().to_str() }
    }
    /// Once per frame: uploads new sounds and moves the fades along.
    pub fn update(&self, dt: f64) {
        if !self.on.get() {
            self.incoming.clear();
            return;
        }
        output::tick(self.device.get());
        let until: i64 = nano_time() + 700000;
        while nano_time() < until {
            let o: Arr<Any> = self.incoming.poll();
            if o.is_null() { break; }
            let mut m: Arr<Arr<i16>> = Default::default();
            let all: Arr<Arr<i16>> = if o[1].bind_to(&mut m) { m.clone() } else { arr![o[1].clone().take::<Arr<i16>>()] };
            let b: Arr<i32> = Arr::<i32>::new(all.len());
            for i in 0..b.len() {
                b.set(i, al::al_gen_buffers());
                al::al_buffer_data(b[i], if o[2].clone().take::<bool>() { alc::AL_FORMAT_STEREO16 } else { alc::AL_FORMAT_MONO16 }, &all[i].clone(),
                    if o.len() > 3 { o[3].clone().take::<i32>() } else { Audio::RATE });
            }
            self.buffers.put_quiet(o[0].clone().take::<Str>(), b.clone());
        }
        al::al_listenerf(alc::AL_GAIN, self.master.get());
        for l in self.loops.values().iter() {
            l.now.set((l.now.get() as f64 + max(-dt * l.speed.get(), min(dt * l.speed.get(), (l.want.get() - l.now.get()) as f64))) as f32);
            let mut g: f32 = l.now.get() * (if l.music.get() { self.music.get() } else { self.effects.get() });
            if l.track.get() {
                let q: f32 = l.now.get() / l.peak.get();
                g *= q * (2. - q) * 0.5 + 0.5 * q;
            }
            al::al_sourcef(l.src.get(), alc::AL_GAIN, g);
            l.rest.set(if l.want.get() == 0. && l.now.get() < 0.002 { l.rest.get() + dt } else { 0. });
            let s: Ref<Stream> = l.stream.get();
            if !s.is_null() {
                for n in (1..=al::al_get_sourcei(l.src.get(), alc::AL_BUFFERS_PROCESSED)).rev() { s.free.add(al::al_source_unqueue_buffers(l.src.get())); }
                while !s.free.is_empty() {
                    let d: Arr<i16> = s.ready.poll();
                    if d.is_null() { break; }
                    let b: i32 = s.free.poll().unwrap_or_else(|| rt::shared::null());
                    al::al_buffer_data(b, if s.file.get().channels.get() == 2 { alc::AL_FORMAT_STEREO16 } else { alc::AL_FORMAT_MONO16 }, &d,
                        s.file.get().rate.get());
                    al::al_source_queue_buffers(l.src.get(), b);
                }
            }
            let st: i32 = al::al_get_sourcei(l.src.get(), alc::AL_SOURCE_STATE);
            if l.now.get() < 0.002 && l.want.get() == 0. {
                if st == alc::AL_PLAYING { al::al_source_pause(l.src.get()); }
            } else if st != alc::AL_PLAYING && (if s.is_null() { !l.track.get() } else { al::al_get_sourcei(l.src.get(),
                alc::AL_BUFFERS_QUEUED) > 0 }) { al::al_source_play(l.src.get()); }
            if l.track.get() && l.length.get() >= 0. {
                if st == alc::AL_PLAYING { l.time.add(dt); }
                if !s.is_null() && l.length.get() == 0. && !s.file.get().is_null() { l.length.set(s.file.get().samples.get() as f64 / s.file.get().rate.get() as f64); }
                let done: bool = if !s.is_null() {
                    s.dead.get() || s.over.get() && s.ready.is_empty() && al::al_get_sourcei(l.src.get(), alc::AL_BUFFERS_QUEUED) == 0
                } else { st == alc::AL_STOPPED };
                if done || l.want.get() == 0. && l.now.get() < 0.002 {
                    self.stop_1(&l);
                    l.length.set(-1.);
                    l.now.set(l.want.put(0.));
                }
            }
        }
        if self.efx.get() {
            let r: f32 = if self.room_now.get() < 0. { self.room.get() } else { self.room_now.get() + (self.room.get() - self.room_now.get()) * min(1.,
                dt * 2.) as f32 };
            if (r - self.room_now.get()).abs() as f64 > 0.004 { al::al_auxiliary_effect_slotf(self.slot.get(), alc::AL_EFFECTSLOT_GAIN, max(0., min(1., r))); }
            self.room_now.set(r);
        }
    }
    pub fn working(&self) -> bool { self.on.get() && al::al_get_error() == alc::AL_NO_ERROR }
    pub fn count(&self) -> i32 { self.buffers.size() }
    pub fn close(&self) {
        let r: Thread = self.reader.get();
        self.reader.set(Thread::NULL);
        if !r.is_null() { r.interrupt(); }
        if self.device.get() != 0 {
            output::forget();
            al::alc_make_context_current(0);
            if self.context.get() != 0 { al::alc_destroy_context(self.context.get()); }
            al::alc_close_device(self.device.get());
        }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Loop {
    pub src: Var<i32>,
    pub name: Var<Str>,
    pub want: Var<f32>,
    pub now: Var<f32>,
    pub music: Var<bool>,
    pub stream: Var<Ref<Stream>>,
    pub rest: Var<f64>,
    pub one: Var<i32>,
    /// A track is played once from its start to its end (see track): how loud at most, how fast it fades, how long it has played and how long it is.
    pub track: Var<bool>,
    pub peak: Var<f32>,
    pub speed: Var<f64>,
    pub time: Var<f64>,
    pub length: Var<f64>,
}
impl rt::Obj for Loop {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 66, name: "engine.audio.Audio$Loop", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.stream, to); }
}
#[allow(dead_code)]
impl Loop {
    pub fn new() -> Ref<Loop> {
        let it = Ref::<Loop>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.one.set(-1);
        self.peak.set(1.);
        self.speed.set(0.8);
    }
}

/// A long recording that is unpacked while it plays, by a thread of its own; it starts again at its end, unless it is to be heard once.
#[derive(Default)]
#[repr(C)]
pub struct Stream {
    pub file: Vol<Ref<Qoa>>,
    pub at: Var<i32>,
    pub dead: Vol<bool>,
    pub once: Vol<bool>,
    pub over: Vol<bool>,
    pub path: Fin<Path>,
    pub ready: Fin<Deque<Arr<i16>>>,
    pub free: Fin<Deque<i32>>,
    pub all: Fin<Arr<i32>>,
}
impl rt::Obj for Stream {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 67, name: "engine.audio.Audio$Stream", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        self.file.see(to);
        rt::cycles::see(&self.path, to);
        rt::cycles::see(&self.ready, to);
        rt::cycles::see(&self.free, to);
        rt::cycles::see(&self.all, to);
    }
}
#[allow(dead_code)]
impl Stream {
    pub fn new(p: &Path) -> Ref<Stream> {
        let it = Ref::<Stream>::alloc(); it.construct(p); it
    }
    pub fn construct(&self, p: &Path) {
        Fin::init(&self.ready, Deque::with_most(3));
        Fin::init(&self.free, Deque::new());
        Fin::init(&self.all, Arr::<i32>::new(5));
        Fin::init(&self.path, p.clone());
    }
    /// Unpacks the next half second if there is room for it.
    pub fn fill(&self) -> bool {
        if self.dead.get() || self.over.get() || self.ready.left() == 0 { return false; }
        {
            let end = attempt(|| -> Flow<bool> {
                if self.file.get().is_null() { self.file.set(Qoa::open(&Files::read_all_bytes(&self.path))); }
                let s: Arr<i16> = Arr::<i16>::new(Qoa::FRAME * 5 * self.file.get().channels.get());
                let mut n: i32 = 0;
                let mut end: bool = false;
                for i in 0..5 {
                    n += self.file.get().frame(self.at.get(), &s, n * self.file.get().channels.get());
                    if self.at.inc() + 1 >= self.file.get().frames() {
                        self.at.set(0);
                        end = true;
                        break;
                    }
                }
                if n > 0 {
                    self.ready.add(if n * self.file.get().channels.get() == s.len() { s.clone() } else { s.copy_of(n * self.file.get().channels.get()) });
                }
                if end && self.once.get() { self.over.set(true); }
                return Flow::Return(true);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Exception) => {
                    self.dead.set(true);
                    Log::info(&cat!("cannot play ", self.path, ": ", e));
                    return false;
                }
                Err(e) => e.throw(),
            }
        }
    }
}

