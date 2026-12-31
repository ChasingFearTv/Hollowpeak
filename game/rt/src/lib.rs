//! The ground the game stands on: shared objects with cells inside, lists and tables that keep the order they always had, numbers, text and files.
//!
//! The game was written with objects that many others point to and change. Here such an object lies behind a counted pointer (`Ref`), and whatever can
//! change lies in a `Var`. Nobody ever holds a mutable reference to an object, so nothing has to be borrowed.
#![allow(clippy::missing_safety_doc, clippy::new_ret_no_self, clippy::should_implement_trait)]
pub mod arr;
pub mod buf;
pub mod ex;
pub mod files;
pub mod key;
pub mod list;
pub mod map;
pub mod num;
pub mod random;
pub mod regex;
pub mod shared;
pub mod streams;
pub mod text;
pub mod threads;

pub use arr::Arr;
pub use buf::Buf;
pub use ex::{Ex, Kind as ExKind, attempt, fail};
pub use files::{Files, Path};
pub use key::Key;
pub use list::{Deque, List};
pub use map::{Map, Set};
pub use num::*;
pub use random::Random;
pub use shared::{Class, Fin, Fun, Obj, Ref, Var, Vol};
pub use streams::{Input, Output};
pub use text::{Say, Str};
