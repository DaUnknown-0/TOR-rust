//! PlayerControlPatch.cs, third part: kills, deaths, reports, cooldowns, the flashlight.
use crate::tick::{promote_lawyer, promote_sidekick};
use tor_rules::prelude::*;
use d::HudManagerStartPatch as Buttons;
use DeadPlayer_CustomDeathReason as Reason;
use RPCProcedure_GhostInfoTypes as Told;

/// `role != null && role == p`
fn is(role: &Var<PlayerControl>, p: PlayerControl) -> bool { role.get().alive() && role.get() == p }
fn marked(all: &Var<List_PlayerControl>, p: PlayerControl) -> bool { let id = p.PlayerId(); all.get().own().any(|x| x.PlayerId() == id) }
pub fn hide_n_seek_of_the_game() -> bool { GameOptionsManager::Instance().currentGameOptions().GameMode() == GameModes::HideNSeek }
/// The Mini kills faster as a grown-up and slower before.
pub fn mini_factor() -> f32 { if is(&Mini::mini, me()) { if Mini::isGrownUp() { 0.66 } else { 2.0 } } else { 1.0 } }

patch! { WALK = PlayerPhysics::M_WalkPlayerTo, (this: PlayerPhysics, to: Vector2, tolerance: f32, speed: f32, plain: bool) -> (r: Obj); while { Mini::mini.get().alive() } prefix {
    let (p, mini, morphling, morphed) = (this.myPlayer(), Mini::mini.get(), Morphling::morphling.get(), Morphling::morphTimer.get() > 0.0);
    if Camouflager::camouflageTimer.get() <= 0.0 && !Helpers::MushroomSabotageActive() && (p == mini || morphling.alive() && p == morphling && Morphling::morphTarget.get() == mini && morphed) && !(mini == morphling && morphed) {
        p.Collider().set_offset(Vector2::new(0.0, -(Mini::growingProgress() + 1.0) * 0.5 * tor::Mini::defaultColliderOffset));
    }
    Run
} }

patch! { REPORT = PlayerControl::M_CmdReportDeadBody, (this: PlayerControl, target: NetworkedPlayerInfo);
    prefix {
        if d::HideNSeek::isHideNSeekGM.get() || d::PropHunt::isPropHuntGM.get() { return Skip; }
        Helpers::handleVampireBiteOnBodyReport();
        Run
    }
    postfix { reported(this, target); }
}
own_fn! { pub fn reported = call tor::BodyReportPatch::M_Postfix; (by: PlayerControl, target: NetworkedPlayerInfo) {
    // Medic or Detective report
    let own = |role: &Var<PlayerControl>| is(role, me()) && by.PlayerId() == role.get().PlayerId();
    let medic = own(&Medic::medic);
    if !(medic || own(&Detective::detective)) || !target.alive() { return; }
    let Some(dead) = history::dead(target.PlayerId()) else { return };
    let b = DeadPlayerBody::of(&dead);
    let killer = b.killerIfExisting.get();
    if !killer.alive() { return; }
    let past = ms_between(&utc_now(), &b.timeOfDeath.get());
    let msg = if medic { format!("Body Report: Killed {}s ago!", ((past / 1000.0) as f64).round_ties_even()) }
        else if past < Detective::reportNameDuration.get() * 1000.0 { format!("Body Report: The killer appears to be {}!", killer.Data().PlayerName()) }
        else if past < Detective::reportColorDuration.get() * 1000.0 { format!("Body Report: The killer appears to be a {} color!", if Helpers::isLighterColor(killer) { "lighter" } else { "darker" }) }
        else { "Body Report: The corpse is too old to gain information from!".to_string() };
    if AmongUsClient::Instance().AmClient() && HudManager::Instance().alive() {
        HudManager::Instance().Chat().AddChat(me(), &msg, true);
        tell_ghosts(Told::DetectiveOrMedicInfo, |w| w.Write_String(&msg));
    }
    if msg.to_lowercase().contains("who") { UnityTelemetry::Instance().SendWho(); }
} }

