//! The ground the game stands on: shared objects with cells inside, lists and tables that keep the order they always had, numbers, text and files.
//!
//! The game was written with objects that many others point to and change. Here such an object lies behind a counted pointer (`Ref`), and whatever can
//! change lies in a `Var`. Nobody ever holds a mutable reference to an object, so nothing has to be borrowed.
#![allow(clippy::missing_safety_doc, clippy::new_ret_no_self, clippy::should_implement_trait)]
pub mod any;
pub mod arr;
pub mod buf;
pub mod ex;
pub mod files;
pub mod heap;
pub mod census;
pub mod cycles;
pub mod key;
pub mod list;
pub mod map;
pub mod num;
pub mod random;
pub mod regex;
pub mod seg;
pub mod shared;
pub mod streams;
pub mod text;
pub mod threads;

pub use any::Any;
pub use arr::Arr;
pub use buf::Buf;
pub use ex::{Ex, Kind as ExKind, attempt, fail};
pub use files::{Files, Path};
pub use threads::quit;
pub use key::Key;
pub use list::{Deque, List};
pub use map::{Map, Set};
pub use num::*;
pub use random::Random;
pub use shared::{Class, Fin, Fun, Obj, Ref, Var, Vol, Weak};
pub use streams::{Input, Output};
pub use text::{Say, Str};
pub use threads::Task;

/// What the game calls by its short name.
pub mod names {
    pub use crate::any::Any;
    pub use crate::arr::Arr;
    pub use crate::buf::Buf;
    pub use crate::ex::{Catch, Ex, Flow, Kind as ExKind};
    pub use crate::files::{Files, Path};
    pub use crate::key::Key;
    pub use crate::list::{Deque, Heap, List, Walk};
    pub use crate::map::{Entry, Map, Set};
    pub use crate::random::Random;
    pub use crate::regex::{Matcher, Pattern};
    pub use crate::seg::{Crc, Floats, Ints, Seg, Shorts};
    pub use crate::shared::{Class, Fin, Fun, Obj, Ref, Statics, Var, Vol, Weak};
    pub use crate::streams::{Input, Output};
    pub use crate::text::{Str, Text};
    pub use crate::threads::{Count, Latch, Local, Monitor, Pool, Sema, Task, Thread};
    pub use crate::functions::*;
}
/// Functions the game calls by their short names.
pub mod functions {
    pub use crate::num::{
        bit_count, chance, clamp, clamp_f, clamp_i, compare, compare_f, compare_i, compare_l, floor_div, floor_div_l, floor_mod, floor_mod_l, highest_one_bit, hypot, ieee_remainder, max, min, rint, round, round_f,
        signum, trailing_zeros,
    };
    pub use crate::shared::me;
    pub use crate::text::{is_letter, is_letter_or_digit, is_upper, lower, parse_boolean, parse_double, parse_float, parse_int, parse_long, parse_radix, upper};
    pub use crate::threads::{current_time_millis, nano_time, sleep};
    pub use std::f64::consts::PI;
}
