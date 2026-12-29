//! What every file here uses. The static fields are at `d::Sheriff::cooldown`, the settings at `o::sheriffCooldown`, the functions of a class
//! at `roles::Sheriff::clearAndReload()`.
pub use game::*;
pub use il2::own::Var;
pub use il2::{own, own_fn, prelude::*};
pub use tor::*;
pub use tor::CustomButton;
pub use tor_data::{self as d, body::*, names::{rgba, texts}, CustomOptionHolder as o, PlaceBody, PlayerRoleBody, SoulBody, TasksBody};
pub use crate::{during::lerp, history, info, picture, pictures, roles, step};
pub use il2::{every_frame, late_frame, patch};
// ours in place of the way over the texts
pub use crate::helpers as Helpers;
pub use crate::history::{GameHistory, HandleGuesser, MapUtilities, TORMapOptions};
pub use crate::roles::{Jester, Portalmaker, Mayor, Engineer, Godfather, Mafioso, Janitor, Sheriff, Deputy, Lighter, Detective, TimeMaster, Medic, Swapper, Lovers, Seer, Morphling, Camouflager, Hacker, Tracker, Vampire, Snitch, Jackal, Sidekick, Eraser, Spy, Trickster, Cleaner, Warlock, SecurityGuard, Arsonist, Guesser, BountyHunter, Vulture, Medium, Lawyer, Pursuer, Witch, Ninja, Thief, Trapper, Bomber, Yoyo, Bait, Bloody, AntiTeleport, Tiebreaker, Sunglasses, Mini, Vip, Invert, Chameleon, Armored, Shifter};

pub const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);
pub const GRAY: Color = Color::new(0.5, 0.5, 0.5, 1.0);
pub const YELLOW: Color = Color::new(1.0, 0.92156863, 0.015686275, 1.0);
/// Helpers.cs: a text in a colour
pub fn cs(c: Color, s: impl core::fmt::Display) -> String { let b = |f: f32| (f.clamp(0.0, 1.0) * 255.0) as u8; format!("<color=#{:02X}{:02X}{:02X}{:02X}>{s}</color>", b(c.r), b(c.g), b(c.b), b(c.a)) }

/// A setting as the rules read it.
pub trait Choice {
    /// getFloat()
    fn float(&self) -> f32;
    /// getBool()
    fn on(&self) -> bool { self.pick() > 0 }
    /// getSelection()
    fn pick(&self) -> i32;
    /// getQuantity()
    fn count(&self) -> i32 { self.pick() + 1 }
}
impl Choice for Var<CustomOption> {
    fn float(&self) -> f32 { float_of(&self.get()) }
    fn pick(&self) -> i32 { let o = self.get(); let o = CustomOptionBody::of(&o); o.selection.get() }
}
/// (float)selections[selection]
pub fn float_of(o: &CustomOption) -> f32 { let b = CustomOptionBody::of(o); let list = b.selections.get(); let v = list.own().get(b.selection.get() as usize); v.as_float().expect("the choice is no number") }
/// Mathf.RoundToInt: halves to the even number.
pub fn round(x: f32) -> i32 { x.round_ties_even() as i32 }
/// `new()`: an empty list or dictionary of the type that is asked for.
pub fn new<T: Empty>() -> T { T::empty() }

/// A picture of The Other Roles from the pack, loaded at the first use: `picture! { getButtonSprite = Net::M_getButtonSprite, buttonSprite, "ShieldButton.png", 115.0 }`.
#[macro_export]
macro_rules! picture { ($f:ident = $class:ident :: $m:ident, $field:ident, $file:literal, $ppu:literal) => {
    own_fn! { pub fn $f = call $class::$m; () -> Sprite {
        if !$field.get().alive() { $field.set($crate::pictures::load($file, $ppu)); }
        $field.get()
    } }
}; }

// ---------------------------------------------------------------------------------------------- what C# says in one word

