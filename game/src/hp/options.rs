#[allow(unused_imports)]
use crate::prelude::*;

/// Player preferences besides graphics. Saved as plain text next to the graphics settings.
#[derive(Default)]
#[repr(C)]
pub struct Options {
    pub sensitivity: Var<f32>,
    pub master: Var<f32>,
    pub effects: Var<f32>,
    pub music: Var<f32>,
    pub voices: Var<f32>,
    pub ui_scale: Var<f32>,
    pub view: Var<f32>,
    // Spoken words.
    /// Metres from the hero to the camera in third person.
    pub invert_y: Var<bool>,
    pub auto_jump: Var<bool>,
    pub level_ups: Var<bool>,
    pub dismember: Var<bool>,
    pub show_fps: Var<bool>,
    pub shake: Var<bool>,
    pub remarks: Var<bool>,
    pub words: Var<bool>,
    pub first: Var<bool>,
    pub names: Var<bool>,
    pub blocks: Var<bool>,
    pub refill: Var<bool>,
    pub right_tool: Var<bool>,
    pub nearby: Var<bool>,
    pub quiet: Var<bool>,
    /// The hero has the new body, see Avatar; otherwise the old one.
    pub hero: Var<bool>,
    // The choices of a level-up open when the fight is over, otherwise only with L.
    // The hero says something now and then.
    // What people say is written above their heads.
    // Looking through the hero's own eyes.
    // A label names the block, plant or creature in sight and the tool it needs.
    // The land is made of blocks; otherwise it is smooth.
    // The hand is filled again from the bag.
    // Digging takes the right tool from the bar.
    // Crafting uses the chests nearby.
    /// Hearts, bars and slots fade while nothing happens.
    pub difficulty: Var<i32>,
    /// Keys that differ from the usual ones, see Key.
    pub keys: Var<Str>,
    /// The speaker or headset the sound goes to, "" for the system's usual one, see engine::audio::output.
    pub audio_device: Var<Str>,
}
impl rt::Obj for Options {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 329, name: "hp.Options", above: &[] };
}
/// What all of `Options` share.
#[derive(Default)]
pub struct OptionsStatics { pub DIFFICULTY: Fin<Arr<Str>>, }
static OPTIONS_STATICS: rt::shared::Statics<OptionsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Options {
    #[inline]
    pub fn st() -> &'static OptionsStatics { OPTIONS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static OptionsStatics) { Fin::init(&st.DIFFICULTY, arr![s!("Peaceful"), s!("Easy"), s!("Normal"), s!("Hard")]); }
    pub fn new() -> Ref<Options> {
        let it = Ref::<Options>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.sensitivity.set(1.);
        self.master.set(0.8);
        self.effects.set(1.);
        self.music.set(0.55);
        self.voices.set(1.);
        self.ui_scale.set(1.);
        self.view.set(3.9);
        self.auto_jump.set(true);
        self.level_ups.set(true);
        self.dismember.set(true);
        self.shake.set(true);
        self.remarks.set(true);
        self.words.set(true);
        self.names.set(true);
        self.blocks.set(true);
        self.refill.set(true);
        self.right_tool.set(true);
        self.nearby.set(true);
        self.quiet.set(false);
        self.hero.set(true);
        self.difficulty.set(2);
        self.keys.set(s!(""));
        self.audio_device.set(s!(""));
    }
    pub fn save(&self, f: &Path) { crate::hand::save(f, &self.fields(), "could not save options"); }
    /// Everything that is kept, under the names the files have always had.
    fn fields(&self) -> Vec<(&'static str, &dyn crate::hand::Setting)> {
        vec![("sensitivity", &self.sensitivity), ("master", &self.master), ("effects", &self.effects), ("music", &self.music), ("voices", &self.voices),
            ("uiScale", &self.ui_scale), ("view", &self.view), ("invertY", &self.invert_y), ("autoJump", &self.auto_jump), ("levelUps", &self.level_ups),
            ("dismember", &self.dismember), ("showFps", &self.show_fps), ("shake", &self.shake), ("remarks", &self.remarks), ("words", &self.words), ("first",
            &self.first), ("names", &self.names), ("blocks", &self.blocks), ("refill", &self.refill), ("rightTool", &self.right_tool), ("nearby",
            &self.nearby), ("quiet", &self.quiet), ("newBody", &self.hero), ("difficulty", &self.difficulty), ("keys", &self.keys), ("audioDevice",
            &self.audio_device)]
    }
    pub fn load(&self, f: &Path) {
        crate::hand::load(f, &self.fields(), "could not read options");
        // the sound is started after this
        crate::engine::audio::output::prefer(self.audio_device.peek().as_str());
    }
}

