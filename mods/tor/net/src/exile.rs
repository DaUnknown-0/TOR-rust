//! ExileControllerPatch.cs: what happens between the vote and the next round.
use tor_rules::prelude::*;
use tor::{ExileControllerWrapUpPatch as Net, DeadPlayer_CustomDeathReason as Death};
use TORMapOptions as options;

patch! { BEGIN = ExileController::M_BeginForGameplay, (this: ExileController, exiled: NetworkedPlayerInfo, tie: bool); prefix @FIRST { begin(exiled); Run } }
fn begin(exiled: NetworkedPlayerInfo) {
    let host = AmongUsClient::Instance().AmHost();
    // Shield, shift and erase go out from the host, so that they come in the same order for everybody
    let medic = Medic::medic.get();
    if medic.alive() && host && Medic::futureShielded.get().alive() && !medic.Data().IsDead() {
        let id = Medic::futureShielded.get().PlayerId();
        send(CustomRPC::MedicSetShielded, |w| w.Write_Byte(id));
        crate::rpc::medicSetShielded(id);
    }
    if Medic::usedShield.get() { Medic::meetingAfterShielding.set(true); } // has to be after the setting of the shield
    if Shifter::shifter.get().alive() && host && Shifter::futureShift.get().alive() {
        let id = Shifter::futureShift.get().PlayerId();
        send(CustomRPC::ShifterShift, |w| w.Write_Byte(id));
        crate::rpc::shifterShift(id);
    }
    Shifter::futureShift.clear();
    if Eraser::eraser.get().alive() && host {
        for target in Eraser::futureErased.get().to_vec() {
            let id = target.PlayerId();
            send(CustomRPC::ErasePlayerRoles, |w| w.Write_Byte(id));
            crate::rpc::erasePlayerRoles(id, true);
            Eraser::alreadyErased.get().add(&id);
        }
    }
    Eraser::futureErased.set(new());
    if Trickster::trickster.get().alive() && JackInTheBox::hasJackInTheBoxLimitReached() { JackInTheBox::convertToVents(); }
    Portal::meetingEndsUpdate();
    if host { spells(exiled); }
    Witch::futureSpelled.set(new());
    cameras_and_vents();
    EventUtility::meetingEndsUpdate();
}

/// The spells of the Witch come true.
fn spells(exiled: NetworkedPlayerInfo) {
    let witch = Witch::witch.get();
    if !witch.alive() || Witch::futureSpelled.get().is_null() { return; }
    let gone = exiled.live().map(|e| e.PlayerId());
    let (a, b) = (Lovers::lover1.get(), Lovers::lover2.get());
    let with_lover = || Lovers::existing() && Lovers::bothDie.get() && (a == witch || b == witch) && (gone == Some(a.PlayerId()) || gone == Some(b.PlayerId()));
    if gone.is_some() && Witch::witchVoteSavesTargets.get() && (gone == Some(witch.PlayerId()) || with_lover()) { return; }
    for target in Witch::futureSpelled.get().to_vec() {
        if !target.alive() || target.Data().IsDead() || Helpers::checkMuderAttempt(witch, target, true, false, false, false) != MurderAttemptResult::PerformKill { continue; }
        let (lawyer, client) = (Lawyer::lawyer.get(), Lawyer::target.get());
        // the Prosecutor wins right now
        if lawyer.alive() && client.alive() && Lawyer::isProsecutor.get() && gone == Some(client.PlayerId()) && (target == lawyer || target == Lovers::otherLover(lawyer)) { continue; }
        if target == client && lawyer.alive() {
            send(CustomRPC::LawyerPromotesToPursuer, |_| {});
            crate::rpc::lawyerPromotesToPursuer();
        }
        let id = target.PlayerId();
        send(CustomRPC::UncheckedExilePlayer, |w| w.Write_Byte(id));
        crate::rpc::uncheckedExilePlayer(id);
        tell_ghosts(RPCProcedure_GhostInfoTypes::DeathReasonAndKiller, |w| { w.Write_Byte(id); w.Write_Byte(Death::WitchExile.0 as u8); w.Write_Byte(witch.PlayerId()); });
        GameHistory::overrideDeathReasonAndKiller(target, Death::WitchExile, witch);
    }
}

