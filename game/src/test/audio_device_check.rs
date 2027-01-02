#[allow(unused_imports)]
use crate::prelude::*;
use crate::engine::audio::output;
use crate::{al, alc};

/// Listing, switching and falling back between the speakers of this PC, without being heard: `--run AudioDeviceCheck`.
pub struct AudioDeviceCheck;
impl AudioDeviceCheck {
    fn check(ok: bool, what: &str) {
        Log::info(&Str::from(format!("{} {what}", if ok { "ok  " } else { "FAIL" })));
        if !ok { Ex::new(ExKind::Error).throw(); }
    }
    /// A few frames of the game's sound, silent.
    fn run_for(a: &Ref<Audio>, ms: i64) {
        for _ in 0..ms / 20 {
            a.update(0.02);
            sleep(20);
        }
    }
    fn state(a: &Ref<Audio>, channel: &str) -> i32 {
        al::al_get_sourcei(a.loops.get(&Str::from(channel.to_string())).src.get(), alc::AL_SOURCE_STATE)
    }
    fn goes_on(a: &Ref<Audio>, what: &str) {
        let before: f64 = a.loops.get(&s!("music")).time.get();
        AudioDeviceCheck::run_for(a, 600);
        AudioDeviceCheck::check(AudioDeviceCheck::state(a, "hum") == alc::AL_PLAYING, &format!("a looping sound goes on {what}"));
        AudioDeviceCheck::check(AudioDeviceCheck::state(a, "music") == alc::AL_PLAYING && a.loops.get(&s!("music")).time.get() > before + 0.3,
            &format!("music goes on {what}"));
        AudioDeviceCheck::check(al::al_get_error() == alc::AL_NO_ERROR, &format!("no OpenAL error {what}"));
    }

    pub fn main(_: &Arr<Str>) {
        let all: Vec<String> = output::devices();
        Log::info(&Str::from(format!("output devices: {:?}", all.iter().map(|n| output::label(n)).collect::<Vec<_>>())));
        if all.is_empty() {
            Log::info(&s!("no output device here, nothing to check"));
            return;
        }

        // the choice is kept with the options, and is known as soon as they are read
        let file: Path = crate::hand::temp_folder(&s!("hollowpeak-audio")).resolve(&s!("options.txt"));
        let o: Ref<Options> = Options::new();
        o.audio_device.set(Str::from(all[0].clone()));
        o.save(&file);
        output::prefer("");
        let read: Ref<Options> = Options::new();
        read.load(&file);
        AudioDeviceCheck::check(read.audio_device.peek().as_str() == all[0] && output::wanted() == all[0], "the choice is saved and read back");

        // a chosen device that is not there
        let gone: &str = "OpenAL Soft on No Such Speaker";
        output::prefer(gone);
        let a: Ref<Audio> = Audio::new(true);
        AudioDeviceCheck::check(a.on.get() && output::fallen_back() && !output::current(a.device.get()).is_empty(),
            "a missing device at start falls back to the system default");
        AudioDeviceCheck::check(output::wanted() == gone, "and the choice is not forgotten");
        a.master.set(0.);

        let tone: Arr<f32> = Arr::<f32>::new(Audio::RATE);
        for i in 0..tone.len() { tone.set(i, (i as f32 * 0.03).sin() * 0.1); }
        a.define(&s!("hum"), &tone);
        a.stream(&s!("song"), &arr![Gpu::st().res.get().resolve(&s!("sing")).resolve(&s!("g1_boots.qoa"))]);
        AudioDeviceCheck::run_for(&a, 100);
        a.loop_(&s!("hum"), &s!("hum"), 0.5, false);
        AudioDeviceCheck::check(a.track(&s!("music"), &s!("song"), 0.5, 0.1), "music starts");
        AudioDeviceCheck::run_for(&a, 600);

        AudioDeviceCheck::check(output::can_switch(), "this OpenAL moves between devices while running");
        for d in &all {
            let name: &str = output::label(d);
            AudioDeviceCheck::check(output::choose(a.device.get(), d) && output::current(a.device.get()) == *d && !output::fallen_back(),
                &format!("switched to {name}"));
            AudioDeviceCheck::goes_on(&a, &format!("on {name}"));
        }
        let now: String = output::current(a.device.get());
        AudioDeviceCheck::check(!output::choose(a.device.get(), gone) && output::current(a.device.get()) == now && output::failed(),
            "a device that cannot be opened is refused, and the sound stays");
        AudioDeviceCheck::goes_on(&a, "after that");
        AudioDeviceCheck::check(output::choose(a.device.get(), "") && output::wanted().is_empty() && !output::failed(), "back to the system default");
        AudioDeviceCheck::goes_on(&a, "on the system default");
        a.close();
        output::prefer("");
        Log::info(&s!("audio device check passed"));
    }
}