patch! { MURDER = PlayerControl::M_MurderPlayer, (this: PlayerControl, target: PlayerControl, flags: MurderResultFlags);
    prefix { before_murder(this, target); Run }
    postfix { murdered(this, target); }
}
own_fn! { pub fn before_murder = call tor::MurderPlayerPatch::M_Prefix; (killer: PlayerControl, target: PlayerControl) {
    // Allow everyone to murder players
    let data = killer.Data();
    d::MurderPlayerPatch::resetToCrewmate.set(!data.Role().IsImpostor());
    d::MurderPlayerPatch::resetToDead.set(data.IsDead());
    data.Role().set_TeamType(RoleTeamTypes::Impostor);
    data.set_IsDead(false);
} }
/// What every death brings along, by a kill or by the vote.
fn died(p: PlayerControl, reason: Reason, killer: PlayerControl) -> DeadPlayer {
    let dead = history::new_dead(p, utc_now(), reason, killer);
    d::GameHistory::deadPlayers.get().add(&dead);
    dead
}
/// Remove fake tasks when player dies
fn drop_tasks(p: PlayerControl) { if Helpers::hasFakeTasks(p) || p == Lawyer::lawyer.get() || p == Pursuer::pursuer.get() || p == Thief::thief.get() { Helpers::clearAllTasks(p); } }
/// The other one of the Lovers goes along.
fn lover_follows(p: PlayerControl, how: impl Fn(PlayerControl)) {
    let (a, b) = (Lovers::lover1.get(), Lovers::lover2.get());
    if !(a.alive() && p == a || b.alive() && p == b) { return; }
    let other = if p == a { b } else { a };
    if other.alive() && !other.Data().IsDead() && Lovers::bothDie.get() {
        how(other);
        GameHistory::overrideDeathReasonAndKiller(other, Reason::LoverSuicide, PlayerControl::NULL);
    }
}
fn sidekick_follows(p: PlayerControl) {
    let sidekick = Sidekick::sidekick.get();
    if Sidekick::promotesToJackal.get() && sidekick.alive() && !sidekick.Data().IsDead() && p == Jackal::jackal.get() && p == me() { promote_sidekick(); }
}
own_fn! { pub fn murdered = call tor::MurderPlayerPatch::M_Postfix; (killer: PlayerControl, target: PlayerControl) {
    let dead = died(target, Reason::Kill, killer);
    if d::MurderPlayerPatch::resetToCrewmate.get() { killer.Data().Role().set_TeamType(RoleTeamTypes::Crewmate); }
    if d::MurderPlayerPatch::resetToDead.get() { killer.Data().set_IsDead(true); }
    drop_tasks(target);
    // First kill (set before lover suicide)
    if d::TORMapOptions::firstKillName.get().to_string().is_empty() { d::TORMapOptions::firstKillName.set(target.Data().PlayerName()); }
    lover_follows(target, |other| other.MurderPlayer(other, MurderResultFlags::Succeeded));
    sidekick_follows(target);
    // Pursuer promotion trigger on murder (the host sends the call such that everyone recieves the update before a possible game End)
    if target == Lawyer::target.get() && AmongUsClient::Instance().AmHost() && Lawyer::lawyer.get().alive() { promote_lawyer(); }

    let (me, at) = (me(), target.transform().position());
    let seer = Seer::seer.get();
    if seer.alive() && (me == seer || Helpers::shouldShowGhostInfo()) && !seer.Data().IsDead() && seer != target && Seer::mode.get() <= 1 { Helpers::showFlash(rgba(42, 187, 245, 255), 1.0, Str::new("Seer Info: Someone Died")); }
    for places in [&Seer::deadBodyPositions, &Tracker::deadBodyPositions] { if !places.get().is_null() { places.get().add(&at); } }
    if !Medium::deadBodies.get().is_null() { List_Tuple_DeadPlayer_Vector3(Medium::futureDeadBodies.get()).add(&SoulBody::pair(dead.clone(), at)); }

    let own = |role: &Var<PlayerControl>| killer == me && is(role, me);
    if own(&BountyHunter::bountyHunter) {
        if target == BountyHunter::bounty.get() {
            me.SetKillTimer(BountyHunter::bountyKillCooldown.get());
            BountyHunter::bountyUpdateTimer.set(0.0); // Force bounty update
        } else { me.SetKillTimer(GameOptionsManager::Instance().currentNormalGameOptions().KillCooldown() + BountyHunter::punishmentTime.get()); }
    }
    // Mini Set Impostor Mini kill timer (Due to mini being a modifier, all "SetKillTimers" must have happened before this!)
    if own(&Mini::mini) { me.SetKillTimer(me.killTimer() * mini_factor()); }
    // the buttons of roles that kill in two ways wait together
    let button = |b: &Var<CustomButton>, new: &dyn Fn(&CustomButtonBody)| { let b = b.get(); if !b.is_null() { new(CustomButtonBody::of(&b)); } };
    if own(&Cleaner::cleaner) { button(&Buttons::cleanerCleanButton, &|b| b.Timer.set(me.killTimer())); }
    if Witch::triggerBothCooldowns.get() && own(&Witch::witch) { button(&Buttons::witchSpellButton, &|b| b.Timer.set(b.MaxTimer.get())); }
    if own(&Warlock::warlock) { button(&Buttons::warlockCurseButton, &|b| if me.killTimer() > b.Timer.get() { b.Timer.set(me.killTimer()); }); }
    if own(&Ninja::ninja) { button(&Buttons::ninjaButton, &|b| b.Timer.set(b.MaxTimer.get())); }

    if marked(&Bait::bait, target) {
        Bait::active.get().set(&dead, &(random_from(Bait::reportDelayMin.get() as i32, Bait::reportDelayMax.get() as i32 + 1) as f32));
        if Bait::showKillFlash.get() && killer == me { Helpers::showFlash(rgba(204, 102, 0, 255), 1.0, Str::new("")); }
    }
    if marked(&Bloody::bloody, target) {
        let (a, b) = (killer.PlayerId(), target.PlayerId());
        send(CustomRPC::Bloody, |w| { w.Write_Byte(a); w.Write_Byte(b); });
        RPCProcedure::bloody(a, b);
    }
    if marked(&Vip::vip, target) {
        let color = if !Vip::showColor.get() { YELLOW } else if target.Data().Role().IsImpostor() { Color::new(1.0, 0.0, 0.0, 1.0) }
            else if info::getRoleInfoForPlayer(target, false).own().to_vec().first().is_some_and(|i| RoleInfoBody::of(i).isNeutral.get()) { Color::new(0.0, 0.0, 1.0, 1.0) } else { WHITE };
        Helpers::showFlash(color, 1.5, Str::new(""));
    }
    if d::HideNSeek::isHideNSeekGM.get() {
        let mut n = 0.0;
        let corner = d::IntroCutsceneOnDestroyPatch::bottomLeft.get() + Vector3::new(-0.25, -0.25, 0.0);
        for p in players() {
            let Some(icon) = d::TORMapOptions::playerIcons.get().get(&p.PlayerId()) else { continue };
            if p.Data().Role().IsImpostor() { continue; }
            if p.Data().IsDead() || p.Data().Disconnected() { icon.gameObject().SetActive(false); }
            else { icon.transform().set_localPosition(corner + Vector3::new(n * 0.35, 0.0, 0.0)); n += 1.0; }
        }
    }
    // the Snitch sees nobody on the map who is dead
    let points = d::MapBehaviourPatch::herePoints.get();
    if is(&Snitch::snitch, me) && !points.is_null() {
        let id = target.PlayerId();
        if let Some(point) = points.get(&id) { destroy(point); points.remove(&id); }
    }
} }

