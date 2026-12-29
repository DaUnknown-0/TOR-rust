//! ShipStatusPatch.cs, TransportationToolPatches.cs and four files with a single small patch: how far everybody sees, the tasks of a round,
//! ladders, zipline and platform.
use crate::death::hide_n_seek_of_the_game;
use tor_rules::prelude::*;
use d::{HideNSeek, Hunter, PropHunt, ShipStatusPatch as before};
use tor::{ShipStatusPatch as Net, TransportationToolPatches as Ways};

fn lerp_to(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t.clamp(0.0, 1.0) }
fn part_of(a: f32, b: f32, v: f32) -> f32 { if a == b { 0.0 } else { ((v - a) / (b - a)).clamp(0.0, 1.0) } }
fn settings() -> NormalGameOptionsV08 { GameOptionsManager::Instance().currentNormalGameOptions() }

own_fn! { pub fn GetNeutralLightRadius = call Net::M_GetNeutralLightRadius; (ship: ShipStatus, isImpostor: bool) -> f32 {
    if SubmergedCompatibility::IsSubmerged() { return SubmergedCompatibility::GetSubmergedNeutralLightRadius(isImpostor); }
    if isImpostor { return ship.MaxLightRadius() * settings().ImpostorLightMod(); }
    let power = MapUtilities::system::<SwitchSystem>(SystemTypes::Electrical);
    let on = if power.is_null() { 1.0 } else { power.Value() as f32 / 255.0 };
    lerp_to(ship.MinLightRadius(), ship.MaxLightRadius(), on) * settings().CrewLightMod()
} }
fn radius(ship: ShipStatus, player: NetworkedPlayerInfo) -> f32 {
    let (min, max) = (ship.MinLightRadius(), ship.MaxLightRadius());
    if PropHunt::isPropHuntGM.get() {
        if PropHunt::timerRunning.get() { return max * if me().Data().Role().IsImpostor() { PropHunt::hunterVision.get() } else { PropHunt::propVision.get() }; }
        let left = PropHunt::blackOutTimer.get();
        let far = max * PropHunt::propVision.get();
        return lerp_to(if PropHunt::propBecomesHunterWhenFound.get() { max * 0.25 } else { far }, far, if left > 0.0 && left < 1.0 { 1.0 - left } else { 0.0 });
    }
    let (id, hiding) = (player.PlayerId(), HideNSeek::isHideNSeekGM.get());
    let is = |role: &Var<PlayerControl>| role.get().live().is_some_and(|p| p.PlayerId() == id);
    let lit = || part_of(min, max, GetNeutralLightRadius(ship, false));
    // If player is a role which has Impostor vision
    if !(hiding && Hunter::lightActive.get().contains(&id)) && Helpers::hasImpVision(player) { return GetNeutralLightRadius(ship, true); }
    let r = if is(&Lighter::lighter) { lerp_to(max * Lighter::lighterModeLightsOffVision.get(), max * Lighter::lighterModeLightsOnVision.get(), lit()) }
        else if hiding && tor::Hunter::isLightActive(id) { return max * Hunter::lightVision.get(); }
        // If there is a Trickster with their ability active
        else if Trickster::trickster.get().alive() && Trickster::lightsOutTimer.get() > 0.0 {
            let (left, gone) = (Trickster::lightsOutTimer.get(), Trickster::lightsOutDuration.get() - Trickster::lightsOutTimer.get());
            let dark = if gone < 0.5 { gone * 2.0 } else if left < 0.5 { left * 2.0 } else { 1.0 }.clamp(0.0, 1.0);
            lerp_to(min, max, 1.0 - dark) * settings().CrewLightMod()
        }
        else if is(&Lawyer::lawyer) { return lerp_to(min, max * Lawyer::vision.get(), lit()); }
        else { GetNeutralLightRadius(ship, false) };
    if Sunglasses::sunglasses.get().own().any(|p| p.alive() && p.PlayerId() == id) { r * (1.0 - Sunglasses::vision.get() as f32 * 0.1) } else { r }
}
patch! { LIGHT = ShipStatus::M_CalculateLightRadius, (this: ShipStatus, player: NetworkedPlayerInfo) -> (result: f32); prefix {
    if hide_n_seek_of_the_game() || !Helpers::isFungle() && this.Systems().get(SystemTypes::Electrical).is_none() { return Run; }
    // no player or no role yet: full sight
    result = if player.alive() && player.Role().alive() { radius(this, player) } else { this.MaxLightRadius() };
    Skip
} }

