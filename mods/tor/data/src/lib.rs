//! What The Other Roles knows: the static fields of every class with the values they start with, and the objects behind the handles.
//! `data::Sheriff::cooldown.get()`; the mods reach the same place as `tor::Sheriff::cooldown()`.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, clippy::all)]
/// The types of the fields. The modules here are named like the classes, so they are not imported beside them.
pub mod names {
    pub use game::*;
    pub use il2::prelude::*;
    pub use tor::*;
    pub use tor::CustomButton; // the game has one too
    /// new string[] { .. }
    pub fn texts(v: &[&str]) -> Array_Str { Array_Str::made(v.iter().map(|x| Str::new(x))) }
    /// Color32
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color { Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0) }
}
/// The static fields.
mod statics;
pub use statics::*;
/// What an object holds: `body::CustomButtonBody::of(&button).Timer.get()`.
#[path = "classes.rs"]
pub mod body;
mod pairs;
mod host_words;
pub use pairs::*;

/// Before anything else: the values C# gives the static fields, and those that need more than a value.
pub fn begin() {
    start();
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| (t.as_nanos() / 100) as i32);
    let random = |seed: i32| il2::thunk!("new|System.Random|int" => names::Managed, seed => i32);
    TheOtherRoles::rnd.set(random(seed));
    DebugManager::random.set(random(seed.wrapping_add(1)));
    CustomOptionHolder::blockedRolePairings.set(names::Dict_u8_Array_u8::new());
}
