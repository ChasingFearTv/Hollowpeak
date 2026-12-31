//! Failures that are thrown and caught, the way the game has always dealt with broken files and refused requests.
use crate::text::Str;
use std::panic::{AssertUnwindSafe, catch_unwind, panic_any, resume_unwind};
use std::sync::Once;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Anything that went wrong in the program itself.
    Runtime,
    NullPointer,
    Index,
    ClassCast,
    IllegalArgument,
    IllegalState,
    NumberFormat,
    Unsupported,
    UncheckedIo,
    Io,
    Eof,
    NoSuchFile,
    DataFormat,
    Interrupted,
    Error,
    Link,
}
impl Kind {
    /// Would `catch (k e)` catch this one?
    pub fn is(self, k: Catch) -> bool {
        use Kind::*;
        match k {
            Catch::Throwable => true,
            Catch::Exception => !matches!(self, Error | Link),
            Catch::Runtime => !matches!(self, Error | Link | Io | Eof | NoSuchFile | DataFormat | Interrupted),
            Catch::Io => matches!(self, Io | Eof | NoSuchFile),
            Catch::IllegalArgument => matches!(self, IllegalArgument | NumberFormat),
            Catch::Only(q) => self == q,
        }
    }
    pub fn name(self) -> &'static str {
        use Kind::*;
        match self {
            Runtime => "java.lang.RuntimeException",
            NullPointer => "java.lang.NullPointerException",
            Index => "java.lang.ArrayIndexOutOfBoundsException",
            ClassCast => "java.lang.ClassCastException",
            IllegalArgument => "java.lang.IllegalArgumentException",
            IllegalState => "java.lang.IllegalStateException",
            NumberFormat => "java.lang.NumberFormatException",
            Unsupported => "java.lang.UnsupportedOperationException",
            UncheckedIo => "java.io.UncheckedIOException",
            Io => "java.io.IOException",
            Eof => "java.io.EOFException",
            NoSuchFile => "java.nio.file.NoSuchFileException",
            DataFormat => "java.util.zip.DataFormatException",
            Interrupted => "java.lang.InterruptedException",
            Error => "java.lang.Error",
            Link => "java.lang.UnsatisfiedLinkError",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Catch {
    Throwable,
    Exception,
    Runtime,
    Io,
    IllegalArgument,
    Only(Kind),
}

/// Something that was thrown, or nothing.
#[derive(Clone, Default)]
pub struct Ex(Option<std::sync::Arc<In>>);
struct In {
    kind: Kind,
    text: Str,
    cause: Ex,
    also: std::sync::Mutex<Vec<Ex>>,
}
impl Ex {
    pub const NULL: Ex = Ex(None);
    pub fn new(kind: Kind) -> Ex {
        Ex::with(kind, Str::NULL, Ex(None))
    }
    pub fn text(kind: Kind, text: &Str) -> Ex {
        Ex::with(kind, text.clone(), Ex(None))
    }
    /// Without words of its own it says what its cause says.
    pub fn caused(kind: Kind, cause: &Ex) -> Ex {
        Ex::with(kind, cause.to_str(), cause.clone())
    }
    pub fn both(kind: Kind, text: &Str, cause: &Ex) -> Ex {
        Ex::with(kind, text.clone(), cause.clone())
    }
    fn with(kind: Kind, text: Str, cause: Ex) -> Ex {
        Ex(Some(std::sync::Arc::new(In { kind, text, cause, also: Default::default() })))
    }
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn of(&self) -> &In {
        match &self.0 {
            Some(e) => e,
            None => crate::shared::null(),
        }
    }
    pub fn kind(&self) -> Kind {
        self.of().kind
    }
    pub fn is(&self, k: Catch) -> bool {
        !self.is_null() && self.kind().is(k)
    }
    pub fn get_message(&self) -> Str {
        self.of().text.clone()
    }
    pub fn get_cause(&self) -> Ex {
        self.of().cause.clone()
    }
    pub fn add_suppressed(&self, e: &Ex) {
        self.of().also.lock().unwrap().push(e.clone());
    }
    pub fn to_str(&self) -> Str {
        let Some(e) = &self.0 else { return Str::lit("null") };
        if e.text.is_null() { Str::lit(e.kind.name()) } else { Str::from(format!("{}: {}", e.kind.name(), e.text)) }
    }
    /// Everything there is to say about it, for the log.
    pub fn trace(&self) -> String {
        let mut s = self.to_str().as_str().to_string();
        let e = self.of();
        for a in e.also.lock().unwrap().iter() {
            s += "\n\tSuppressed: ";
            s += &a.trace();
        }
        if !e.cause.is_null() {
            s += "\nCaused by: ";
            s += &e.cause.trace();
        }
        s
    }
    pub fn throw(self) -> ! {
        quiet();
        panic_any(self)
    }
}
impl PartialEq for Ex {
    fn eq(&self, o: &Ex) -> bool {
        match (&self.0, &o.0) {
            (None, None) => true,
            (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}
#[cold]
#[inline(never)]
pub fn fail(kind: Kind, text: &str) -> ! {
    Ex::text(kind, &Str::from(text)).throw()
}
/// Things thrown on purpose say nothing by themselves; a fault in the program tells where it happened.
pub fn quiet() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let was = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |i| {
            let loud = match i.payload().downcast_ref::<Ex>() {
                Some(e) => matches!(e.kind(), Kind::NullPointer | Kind::Index | Kind::ClassCast) && std::env::var_os("HP_TRACE").is_some(),
                None => true,
            };
            if loud {
                if let Some(e) = i.payload().downcast_ref::<Ex>() {
                    eprintln!("{}\n{}", e.to_str(), std::backtrace::Backtrace::force_capture());
                } else {
                    was(i)
                }
            }
        }));
    });
}
/// Runs it and gives what it threw, if it did.
pub fn attempt<R>(f: impl FnOnce() -> R) -> Result<R, Ex> {
    quiet();
    catch_unwind(AssertUnwindSafe(f)).map_err(|e| match e.downcast::<Ex>() {
        Ok(e) => *e,
        Err(e) => {
            let t = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()));
            match t {
                Some(t) => Ex::text(Kind::Runtime, &Str::from(t)),
                None => resume_unwind(e),
            }
        }
    })
}
/// How a piece of code inside of `attempt` ended: at its end, or by leaving for somewhere outside.
pub enum Flow<R> {
    On,
    Return(R),
    Break(u8),
    Continue(u8),
}