patch! { NOBODY_LEFT = LogicGameFlowNormal::M_IsGameOverDueToDeath, (this: LogicGameFlowNormal) -> (result: bool); postfix { result = false; } }
patch! { TASKS = ShipStatus::M_Begin, (this: ShipStatus);
    prefix {
        let s = settings();
        let wanted = [s.NumCommonTasks(), s.NumShortTasks(), s.NumLongTasks()];
        for (var, n) in [&before::originalNumCommonTasksOption, &before::originalNumShortTasksOption, &before::originalNumLongTasksOption].iter().zip(wanted) { var.set(n); }
        let [common, short, long] = match d::TORMapOptions::gameMode.get() {
            CustomGamemodes::HideNSeek => [&o::hideNSeekCommonTasks, &o::hideNSeekShortTasks, &o::hideNSeekLongTasks].map(|c| round(c.float())),
            CustomGamemodes::PropHunt => wanted.map(|n| n.min(0)),
            _ => [wanted[0].min(this.CommonTasks().len() as i32), wanted[1].min(this.ShortTasks().len() as i32), wanted[2].min(this.LongTasks().len() as i32)],
        };
        s.set_NumCommonTasks(common);
        s.set_NumShortTasks(short);
        s.set_NumLongTasks(long);
        d::MapBehaviourPatch::VentNetworks.set(new());
        Run
    }
    // Restore original settings after the tasks have been selected
    postfix {
        let s = settings();
        s.set_NumCommonTasks(before::originalNumCommonTasksOption.get());
        s.set_NumShortTasks(before::originalNumShortTasksOption.get());
        s.set_NumLongTasks(before::originalNumLongTasksOption.get());
    }
}
own_fn! { pub fn resetVanillaSettings = call Net::M_resetVanillaSettings; () {
    let s = settings();
    s.set_ImpostorLightMod(before::originalNumImpVisionOption.get());
    s.set_CrewLightMod(before::originalNumCrewVisionOption.get());
    s.set_KillCooldown(before::originalNumKillCooldownOption.get());
} }

// ---------------------------------------------------------------------------------------------- ladder, zipline, platform
// Moving Plattform / Zipline / Ladders move the player out of bounds, thus we want to disable functions of the mod if the player is currently
// using one of these. The anti teleport position is saved before.

own_fn! { pub fn isUsingTransportation = call Ways::M_isUsingTransportation; (pc: PlayerControl) -> bool { pc.inMovingPlat() || pc.onLadder() } }
fn remember(p: PlayerControl) { if p == me() { AntiTeleport::position.set(p.transform().position()); } }
fn undisguised() -> bool { Camouflager::camouflageTimer.get() <= 0.0 && !Helpers::MushroomSabotageActive() }
/// Who the Morphling looks like, for him alone
fn morphed(p: PlayerControl, left: f32) -> Option<PlayerControl> { if p == Morphling::morphling.get() && Morphling::morphTimer.get() > left { Morphling::morphTarget.get().live() } else { None } }
fn wear_hat(p: PlayerControl, of: PlayerControl) { let f = of.Data().DefaultOutfit(); p.RawSetHat(f.HatId(), f.ColorId()); }

patch! { ZIPLINE = ZiplineBehaviour::M_Use_PlayerControl_Boolean, (this: ZiplineBehaviour, player: PlayerControl, fromTop: bool);
    prefix { remember(player); Run }
    postfix {
        // Fix camo
        lerp(this, if fromTop { this.downTravelTime() } else { this.upTravelTime() }, move |_| {
            let Some(hand) = this.playerIdHands().get(player.PlayerId()).filter(|h| h.alive()) else { return };
            if !undisguised() { return PlayerMaterial::SetColors(6, hand.handRenderer()); }
            let like = morphed(player, 0.0);
            hand.SetPlayerColor(like.unwrap_or(player).CurrentOutfit(), PlayerMaterial_MaskType::None, 1.0);
            if let Some(like) = like { wear_hat(player, like); } // Also set hat color, cause the line destroys it...
        });
    }
}
patch! { LADDER = PlayerPhysics::M_ClimbLadder, (this: PlayerPhysics, source: Ladder, climb: u8);
    prefix { remember(this.myPlayer()); Run }
    postfix { let p = this.myPlayer(); if p == Morphling::morphling.get() { lerp(this, 5.0, move |_| if undisguised() { if let Some(like) = morphed(p, 0.1) { wear_hat(p, like); } }); } }
}
patch! { PLATFORM = MovingPlatformBehaviour::M_UsePlatform, (this: MovingPlatformBehaviour, target: PlayerControl) -> (r: Obj); prefix { remember(target); Run } }

// ---------------------------------------------------------------------------------------------- PlayerPhysicsPatch.cs, DangerMeterPatch.cs, NameFix.cs

patch! { SMOOTH = PlayerPhysics::M_Awake, (this: PlayerPhysics); postfix { if this.body().alive() { this.body().set_interpolation(RigidbodyInterpolation2D::Interpolate); } } }
patch! { DANGER = DangerMeter::M_SetFirstNBarColors, (this: DangerMeter, bars: i32, color: Color); while { Tracker::tracker.get().alive() } prefix {
    if me() == Tracker::tracker.get() && this != HudManager::Instance().DangerMeter() { color = color.alpha(0.5); }
    Run
} }
patch! { NAME = AccountManager::M_RandomizeName, (this: AccountManager); prefix {
    let last = LegacySaveManager::lastPlayerName();
    if last.is_null() { return Run; }
    DataManager::Player().Customization().set_Name(last);
    this.accountTab().UpdateNameDisplay();
    Skip
} }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn between() {
        assert_eq!((lerp_to(1.0, 3.0, 0.5), lerp_to(1.0, 3.0, 2.0)), (2.0, 3.0));
        assert_eq!((part_of(1.0, 3.0, 2.0), part_of(1.0, 3.0, 9.0), part_of(2.0, 2.0, 2.0)), (0.5, 1.0, 0.0));
    }
}