patch! { COOLDOWN = PlayerControl::M_SetKillTimer, (this: PlayerControl, time: f32); prefix {
    if hide_n_seek_of_the_game() { return Run; }
    let kill = GameOptionsManager::Instance().currentNormalGameOptions().KillCooldown();
    if kill <= 0.0 { return Skip; }
    let most = kill * mini_factor() + if is(&BountyHunter::bountyHunter, me()) { BountyHunter::punishmentTime.get() } else { 0.0 };
    this.set_killTimer(time.clamp(0.0, most.max(0.0)));
    HudManager::Instance().KillButton().SetCoolDown(this.killTimer(), most);
    Skip
} }

patch! { ANIMATION = KillAnimation::M_CoPerformKill, (this: KillAnimation, source: PlayerControl, target: PlayerControl) -> (r: Obj); prefix {
    if d::KillAnimationCoPerformKillPatch::hideNextAnimation.get() { source = target; }
    d::KillAnimationCoPerformKillPatch::hideNextAnimation.set(false);
    Run
} }
patch! { MOVEMENT = KillAnimation::M_SetMovement, (source: PlayerControl, canMove: bool); while { Morphling::morphling.get().alive() }
    prefix {
        if source.Data().PlayerId() == Morphling::morphling.get().PlayerId() {
            let color: Color32 = source.cosmetics().currentBodySprite().BodySprite().material().GetColor("_BodyColor").into();
            if let Some(i) = Palette::PlayerColors().iter().position(|c| c == color) { d::KillAnimationSetMovementPatch::colorId.set(Some(i as i32)); }
        }
        Run
    }
    postfix {
        if let Some(i) = d::KillAnimationSetMovementPatch::colorId.get() { source.RawSetColor(i); }
        d::KillAnimationSetMovementPatch::colorId.set(None);
    }
}

