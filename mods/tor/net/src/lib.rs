//! The Other Roles 4.8.0: messages, who gets which role, exile, end of a round, the intro.
#![allow(non_snake_case, non_upper_case_globals, clippy::all)]
pub mod assign;
pub mod draft;
pub mod end;
pub mod exile;
pub mod intro;
pub mod rpc;
/// What has to exist before the patches go in.
pub fn start() { tor_data::RoleManagerSelectRolesPatch::playerRoleMap.set(tor::List_Tuple_u8_u8::new().0); }
