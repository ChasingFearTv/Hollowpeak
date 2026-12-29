//! The same OpenAL Soft runtime as LWJGL. The audio thread owns its context and buffers.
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
#[derive(Default)]
pub struct Audio {
    tx: Option<SyncSender<(Cue, f32)>>,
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
            worker: Some(worker),
            mute: false,
        }
    }
    pub fn sound(&self, name: &'static str) {
        self.emit(Cue::Named(name), 0.65)
    }
    pub fn emit(&self, c: Cue, gain: f32) {
        if !self.mute
            && let Some(tx) = &self.tx
        {
            let _ = tx.try_send((c, gain));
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
fn name(r: &mut &[u8]) -> String {
    let n = u16::from_be_bytes(r[..2].try_into().unwrap()) as usize;
    let s = String::from_utf8_lossy(&r[2..n + 2]).into_owned();
    *r = &r[n + 2..];
    s
}
fn play(rx: Receiver<(Cue, f32)>) -> Result<(), Box<dyn std::error::Error>> {
    let dir = crate::paths::root().join("target");
    let bytes = std::fs::read(dir.join("effects.hp1"))?;
    let mut r = bytes.strip_prefix(b"HPEF").ok_or("bad effects bank")?;
    let map: Vec<_> = (0..256).map(|_| (name(&mut r), name(&mut r))).collect();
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
        while !r.is_empty() {
            let key = name(&mut r);
            let rate = i32::from_be_bytes(r[..4].try_into().unwrap());
            let len = u32::from_be_bytes(r[4..8].try_into().unwrap()) as usize * 2;
            let data = &r[8..8 + len];
            r = &r[8 + len..];
            let mut id = 0;
            buffers(1, &mut id);
            upload(id, 0x1101, data.as_ptr().cast(), data.len() as i32, rate);
            samples.entry(key).or_default().push(id);
        }
        let mut voices = [0; 24];
        sources(24, voices.as_mut_ptr());
        let mut index = 0;
        let mut error = err();
        for (cue, level) in rx {
            let key = match cue {
                Cue::Named(s) => s,
                Cue::Step(i) => &map[i as usize].0,
                Cue::Dig(i) => &map[i as usize].1,
            };
            if let Some(list) = samples.get_mut(key) {
                let v = voices[index % 24];
                index += 1;
                stop(v);
                set(v, 0x1009, list[0] as i32);
                list.rotate_left(1);
                gain(v, 0x100a, 0.8 * level);
                start(v);
                error |= err();
            }
        }
        free_sources(24, voices.as_ptr());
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
    for c in [
        Cue::Named("swing"),
        Cue::Step(1),
        Cue::Dig(3),
        Cue::Named("chest"),
        Cue::Named("door"),
        Cue::Named("door_open"),
    ] {
        tx.send((c, 0.)).unwrap()
    }
    drop(tx);
    play(rx).unwrap()
}