/// PlayerControl.LocalPlayer
#[inline] pub fn me() -> PlayerControl { PlayerControl::LocalPlayer() }
/// foreach (PlayerControl p in PlayerControl.AllPlayerControls)
pub fn players() -> impl Iterator<Item = PlayerControl> { PlayerControl::AllPlayerControls().iter().collect::<Vec<_>>().into_iter() }
pub fn is_me(id: u8) -> bool { me().PlayerId() == id }
/// UnityEngine.Object.Destroy, nothing for what is gone already
pub fn destroy(o: impl Is<UObject>) { let o = o.up(); if o.alive() { UObject::Destroy(o) } }
/// What stands at the same place in most frames: written only when it is somewhere else.
pub fn stay_at(t: Transform, at: Vector3) { if engine::local_position(Obj(t.0)) != at { t.set_localPosition(at); } }
/// SetActive only when it changes something
pub fn stay_shown(g: GameObject, on: bool) { if engine::active_self(g) != on { g.SetActive(on); } }
/// The text of a label, written only when it is another one: every new text builds the letters again.
pub fn say(l: impl Is<TMP_Text>, text: &str) {
    let l: TMP_Text = l.up();
    if l.m_IsTextBackingStringDirty() || !l.m_text().units().iter().copied().eq(text.encode_utf16()) { l.set_text(text); }
}
/// The colour of a label, the same way.
pub fn say_in(l: impl Is<TMP_Text>, c: Color) { let l: TMP_Text = l.up(); if l.m_fontColor() != c { l.set_color(c); } }
/// One part of a longer routine: when it fails, the others still run, and the log says so five times.
#[macro_export]
macro_rules! step { ($name:literal, $body:expr) => {{ static COUNT: il2::hook::Count = il2::hook::Count::new(); COUNT.run(concat!(module_path!(), " ", $name), (), || { $body; }) }}; }
/// The picture of a button of the game, `UseButton.fastUseSettings[name].Image`
pub fn use_picture(name: ImageNames) -> Sprite { HudManager::Instance().UseButton().fastUseSettings().get(name).map_or(Sprite::NULL, |b| b.Image()) }
/// `if (arrow?.arrow != null) Destroy(arrow.arrow)`
pub fn destroy_arrow(a: &Arrow) { if !a.is_null() { destroy(ArrowBody::of(a).arrow.get()); } }
/// The faces of the other players in the corner of the screen are hidden.
pub fn hide_icons() { for (_, p) in d::TORMapOptions::playerIcons.get().to_vec() { if p.alive() && p.gameObject().alive() { p.gameObject().SetActive(false); } } }
/// `g.AddSubmergedComponent(ElevatorMover)`: on the map Submerged it goes along with the elevator. Nothing without that mod.
pub fn on_elevator(g: GameObject) { if SubmergedCompatibility::Loaded() { il2::thunk!("call|TheOtherRoles.SubmergedCompatibility|AddSubmergedComponent|UnityEngine.GameObject,string" => MonoBehaviour, g => GameObject, Str::new("ElevatorMover") => Str); } }
/// SoundEffectsManager.play(name)
pub fn sound(name: &str) { SoundEffectsManager::play(name, 0.8, false, false); }
/// DateTime.UtcNow. The mods read these fields as .NET values.
pub fn utc_now() -> Managed { il2::thunk!("sget|System.DateTime|UtcNow" => Managed) }
/// (float)(a - b).TotalMilliseconds
pub fn ms_between(a: &Managed, b: &Managed) -> f32 { let t = |x: &Managed| il2::thunk!("get|System.DateTime|Ticks" => i64, x => &Managed); ((t(a) - t(b)) as f64 / 10_000.0) as f32 }
/// a.AddMilliseconds(ms)
pub fn later(a: &Managed, ms: f64) -> Managed { il2::thunk!("call|System.DateTime|AddMilliseconds|double" => Managed, a => &Managed, ms => f64) }
/// TheOtherRoles.rnd: the one System.Random of The Other Roles, which its mods use as well.
pub fn random(n: i32) -> i32 { il2::thunk!("call|System.Random|Next|int" => i32, &d::TheOtherRoles::rnd.get() => &Managed, n => i32) }
/// rnd.Next(min, max): `max` never comes.
pub fn random_from(min: i32, max: i32) -> i32 { il2::thunk!("call|System.Random|Next|int,int" => i32, &d::TheOtherRoles::rnd.get() => &Managed, min => i32, max => i32) }
/// OrderBy(x => Guid.NewGuid())
pub fn shuffled<T>(mut v: Vec<T>) -> Vec<T> {
    use std::hash::{BuildHasher, RandomState};
    let by = RandomState::new();
    for i in (1..v.len()).rev() { v.swap(i, (by.hash_one(i) % (i as u64 + 1)) as usize); }
    v
}
pub fn random_unit() -> f64 { il2::thunk!("call|System.Random|NextDouble|" => f64, &d::TheOtherRoles::rnd.get() => &Managed) }
/// StartRpcImmediately on the channel of `who`, to everybody
pub fn send_as(who: PlayerControl, id: CustomRPC, write: impl FnOnce(MessageWriter)) {
    let c = AmongUsClient::Instance();
    let w = c.StartRpcImmediately(who.NetId(), id.0 as u8, SendOption::Reliable, -1);
    write(w);
    c.FinishRpcImmediately(w);
}
/// The same as the own player: what nearly every message of The Other Roles looks like.
pub fn send(id: CustomRPC, write: impl FnOnce(MessageWriter)) { send_as(me(), id, write) }
/// What the ghosts are told: a message with its kind behind the player.
pub fn tell_ghosts(kind: RPCProcedure_GhostInfoTypes, more: impl FnOnce(MessageWriter)) { send(CustomRPC::ShareGhostInfo, |w| { w.Write_Byte(me().PlayerId()); w.Write_Byte(kind.0 as u8); more(w); }) }