patch! { EXILED = PlayerControl::M_Exiled, (this: PlayerControl); postfix { exiled(this); } }
own_fn! { pub fn exiled = call tor::ExilePlayerPatch::M_Postfix; (p: PlayerControl) {
    died(p, Reason::Exile, PlayerControl::NULL);
    drop_tasks(p);
    lover_follows(p, |other| other.Exiled());
    sidekick_follows(p);
    // Pursuer promotion trigger on exile & suicide (the host sends the call such that everyone recieves the update before a possible game End)
    let lawyer = Lawyer::lawyer.get();
    if !lawyer.alive() || p != Lawyer::target.get() { return; }
    let (guessed, prosecutor) = (Lawyer::targetWasGuessed.get(), Lawyer::isProsecutor.get());
    if AmongUsClient::Instance().AmHost() && (p != Jester::jester.get() && !prosecutor || guessed) { promote_lawyer(); }
    if guessed || prosecutor { return; }
    for role in [&Lawyer::lawyer, &Pursuer::pursuer] { if role.get().alive() { role.get().Exiled(); } }
    let id = lawyer.PlayerId();
    tell_ghosts(Told::DeathReasonAndKiller, |w| { w.Write_Byte(id); w.Write_Byte(Reason::LawyerSuicide.0 as u8); w.Write_Byte(id); });
    GameHistory::overrideDeathReasonAndKiller(lawyer, Reason::LawyerSuicide, lawyer);
} }

patch! { INVERT = PlayerPhysics::M_FixedUpdate, (this: PlayerPhysics); while { Invert::meetings.get() > 0 && !Invert::invert.get().own().is_empty() } postfix {
    if this.AmOwner() && marked(&Invert::invert, me()) && AmongUsClient::Instance().alive() && AmongUsClient::Instance().GameState() == InnerNetClient_GameStates::Started && !me().Data().IsDead() && GameData::Instance().alive() && this.myPlayer().CanMove() {
        this.body().set_velocity(this.body().velocity() * -1.0);
    }
} }
patch! { FLASHLIGHT = PlayerControl::M_IsFlashlightEnabled, (this: PlayerControl) -> (result: bool); prefix {
    if hide_n_seek_of_the_game() { return Run; }
    result = has_flashlight();
    Skip
} }
fn has_flashlight() -> bool { let l = Lighter::lighter.get(); !me().Data().IsDead() && l.alive() && is_me(l.PlayerId()) }
patch! { LIGHT = PlayerControl::M_AdjustLighting, (this: PlayerControl); prefix {
    if !this.alive() || !me().alive() || !Lighter::lighter.get().alive() { return Run; }
    let on = has_flashlight();
    this.SetFlashlightInputMethod();
    this.lightSource().SetupLightingForGameplay(on, Lighter::flashlightWidth.get(), this.TargetFlashlight().transform());
    Skip
} }
patch! { LEFT = GameData::M_HandleDisconnect_PlayerControl_DisconnectReasons, (this: GameData, player: PlayerControl, reason: DisconnectReasons); prefix {
    if MeetingHud::Instance().alive() { tor::MeetingHudPatch::swapperCheckAndReturnSwap(MeetingHud::Instance(), player.PlayerId()); }
    Run
} }