/// The cameras and seals that the Security Guard placed appear.
fn cameras_and_vents() {
    let ship = d::MapUtilities::CachedShipStatus.get();
    let added = options::camerasToAdd.get().to_vec();
    if !added.is_empty() {
        let mut all: Vec<SurvCamera> = ship.AllCameras().iter().collect();
        for c in added {
            c.gameObject().SetActive(true);
            c.gameObject().get::<SpriteRenderer>().set_color(WHITE);
            all.push(c);
        }
        ship.set_AllCameras(Arr::refs(&all));
        options::camerasToAdd.set(new());
    }
    for vent in options::ventsToSeal.get().to_vec() {
        let mut animator = vent.get::<SpriteAnim>();
        vent.set_EnterVentAnim(AnimationClip::NULL);
        vent.set_ExitVentAnim(AnimationClip::NULL);
        let mut picture = if animator.alive() { SecurityGuard::getAnimatedVentSealedSprite() } else { SecurityGuard::getStaticVentSealedSprite() };
        let mut rend = vent.myRend();
        if Helpers::isFungle() {
            picture = SecurityGuard::getFungleVentSealedSprite();
            let part = vent.transform().GetChild(3);
            rend = part.get::<SpriteRenderer>();
            animator = part.get::<SpriteAnim>();
        }
        if animator.alive() { animator.Stop(); }
        rend.set_sprite(picture);
        if SubmergedCompatibility::IsSubmerged() {
            if vent.Id() == 0 { vent.myRend().set_sprite(SecurityGuard::getSubmergedCentralUpperSealedSprite()); }
            if vent.Id() == 14 { vent.myRend().set_sprite(SecurityGuard::getSubmergedCentralLowerSealedSprite()); }
        }
        rend.set_color(WHITE);
        vent.set_name(&format!("SealedVent_{}", vent.name()));
    }
    options::ventsToSeal.set(new());
}

fn thrown_out(screen: ExileController) -> PlayerControl { let p = screen.initData().networkedPlayer(); if p.alive() { p.Object() } else { PlayerControl::NULL } }
own_fn! { pub fn base = call tor::ExileControllerWrapUpPatch_BaseExileControllerPatch::M_Postfix; (screen: ExileController) { WrapUpPostfix(thrown_out(screen)) } }
own_fn! { pub fn airship = call tor::ExileControllerWrapUpPatch_AirshipExileControllerPatch::M_Postfix; (screen: AirshipExileController) { WrapUpPostfix(thrown_out(screen.up())) } }
patch! { WRAP_UP = ExileController::M_WrapUp, (this: ExileController); postfix { base(this); } }
patch! { AIRSHIP = AirshipExileController::M_WrapUpAndSpawn, (this: AirshipExileController) -> (result: Obj); postfix { airship(this); } }

// Submerged ends its cutscene and its choice of a floor only by destroying them
own_fn! { pub fn Prefix = call Net::M_Prefix; (obj: GameObject) {
    let name = if obj.alive() { obj.name().to_string() } else { return };
    if name.contains("FungleSecurity") { SurveillanceMinigamePatch::resetNightVision(); return; }
    if !SubmergedCompatibility::IsSubmerged() { return; }
    if name.contains("ExileCutscene") { WrapUpPostfix(thrown_out(obj.get::<ExileController>())); }
    else if name.contains("SpawnInMinigame") { after_spawn(); }
} }
patch! { DESTROYED = UObject::M_Destroy, (obj: UObject);
    while { !d::SurveillanceMinigamePatch::nightVisionOverlays.get().is_null() || SubmergedCompatibility::IsSubmerged() }
    prefix { Prefix(GameObject(obj.0)); Run }
}
fn after_spawn() { AntiTeleport::setPosition(); Chameleon::lastMoved.get().clear(); }

/// A soul where somebody died, for the Seer and the Medium.
fn soul(at: Vector3, picture: Sprite) -> SpriteRenderer {
    let g = GameObject::new();
    g.transform().set_position(Vector3::new(at.x, at.y, at.y / 1000.0 - 1.0));
    g.set_layer(5);
    let r = g.add::<SpriteRenderer>();
    on_elevator(g);
    r.set_sprite(picture);
    r
}

