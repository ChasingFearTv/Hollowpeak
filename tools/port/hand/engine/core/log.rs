use crate::prelude::*;
use std::io::Write;
use std::sync::Mutex;

/// Console plus a log file, so a problem on the player's machine leaves a trace.
pub struct Log;
#[derive(Default)]
pub struct LogStatics {
    pub errors: Vol<i32>,
    out: Mutex<Option<std::fs::File>>,
}
static LOG_STATICS: rt::shared::Statics<LogStatics> = rt::shared::Statics::new();
impl Log {
    pub fn st() -> &'static LogStatics { LOG_STATICS.get(|_| {}) }
    pub fn open(f: &Path) {
        let p = f.to_absolute_path();
        let file = std::fs::create_dir_all(p.get_parent().real()).and_then(|_| std::fs::File::create(p.real()));
        match file {
            Ok(o) => *Log::st().out.lock().unwrap() = Some(o),
            Err(e) => { let _ = writeln!(std::io::stderr(), "no log file: {e}"); }
        }
    }
    fn line(s: &str) {
        if let Some(o) = &mut *Log::st().out.lock().unwrap() { let _ = o.write_all(format!("{s}\r\n").as_bytes()); }
    }
    pub fn info(s: &Str) {
        let _ = writeln!(std::io::stdout(), "{s}"); // nobody may be listening any more
        Log::line(s.as_str());
    }
    pub fn error(s: &Str, t: &Ex) {
        Log::st().errors.add(1);
        let mut l = format!("ERROR {s}");
        if !t.is_null() { l.push('\n'); l.push_str(&t.trace()); }
        let _ = writeln!(std::io::stderr(), "{l}");
        Log::line(&l);
    }
}
