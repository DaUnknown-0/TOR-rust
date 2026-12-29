//! Words of the .NET host that the mods also use on what now lives in Rust. With the types of the arguments in the text the host itself answers.
use crate::names::*;
use il2::{own_fn, thunk};

own_fn! { pub fn Joined = call "TorRust.Box|Joined"; (list: Managed) -> Str {
    if own::is(&list) { own::joined(&list).map_or(Str::NULL, |s| Str::new(&s)) } else { thunk!("call|TorRust.Box|Joined|object" => Str, &list => &Managed) }
} }
// The code of a function: there is none to read when it is one of Rust.
own_fn! { pub fn Code = call "TorRust.Box|Code"; (function: Managed) -> Str { if own::is(&function) { Str::NULL } else { thunk!("call|TorRust.Box|Code|object" => Str, &function => &Managed) } } }