own_fn! { pub fn WrapUpPostfix = call Net::M_WrapUpPostfix; (exiled: PlayerControl) {
    let is = |p: PlayerControl| exiled.alive() && p.alive() && p.PlayerId() == exiled.PlayerId();
    let (lawyer, mini) = (Lawyer::lawyer.get(), Mini::mini.get());
    if is(Lawyer::target.get()) && lawyer.alive() && Lawyer::isProsecutor.get() && !lawyer.Data().IsDead() { Lawyer::triggerProsecutorWin.set(true); }
    else if is(mini) && !Mini::isGrownUp() && !mini.Data().Role().IsImpostor() && !info::getRoleInfoForPlayer(mini, true).own().any(|r| RoleInfoBody::of(r).isNeutral.get()) { Mini::triggerMiniLose.set(true); }
    else if is(Jester::jester.get()) { Jester::triggerJesterWin.set(true); }

    CustomButton::MeetingEndedUpdate();
    let kill_cooldown = GameOptionsManager::Instance().currentNormalGameOptions().KillCooldown();
    if mini.alive() && me() == mini && mini.Data().Role().IsImpostor() { mini.SetKillTimer(kill_cooldown * if Mini::isGrownUp() { 0.66 } else { 2.0 }); }

    // the souls of the Seer
    if !Seer::deadBodyPositions.get().is_null() && Seer::seer.get().alive() && me() == Seer::seer.get() && matches!(Seer::mode.get(), 0 | 2) {
        for at in Seer::deadBodyPositions.get().to_vec() {
            let r = soul(at, Seer::getSoulSprite());
            if Seer::limitSoulDuration.get() { lerp(HudManager::Instance(), Seer::soulDuration.get(), move |p| if r.alive() {
                let c = r.color();
                r.set_color(Color { a: (1.0 - p).clamp(0.0, 1.0), ..c });
                if p == 1.0 { destroy(r.gameObject()); }
            }); }
        }
        Seer::deadBodyPositions.set(new());
    }
    Tracker::deadBodyPositions.set(new());

    // the faces for the Arsonist move together
    if Arsonist::arsonist.get().alive() && Arsonist::arsonist.get() == me() {
        let mut seen = 0;
        for p in players() {
            let Some(icon) = d::TORMapOptions::playerIcons.get().own().get(&p.PlayerId()) else { continue };
            if p.Data().IsDead() || p.Data().Disconnected() { icon.gameObject().SetActive(false); }
            else { icon.transform().set_localPosition(d::IntroCutsceneOnDestroyPatch::bottomLeft.get() + Vector3::new(seen as f32 * 0.35, 0.0, 0.0)); seen += 1; }
        }
    }
    // does the Sheriff still exist?
    if Deputy::deputy.get().alive() { PlayerControlFixedUpdatePatch::deputyCheckPromotion(true); }
    if BountyHunter::bountyHunter.get().alive() && BountyHunter::bountyHunter.get() == me() { BountyHunter::bountyUpdateTimer.set(0.0); }

    // the souls of the Medium
    if Medium::medium.get().alive() && me() == Medium::medium.get() {
        for s in Medium::souls.get().to_vec() { destroy(s.gameObject()); }
        Medium::souls.set(new());
        let dead = Medium::futureDeadBodies.get();
        if !dead.is_null() {
            for body in List_Tuple_DeadPlayer_Vector3(dead.clone()).to_vec() { Medium::souls.get().add(&soul(SoulBody::of(&body).m_Item2.get(), Medium::getSoulSprite())); }
            Medium::deadBodies.set(dead);
            Medium::futureDeadBodies.set(List_Tuple_DeadPlayer_Vector3::new().0);
        }
    }
    after_spawn();
    if Invert::meetings.get() > 0 { Invert::meetings.set(Invert::meetings.get() - 1); }

    let traps = |on| for t in d::Trap::traps.get().to_vec() { TrapBody::of(&t).triggerable.set(on); };
    traps(false);
    lerp(HudManager::Instance(), kill_cooldown / 2.0 + 2.0, move |p| if p == 1.0 { traps(true); });
    if !Yoyo::markStaysOverMeeting.get() { Silhouette::clearSilhouettes(); }
} }

// the place of the AntiTeleport players, after they have chosen a spawn
patch! { SPAWNED = SpawnInMinigame::M_Close, (this: SpawnInMinigame); postfix { after_spawn(); } }

patch! { MESSAGE = TranslationController::M_GetString_StringNames_Array, (this: TranslationController, id: StringNames, parts: Arr<Obj>) -> (result: Str);
    while { ExileController::Instance().alive() }
    postfix { let _ = guard(|| {
        let screen = ExileController::Instance();
        // nobody was thrown out: the original ends here with an error that it swallows
        if screen.initData().is_null() || screen.initData().networkedPlayer().is_null() { return; }
        let player = screen.initData().networkedPlayer().Object();
        if !player.alive() { return; }
        if matches!(id, StringNames::ExileTextPN | StringNames::ExileTextSN | StringNames::ExileTextPP | StringNames::ExileTextSP) {
            let roles: Vec<String> = info::getRoleInfoForPlayer(player, false).to_vec().iter().map(|r| RoleInfoBody::of(r).name.get().to_string()).collect();
            result = Str::new(&format!("{} was The {}", player.Data().PlayerName(), roles.join(" ")));
        }
        // no number of impostors when the Jester wins
        if matches!(id, StringNames::ImpostorsRemainP | StringNames::ImpostorsRemainS) && Jester::jester.get().alive() && player == Jester::jester.get() { result = Str::new(""); }
        if Tiebreaker::isTiebreak.get() { result = Str::new(&format!("{result} (Tiebreaker)")); }
        Tiebreaker::isTiebreak.set(false);
    }); }
}
