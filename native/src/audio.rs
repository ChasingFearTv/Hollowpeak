//! The same OpenAL Soft runtime as LWJGL. The audio thread owns its context and buffers.
use glam::Vec3;
use std::{
    collections::HashMap,
    ffi::{c_char, c_void},
    sync::mpsc::{Receiver, SyncSender, sync_channel},
};
#[derive(Clone, Copy)]
pub enum Cue {
    Named(&'static str),
    Step(u8),
    Dig(u8),
}
// Listener-relative one-shot positions are captured when an event is emitted.
// Long-lived/moving sources will need an explicit world-space audio scene.
type Event = (Cue, f32, Option<Vec3>);
fn relative_position(eye: Vec3, direction: Vec3, source: Vec3) -> Option<Vec3> {
    if !eye.is_finite() || !direction.is_finite() || !source.is_finite() { return None; }
    let forward = direction.normalize_or_zero();
    if forward == Vec3::ZERO { return None; }
    let right = forward.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
    let up = right.cross(forward);
    let delta = source - eye;
    let relative = Vec3::new(delta.dot(right), delta.dot(up), -delta.dot(forward));
    relative.is_finite().then_some(relative)
}
#[derive(Default)]
pub struct Audio {
    tx: Option<SyncSender<Event>>,
    listener: Option<(Vec3, Vec3)>,
    worker: Option<std::thread::JoinHandle<()>>,
    pub mute: bool,
}
impl Audio {
    pub fn start() -> Self {
        let (tx, rx) = sync_channel(48);
        let worker = std::thread::spawn(move || {
            if let Err(e) = play(rx) {
                eprintln!("Audio unavailable: {e}")
            }
        });
        Self {
            tx: Some(tx),
            listener: None,
            worker: Some(worker),
            mute: false,
        }
    }
    pub fn sound(&self, name: &'static str) {
        self.emit(Cue::Named(name), 0.65)
    }
    pub fn emit(&self, c: Cue, gain: f32) {
        self.send(c, gain, None);
    }
    pub fn listener(&mut self, eye: Vec3, direction: Vec3) {
        self.listener = Some((eye, direction));
    }
    pub fn at(&self, c: Cue, gain: f32, position: Vec3) {
        let relative = self.listener.and_then(|(eye, dir)| relative_position(eye, dir, position));
        self.send(c, gain, relative);
    }
    fn send(&self, c: Cue, gain: f32, position: Option<Vec3>) {
        if !self.mute && gain.is_finite()
            && let Some(tx) = &self.tx
        {
            let _ = tx.try_send((c, gain, position));
        }
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
fn play(rx: Receiver<Event>) -> Result<(), Box<dyn std::error::Error>> {
    let dir = crate::paths::root().join("target");
    let bytes = crate::audio_bank::read(std::fs::File::open(dir.join("effects.hp1"))?)?;
    let bank = crate::audio_bank::parse(&bytes)?;
    let map: Vec<_> = bank.map.iter().map(|&(step, dig)| (step.to_owned(), dig.to_owned())).collect();
    type Ptr = *mut c_void;
    // OpenAL 1.1 C ABI. All pointers refer to live arrays during calls.
    unsafe {
        let lib = libloading::Library::new(dir.join("OpenAL.dll"))?;
        macro_rules! al {($id:ident,($($a:ty),*) -> $b:ty)=>{lib.get::<unsafe extern "C" fn($($a),*)->$b>(stringify!($id).as_bytes())?}}
        let open = al!(alcOpenDevice,(*const c_char)->Ptr);
        let close = al!(alcCloseDevice,(Ptr)->i8);
        let create = al!(alcCreateContext,(Ptr,*const i32)->Ptr);
        let make = al!(alcMakeContextCurrent,(Ptr)->i8);
        let destroy = al!(alcDestroyContext,(Ptr)->());
        let buffers = al!(alGenBuffers,(i32,*mut u32)->());
        let upload = al!(alBufferData,(u32,i32,*const c_void,i32,i32)->());
        let sources = al!(alGenSources,(i32,*mut u32)->());
        let free_sources = al!(alDeleteSources,(i32,*const u32)->());
        let free_buffers = al!(alDeleteBuffers,(i32,*const u32)->());
        let set = al!(alSourcei,(u32,i32,i32)->());
        let gain = al!(alSourcef,(u32,i32,f32)->());
        let position = al!(alSource3f,(u32,i32,f32,f32,f32)->());
        let start = al!(alSourcePlay,(u32)->());
        let stop = al!(alSourceStop,(u32)->());
        let err = al!(alGetError,()->i32);
        let device = open(std::ptr::null());
        if device.is_null() {
            return Err("no audio device".into());
        }
        let context = create(device, std::ptr::null());
        if context.is_null() || make(context) == 0 {
            if !context.is_null() {
                destroy(context)
            }
            close(device);
            return Err("no context".into());
        }
        let mut samples = HashMap::<String, Vec<u32>>::new();
        let mut voices = [0; 24];
        // Any upload failure still releases the buffers and context below.
        let mut error = err();
        for sample in &bank.samples {
            if error != 0 { break; }
            let mut id = 0;
            buffers(1, &mut id);
            error |= err();
            if id != 0 {
                samples.entry(sample.name.to_owned()).or_default().push(id);
                if error == 0 {
                    upload(id, 0x1101, sample.pcm.as_ptr().cast(), sample.pcm.len() as i32, sample.rate);
                    error |= err();
                }
            } else if error == 0 { error = -1; }
        }
        // OpenAL owns its PCM copies; no reason to retain the export in RAM.
        drop(bank);
        drop(bytes);
        if error == 0 {
            sources(24, voices.as_mut_ptr());
            error |= err();
        }
        if error == 0 {
            let mut index = 0usize;
            for (cue, level, location) in rx {
                if !level.is_finite() { continue; }
                let key = match cue {
                    Cue::Named(s) => s,
                    Cue::Step(i) => &map[i as usize].0,
                    Cue::Dig(i) => &map[i as usize].1,
                };
                if let Some(list) = samples.get_mut(key) {
                    let v = voices[index];
                    index = (index + 1) % voices.len();
                    stop(v);
                    set(v, 0x1009, list[0] as i32);
                    list.rotate_left(1);
                    // Reset every voice on reuse so UI sounds never inherit
                    // positional attenuation from the preceding world sound.
                    set(v, 0x202, 1); // AL_SOURCE_RELATIVE
                    let p = location.unwrap_or(Vec3::ZERO);
                    position(v, 0x1004, p.x, p.y, p.z);
                    gain(v, 0x1020, 2.0); // AL_REFERENCE_DISTANCE
                    gain(v, 0x1021, if location.is_some() { 1.0 } else { 0.0 });
                    gain(v, 0x100a, 0.8 * level.clamp(0., 1.));
                    start(v);
                    error |= err();
                }
            }
        }
        for &voice in &voices {
            if voice != 0 { free_sources(1, &voice); }
        }
        for list in samples.values() {
            free_buffers(list.len() as i32, list.as_ptr());
        }
        make(std::ptr::null_mut());
        destroy(context);
        close(device);
        if error != 0 {
            return Err(format!("OpenAL error {error}").into());
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires Effects bank and OpenAL Soft null backend"]
fn original_samples() {
    let (tx, rx) = sync_channel(6);
    for (i, c) in [
        Cue::Named("swing"),
        Cue::Step(1),
        Cue::Dig(3),
        Cue::Named("chest"),
        Cue::Named("door"),
        Cue::Named("door_open"),
    ].into_iter().enumerate() {
        tx.send((c, 0., (i % 2 == 0).then_some(Vec3::new(1., 0., -2.)))).unwrap()
    }
    drop(tx);
    play(rx).unwrap()
}

#[test]
fn listener_relative_audio_axes_and_invalid_inputs() {
    let eye = Vec3::new(10., 20., 30.);
    assert_eq!(relative_position(eye, Vec3::NEG_Z, eye + Vec3::X), Some(Vec3::X));
    assert_eq!(relative_position(eye, Vec3::NEG_Z, eye + Vec3::NEG_Z), Some(Vec3::NEG_Z));
    assert_eq!(relative_position(eye, Vec3::X, eye + Vec3::Z), Some(Vec3::X));
    assert_eq!(relative_position(eye, Vec3::Y, eye + Vec3::Y), Some(Vec3::NEG_Z));
    assert!(relative_position(eye, Vec3::ZERO, eye).is_none());
    assert!(relative_position(eye, Vec3::X, Vec3::splat(f32::NAN)).is_none());
}
