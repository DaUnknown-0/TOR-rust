//! The Other Roles 4.8.0: game modes, hats, colours, menus, chat commands, Submerged.
#![allow(non_snake_case, clippy::all)]
pub mod chat;
pub mod colors;
pub mod event;
pub mod hats;
pub mod hide;
pub mod menu;
pub mod prop;
pub mod readme;
pub mod submerged;
/// In the order of Main.cs, after the patches.
pub fn start() {
    menu::load_messages();
    colors::Load();
    hats::LoadHats();
    event::Load();
    submerged::Initialize();
    readme::load();
}
