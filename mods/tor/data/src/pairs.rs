//! System.Tuple, with the names of the fields and of the properties.
use crate::names::*;
use il2::{own_class, own_fn};
macro_rules! pair { ($body:ident: $h:ident = $text:literal, $first:ident $a:ty, $second:ident $b:ty; $an:expr, $bn:expr) => {
    own_class! { pub struct $body: $h = $text { m_Item1: $a = $an, m_Item2: $b = $bn } }
    impl $body { pub fn pair(a: $a, b: $b) -> $h { let x = $body::default(); x.m_Item1.set(a); x.m_Item2.set(b); x.make() } }
    own_fn! { fn $first = get concat!($text, "|Item1"); (this: $h) -> $a { $body::of(&this).m_Item1.get() } }
    own_fn! { fn $second = get concat!($text, "|Item2"); (this: $h) -> $b { $body::of(&this).m_Item2.get() } }
}; }
pair! { TasksBody: Tuple_i32_i32 = "System.Tuple{int,int}", tasks_1 i32, tasks_2 i32; 0, 0 }
pair! { SoulBody: Tuple_DeadPlayer_Vector3 = "System.Tuple{TheOtherRoles.DeadPlayer,UnityEngine.Vector3}", soul_1 DeadPlayer, soul_2 Vector3; DeadPlayer::NULL, Vector3::ZERO }
pair! { PlayerRoleBody: Tuple_u8_u8 = "System.Tuple{byte,byte}", role_1 u8, role_2 u8; 0, 0 }
// GameHistory.localPlayerPositions: where the own player was, and whether he could move
pair! { PlaceBody: Tuple_Vector3_bool = "System.Tuple{UnityEngine.Vector3,bool}", place_1 Vector3, place_2 bool; Vector3::ZERO, false }
