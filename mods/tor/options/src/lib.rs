//! The Other Roles 4.8.0: the settings, the lobby and the main plugin.
#![allow(non_snake_case, non_upper_case_globals, clippy::all)]
pub mod client;
pub mod config;
pub mod distance;
pub mod holder;
pub mod lobby;
pub mod menu;
pub mod option;
pub mod overlay;
pub mod plugin;
pub mod start;
/// What has to exist before the patches go in.
pub fn start() {
    plugin::start();
    holder::load();
    distance::add();
}
