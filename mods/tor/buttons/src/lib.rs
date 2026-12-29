//! The Other Roles 4.8.0: the buttons of the roles, the things they place, the sounds.
#![allow(non_snake_case, clippy::all)]
pub mod button;
pub mod list;
pub mod sounds;
pub mod things;

/// What has to exist before the patches go in.
pub fn start() { things::start(); }
