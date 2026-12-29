//! RPC.cs: what the messages of The Other Roles do, and who reads them.
use tor_rules::prelude::*;
use TORMapOptions as options;
use tor::RPCProcedure as Net;
use tor::DeadPlayer_CustomDeathReason as Death;

type Seat = &'static Var<PlayerControl>;
type Crowd = &'static Var<List_PlayerControl>;
/// Every role one player has: whom it belongs to and how it is taken away. Order as in erasePlayerRoles.
static SEATS: [(RoleId, Seat, fn()); 40] = [
    (RoleId::Mayor, &Mayor::mayor, Mayor::clearAndReload), (RoleId::Portalmaker, &Portalmaker::portalmaker, Portalmaker::clearAndReload), (RoleId::Engineer, &Engineer::engineer, Engineer::clearAndReload),
    (RoleId::Sheriff, &Sheriff::sheriff, Sheriff::clearAndReload), (RoleId::Deputy, &Deputy::deputy, Deputy::clearAndReload), (RoleId::Lighter, &Lighter::lighter, Lighter::clearAndReload),
    (RoleId::Detective, &Detective::detective, Detective::clearAndReload), (RoleId::TimeMaster, &TimeMaster::timeMaster, TimeMaster::clearAndReload), (RoleId::Medic, &Medic::medic, Medic::clearAndReload),
    (RoleId::Shifter, &Shifter::shifter, Shifter::clearAndReload), (RoleId::Seer, &Seer::seer, Seer::clearAndReload), (RoleId::Hacker, &Hacker::hacker, Hacker::clearAndReload), (RoleId::Tracker, &Tracker::tracker, Tracker::clearAndReload),
    (RoleId::Snitch, &Snitch::snitch, Snitch::clearAndReload), (RoleId::Swapper, &Swapper::swapper, Swapper::clearAndReload), (RoleId::Spy, &Spy::spy, Spy::clearAndReload),
    (RoleId::SecurityGuard, &SecurityGuard::securityGuard, SecurityGuard::clearAndReload), (RoleId::Medium, &Medium::medium, Medium::clearAndReload), (RoleId::Trapper, &Trapper::trapper, Trapper::clearAndReload),
    (RoleId::Morphling, &Morphling::morphling, Morphling::clearAndReload), (RoleId::Camouflager, &Camouflager::camouflager, Camouflager::clearAndReload), (RoleId::Godfather, &Godfather::godfather, Godfather::clearAndReload),
    (RoleId::Mafioso, &Mafioso::mafioso, Mafioso::clearAndReload), (RoleId::Janitor, &Janitor::janitor, Janitor::clearAndReload), (RoleId::Vampire, &Vampire::vampire, Vampire::clearAndReload), (RoleId::Eraser, &Eraser::eraser, Eraser::clearAndReload),
    (RoleId::Trickster, &Trickster::trickster, Trickster::clearAndReload), (RoleId::Cleaner, &Cleaner::cleaner, Cleaner::clearAndReload), (RoleId::Warlock, &Warlock::warlock, Warlock::clearAndReload), (RoleId::Witch, &Witch::witch, Witch::clearAndReload),
    (RoleId::Ninja, &Ninja::ninja, Ninja::clearAndReload), (RoleId::Bomber, &Bomber::bomber, Bomber::clearAndReload), (RoleId::Yoyo, &Yoyo::yoyo, Yoyo::clearAndReload), (RoleId::Jester, &Jester::jester, Jester::clearAndReload),
    (RoleId::Arsonist, &Arsonist::arsonist, Arsonist::clearAndReload), (RoleId::BountyHunter, &BountyHunter::bountyHunter, BountyHunter::clearAndReload), (RoleId::Vulture, &Vulture::vulture, Vulture::clearAndReload),
    (RoleId::Lawyer, &Lawyer::lawyer, || Lawyer::clearAndReload(true)), (RoleId::Pursuer, &Pursuer::pursuer, Pursuer::clearAndReload), (RoleId::Thief, &Thief::thief, Thief::clearAndReload),
];
/// Roles whose holder is found elsewhere: the Jackals and the guessers.
static OTHER_SEATS: [(RoleId, Seat); 5] = [(RoleId::Jackal, &Jackal::jackal), (RoleId::Sidekick, &Sidekick::sidekick), (RoleId::EvilGuesser, &Guesser::evilGuesser), (RoleId::NiceGuesser, &Guesser::niceGuesser), (RoleId::Prosecutor, &Lawyer::lawyer)];
/// Modifiers that several players can have.
static CROWDS: [(RoleId, Crowd); 7] = [(RoleId::Bait, &Bait::bait), (RoleId::Bloody, &Bloody::bloody), (RoleId::AntiTeleport, &AntiTeleport::antiTeleport), (RoleId::Sunglasses, &Sunglasses::sunglasses), (RoleId::Vip, &Vip::vip), (RoleId::Invert, &Invert::invert), (RoleId::Chameleon, &Chameleon::chameleon)];

/// `list.RemoveAll(x => x.PlayerId == id)`
pub(crate) fn drop_player(list: &List_PlayerControl, id: u8) { for i in (0..list.len()).rev() { if list.own().get(i).PlayerId() == id { list.remove_at(i); } } }
fn is_id(id: u8) -> impl Fn(&PlayerControl) -> bool { move |p| p.PlayerId() == id }
/// The place in a message: two floats.
fn place(b: &Array_u8) -> Vector3 { let b = b.own().to_vec(); let f = |i: usize| f32::from_le_bytes(b[i..i + 4].try_into().unwrap()); Vector3::new(f(0), f(4), 0.0) }
fn flat(b: &Array_u8) -> Vector2 { let p = place(b); Vector2::new(p.x, p.y) }
fn bytes(r: MessageReader) -> Array_u8 { Array_u8::made(r.ReadBytesAndSize().iter()) }
/// The line with the role under the name of a player
fn clear_info(of: PlayerControl) { let t = of.cosmetics().nameText().transform().parent().FindChild("Info"); if t.alive() { let text = t.get::<TextMeshPro>(); if text.alive() { text.set_text(""); } } }
/// The screen turns blue while everybody runs back.
fn blue_screen(seconds: f32) {
    let s = HudManager::Instance().FullScreen();
    s.set_color(Color::new(0.0, 0.5, 0.8, 0.3));
    s.set_enabled(true);
    s.gameObject().SetActive(true);
    lerp(HudManager::Instance(), seconds, |p| if p == 1.0 { HudManager::Instance().FullScreen().set_enabled(false); });
}
fn run_back() {
    TimeMaster::isRewinding.set(true);
    if MapBehaviour::Instance().alive() { MapBehaviour::Instance().Close(); }
    if Minigame::Instance().alive() { Minigame::Instance().ForceClose(); }
    me().set_moveable(false);
}

// ---------------------------------------------------------------------------------------------- main controls

own_fn! { pub fn resetVariables = call Net::M_resetVariables; () {
    Garlic::clearGarlics();
    JackInTheBox::clearJackInTheBoxes();
    NinjaTrace::clearTraces();
    Silhouette::clearSilhouettes();
    Portal::clearPortals();
    Bloodytrail::resetSprites();
    Trap::clearTraps();
    options::clearAndReloadMapOptions();
    roles::clearAndReloadRoles();
    GameHistory::clearGameHistory();
    HudManagerStartPatch::setCustomButtonCooldowns();
    CustomButton::ReloadHotkeys();
    tor::TORMapOptions::reloadPluginOptions();
    Helpers::toggleZoom(true);
    d::GameStartManagerUpdatePatch::startingTimer.set(0.0);
    d::SurveillanceMinigamePatch::nightVisionOverlays.clear();
    EventUtility::clearAndReload();
    MapBehaviourPatch::clearAndReload();
    HudManagerUpdate::CloseSummary();
} }
own_fn! { pub fn HandleShareOptions = call Net::M_HandleShareOptions; (numberOfOptions: u8, reader: MessageReader) {
    if let Err(e) = guard(|| for i in 0..numberOfOptions {
        let id = reader.ReadPackedUInt32() as i32;
        let choice = reader.ReadPackedUInt32() as i32;
        let option = d::CustomOption::options.get().own().find(|o| CustomOptionBody::of(o).id.get() == id).expect("Sequence contains no matching element");
        option.updateSelection(choice, i == numberOfOptions - 1);
    }) { error!("Error while deserializing options: {e}"); }
} }
own_fn! { pub fn forceEnd = call Net::M_forceEnd; () {
    if AmongUsClient::Instance().GameState() != InnerNetClient_GameStates::Started { return; }
    for p in players() {
        if p.Data().Role().IsImpostor() { continue; }
        p.CoSetRole(RoleTypes::Crewmate, true);
        p.MurderPlayer(p, MurderResultFlags::Succeeded);
        p.Data().set_IsDead(true);
    }
} }
own_fn! { pub fn shareGamemode = call Net::M_shareGamemode; (gm: u8) {
    options::gameMode.set(CustomGamemodes(gm as i32));
    let buttons = d::LobbyViewSettingsPatch::currentButtons.get();
    if !buttons.is_null() { for b in buttons.to_vec() { if b.alive() { destroy(b.gameObject()); } } buttons.clear(); }
    let types = d::LobbyViewSettingsPatch::currentButtonTypes.get();
    if !types.is_null() { types.clear(); }
} }
own_fn! { pub fn stopStart = call Net::M_stopStart; (playerId: u8) {
    if !o::anyPlayerCanStopStart.on() { return; }
    SoundManager::Instance().StopSound(GameStartManager::Instance().gameStartSound());
    if !AmongUsClient::Instance().AmHost() { return; }
    GameStartManager::Instance().ResetStartState();
    me().RpcSendChat(&format!("{} stopped the game start!", Helpers::playerById(playerId).Data().PlayerName()));
} }
own_fn! { pub fn workaroundSetRoles = call Net::M_workaroundSetRoles; (numberOfRoles: u8, reader: MessageReader) {
    for _ in 0..numberOfRoles {
        let player = reader.ReadPackedUInt32() as u8;
        let role = reader.ReadPackedUInt32() as u8;
        if let Err(e) = guard(|| setRole(role, player)) { error!("Error while deserializing roles: {e}"); }
    }
} }
own_fn! { pub fn setRole = call Net::M_setRole; (roleId: u8, playerId: u8) {
    for p in players().filter(is_id(playerId)) {
        let role = RoleId(roleId as i32);
        if let Some(seat) = SEATS.iter().map(|s| (s.0, s.1)).chain(OTHER_SEATS).find(|s| s.0 == role) { seat.1.set(p); }
        if role == RoleId::Prosecutor { Lawyer::isProsecutor.set(true); }
        if AmongUsClient::Instance().AmHost() && Helpers::roleCanUseVents(p) && !p.Data().Role().IsImpostor() {
            p.RpcSetRole(RoleTypes::Engineer, false);
            p.CoSetRole(RoleTypes::Engineer, true);
        }
    }
} }
own_fn! { pub fn setModifier = call Net::M_setModifier; (modifierId: u8, playerId: u8, flag: u8) {
    let p = Helpers::playerById(playerId);
    match RoleId(modifierId as i32) {
        RoleId::Lover => if flag == 0 { Lovers::lover1.set(p) } else { Lovers::lover2.set(p) },
        RoleId::Tiebreaker => Tiebreaker::tiebreaker.set(p),
        RoleId::Mini => Mini::mini.set(p),
        RoleId::Armored => Armored::armored.set(p),
        RoleId::Shifter => Shifter::shifter.set(p),
        id => if let Some(c) = CROWDS.iter().find(|c| c.0 == id) { c.1.get().add(&p); }
    }
} }
own_fn! { pub fn versionHandshake = call Net::M_versionHandshake; (major: i32, minor: i32, build: i32, revision: i32, guid: Managed, clientId: i32) {
    // Version and id as texts: nobody but the lobby (GameStartManagerPatch) reads them
    let version = if revision < 0 { format!("{major}.{minor}.{build}") } else { format!("{major}.{minor}.{build}.{revision}") };
    d::GameStartManagerPatch::playerVersions.get().set(&clientId, &GameStartManagerPatch_PlayerVersion::new(&own::Value::text(Str::new(&version)), &guid));
} }
own_fn! { pub fn useUncheckedVent = call Net::M_useUncheckedVent; (ventId: i32, playerId: u8, isEnter: u8) {
    let p = Helpers::playerById(playerId);
    if !p.alive() { return; }
    // Fill dummy MessageReader and call MyPhysics.HandleRpc as the corountines cannot be accessed
    let reader = MessageReader::new();
    let b = game::bytes(&ventId.to_le_bytes());
    reader.set_Buffer(b);
    reader.set_Length(4);
    JackInTheBox::startAnimation(ventId);
    p.MyPhysics().HandleRpc(if isEnter != 0 { 19 } else { 20 }, reader);
} }
own_fn! { pub fn uncheckedMurderPlayer = call Net::M_uncheckedMurderPlayer; (sourceId: u8, targetId: u8, showAnimation: u8) {
    if AmongUsClient::Instance().GameState() != InnerNetClient_GameStates::Started { return; }
    let (source, target) = (Helpers::playerById(sourceId), Helpers::playerById(targetId));
    if !source.alive() || !target.alive() { return; }
    if showAnimation == 0 { d::KillAnimationCoPerformKillPatch::hideNextAnimation.set(true); }
    source.MurderPlayer(target, MurderResultFlags::Succeeded);
} }
own_fn! { pub fn uncheckedCmdReportDeadBody = call Net::M_uncheckedCmdReportDeadBody; (sourceId: u8, targetId: u8) {
    let source = Helpers::playerById(sourceId);
    let body = if targetId == u8::MAX { NetworkedPlayerInfo::NULL } else { Helpers::playerById(targetId).Data() };
    if source.alive() { source.ReportDeadBody(body); }
} }
own_fn! { pub fn uncheckedExilePlayer = call Net::M_uncheckedExilePlayer; (targetId: u8) { let p = Helpers::playerById(targetId); if p.alive() { p.Exiled(); } } }
own_fn! { pub fn dynamicMapOption = call Net::M_dynamicMapOption; (mapId: u8) { GameOptionsManager::Instance().currentNormalGameOptions().set_MapId(mapId); } }
own_fn! { pub fn setGameStarting = call Net::M_setGameStarting; () { d::GameStartManagerUpdatePatch::startingTimer.set(5.0); } }

// ---------------------------------------------------------------------------------------------- role functionality

own_fn! { pub fn engineerFixLights = call Net::M_engineerFixLights; () {
    let s = MapUtilities::system::<SwitchSystem>(SystemTypes::Electrical);
    s.set_ActualSwitches(s.ExpectedSwitches());
} }
own_fn! { pub fn engineerFixSubmergedOxygen = call Net::M_engineerFixSubmergedOxygen; () { SubmergedCompatibility::RepairOxygen(); } }
own_fn! { pub fn engineerUsedRepair = call Net::M_engineerUsedRepair; () {
    Engineer::remainingFixes.set(Engineer::remainingFixes.get() - 1);
    if Helpers::shouldShowGhostInfo() { Helpers::showFlash(Engineer::color.get(), 0.5, Str::new("Engineer Fix")); }
} }
own_fn! { pub fn cleanBody = call Net::M_cleanBody; (playerId: u8, cleaningPlayerId: u8) {
    let souls = List_Tuple_DeadPlayer_Vector3(Medium::futureDeadBodies.get());
    if !souls.is_null() {
        // C# breaks off here when the body is not in the list: then nothing below happens
        let soul = souls.own().find(|x| DeadPlayerBody::of(&SoulBody::of(x).m_Item1.get()).player.get().PlayerId() == playerId).expect("null reference: the body is not in futureDeadBodies");
        DeadPlayerBody::of(&SoulBody::of(&soul).m_Item1.get()).wasCleaned.set(true);
    }
    for b in UObject::find_all::<DeadBody>(false).iter() {
        if GameData::Instance().GetPlayerById(b.ParentId()).PlayerId() == playerId { UObject::Destroy(b.gameObject()); }
    }
    let vulture = Vulture::vulture.get();
    if vulture.alive() && cleaningPlayerId == vulture.PlayerId() {
        Vulture::eatenBodies.set(Vulture::eatenBodies.get() + 1);
        if Vulture::eatenBodies.get() == Vulture::vultureNumberToWin.get() { Vulture::triggerVultureWin.set(true); }
    }
} }
own_fn! { pub fn timeMasterRewindTime = call Net::M_timeMasterRewindTime; () {
    TimeMaster::shieldActive.set(false); // Shield is no longer active when rewinding
    SoundEffectsManager::stop("timemasterShield"); // Shield sound stopped when rewinding
    let master = TimeMaster::timeMaster.get();
    if master.alive() && master == me() { HudManagerStartPatch::resetTimeMasterButton(); }
    blue_screen(TimeMaster::rewindTime.get() / 2.0);
    if !master.alive() || me() == master { return; } // Time Master himself does not rewind
    run_back();
} }
own_fn! { pub fn timeMasterShield = call Net::M_timeMasterShield; () {
    TimeMaster::shieldActive.set(true);
    lerp(HudManager::Instance(), TimeMaster::shieldDuration.get(), |p| if p == 1.0 { TimeMaster::shieldActive.set(false); });
} }
own_fn! { pub fn medicSetShielded = call Net::M_medicSetShielded; (shieldedId: u8) {
    Medic::usedShield.set(true);
    Medic::shielded.set(Helpers::playerById(shieldedId));
    Medic::futureShielded.clear();
} }
own_fn! { pub fn shieldedMurderAttempt = call Net::M_shieldedMurderAttempt; () {
    let (shielded, medic) = (Medic::shielded.get(), Medic::medic.get());
    if !shielded.alive() || !medic.alive() { return; }
    let shown = shielded == me() && Medic::showAttemptToShielded.get() && (Medic::meetingAfterShielding.get() || !Medic::showShieldAfterMeeting.get()); // Dont show attempt, if shield is not shown yet
    if shown || medic == me() && Medic::showAttemptToMedic.get() || Helpers::shouldShowGhostInfo() { Helpers::showFlash(Palette::ImpostorRed(), 0.5, Str::new("Failed Murder Attempt on Shielded Player")); }
} }
own_fn! { pub fn shifterShift = call Net::M_shifterShift; (targetId: u8) {
    let old = Shifter::shifter.get();
    let p = Helpers::playerById(targetId);
    if !p.alive() || !old.alive() { return; }
    Shifter::futureShift.clear();
    Shifter::clearAndReload();
    // Suicide (exile) when impostor or impostor variants
    if (p.Data().Role().IsImpostor() || Helpers::isNeutral(p)) && !old.Data().IsDead() {
        old.Exiled();
        GameHistory::overrideDeathReasonAndKiller(old, Death::Shift, p);
        if old == Lawyer::target.get() && AmongUsClient::Instance().AmHost() && Lawyer::lawyer.get().alive() {
            send(CustomRPC::LawyerPromotesToPursuer, |_| ());
            lawyerPromotesToPursuer();
        }
        return;
    }
    Shifter::shiftRole(old, p, true);
    // Set cooldowns to max for both players
    if me() == old || me() == p { CustomButton::ResetAllCooldowns(); }
} }
own_fn! { pub fn swapperSwap = call Net::M_swapperSwap; (playerId1: u8, playerId2: u8) {
    if MeetingHud::Instance().alive() { Swapper::playerId1.set(playerId1); Swapper::playerId2.set(playerId2); }
} }
own_fn! { pub fn morphlingMorph = call Net::M_morphlingMorph; (playerId: u8) {
    let target = Helpers::playerById(playerId);
    let morphling = Morphling::morphling.get();
    if !morphling.alive() || !target.alive() { return; }
    Morphling::morphTimer.set(Morphling::duration.get());
    Morphling::morphTarget.set(target);
    if Camouflager::camouflageTimer.get() <= 0.0 {
        let l = target.Data().DefaultOutfit();
        Helpers::setLook(morphling, target.Data().PlayerName(), l.ColorId(), l.HatId(), l.VisorId(), l.SkinId(), l.PetId(), true);
    }
} }
fn grey(p: PlayerControl) { let e = Str::new(""); Helpers::setLook(p, e, 6, e, e, e, e, true); }
own_fn! { pub fn camouflagerCamouflage = call Net::M_camouflagerCamouflage; () {
    if !Camouflager::camouflager.get().alive() { return; }
    Camouflager::camouflageTimer.set(Camouflager::duration.get());
    if Helpers::MushroomSabotageActive() { return; } // Dont overwrite the fungle "camo"
    players().for_each(grey);
} }
own_fn! { pub fn vampireSetBitten = call Net::M_vampireSetBitten; (targetId: u8, performReset: u8) {
    if performReset != 0 { return Vampire::bitten.clear(); }
    if !Vampire::vampire.get().alive() { return; }
    for p in players().filter(is_id(targetId)) { if !p.Data().IsDead() { Vampire::bitten.set(p); } }
} }
own_fn! { pub fn placeGarlic = call Net::M_placeGarlic; (buff: Array_u8) { Garlic::new(flat(&buff)); } }
own_fn! { pub fn trackerUsedTracker = call Net::M_trackerUsedTracker; (targetId: u8) {
    Tracker::usedTracker.set(true);
    for p in players().filter(is_id(targetId)) { Tracker::tracked.set(p); }
} }
own_fn! { pub fn deputyUsedHandcuffs = call Net::M_deputyUsedHandcuffs; (targetId: u8) {
    Deputy::remainingHandcuffs.set(Deputy::remainingHandcuffs.get() - 1.0);
    Deputy::handcuffedPlayers.get().add(&targetId);
} }
own_fn! { pub fn deputyPromotes = call Net::M_deputyPromotes; () {
    let deputy = Deputy::deputy.get();
    if !deputy.alive() { return; } // Deputy should never be null here, but there appeared to be a race condition during testing, which was removed.
    Sheriff::replaceCurrentSheriff(deputy);
    Sheriff::formerDeputy.set(deputy);
    Deputy::deputy.clear(); // No clear and reload, as we need to keep the number of handcuffs left etc
} }
own_fn! { pub fn jackalCreatesSidekick = call Net::M_jackalCreatesSidekick; (targetId: u8) {
    let p = Helpers::playerById(targetId);
    if !p.alive() { return; }
    let lawyer = Lawyer::lawyer.get();
    if Lawyer::target.get() == p && Lawyer::isProsecutor.get() && lawyer.alive() && !lawyer.Data().IsDead() { Lawyer::isProsecutor.set(false); }
    if !Jackal::canCreateSidekickFromImpostor.get() && p.Data().Role().IsImpostor() { Jackal::fakeSidekick.set(p); }
    else {
        let spy = Spy::spy.get().alive() && p == Spy::spy.get();
        let impostor = p.Data().Role().IsImpostor(); // This can only be reached if impostors can be sidekicked.
        RoleManager::Instance().SetRole(p, RoleTypes::Crewmate);
        if p == Lawyer::lawyer.get() && Lawyer::target.get().alive() { clear_info(Lawyer::target.get()); }
        erasePlayerRoles(p.PlayerId(), true);
        Sidekick::sidekick.set(p);
        if p.PlayerId() == me().PlayerId() { me().set_moveable(true); }
        if spy || impostor { Sidekick::wasTeamRed.set(true); }
        Sidekick::wasSpy.set(spy);
        Sidekick::wasImpostor.set(impostor);
        if p == me() { sound("jackalSidekick"); }
        make_guesser(targetId);
    }
    Jackal::canCreateSidekick.set(false);
} }
/// "Sidekick is always a guesser" of the game mode
fn make_guesser(id: u8) { if HandleGuesser::isGuesserGm.get() && o::guesserGamemodeSidekickIsAlwaysGuesser.on() && !HandleGuesser::isGuesser(id) { setGuesserGm(id); } }
own_fn! { pub fn sidekickPromotes = call Net::M_sidekickPromotes; () {
    Jackal::removeCurrentJackal();
    Jackal::jackal.set(Sidekick::sidekick.get());
    Jackal::canCreateSidekick.set(Jackal::jackalPromotedFromSidekickCanCreateSidekick.get());
    Jackal::wasTeamRed.set(Sidekick::wasTeamRed.get());
    Jackal::wasSpy.set(Sidekick::wasSpy.get());
    Jackal::wasImpostor.set(Sidekick::wasImpostor.get());
    Sidekick::clearAndReload();
} }
own_fn! { pub fn erasePlayerRoles = call Net::M_erasePlayerRoles; (playerId: u8, ignoreModifier: bool) {
    let p = Helpers::playerById(playerId);
    if !p.alive() || !Helpers::canBeErased(p) { return; }
    let take = |ids: &[(RoleId, Seat, fn())]| for (_, seat, clear) in ids { if p == seat.get() { clear(); } };
    let (first, last) = SEATS.split_at(35); // the guessers and Jackals come behind the Arsonist
    take(first);
    if Guesser::isGuesser(p.PlayerId()) { Guesser::clear(p.PlayerId()); }
    if p == Jackal::jackal.get() { // Promote Sidekick and hence override the the Jackal or erase Jackal
        let sidekick = Sidekick::sidekick.get();
        if Sidekick::promotesToJackal.get() && sidekick.alive() && !sidekick.Data().IsDead() { sidekickPromotes(); } else { Jackal::clearAndReload(); }
    }
    if p == Sidekick::sidekick.get() { Sidekick::clearAndReload(); }
    take(last);
    if ignoreModifier { return; }
    if p == Lovers::lover1.get() || p == Lovers::lover2.get() { Lovers::clearAndReload(); } // The whole Lover couple is being erased
    for (_, crowd) in &CROWDS { drop_player(&crowd.get(), p.PlayerId()); }
    if p == Tiebreaker::tiebreaker.get() { Tiebreaker::clearAndReload(); }
    if p == Mini::mini.get() { Mini::clearAndReload(); }
    if p == Armored::armored.get() { Armored::clearAndReload(); }
} }
fn remember(list: Crowd, id: u8) {
    let p = Helpers::playerById(id);
    if list.get().is_null() { list.set(new()); }
    if p.alive() { list.get().add(&p); }
}
own_fn! { pub fn setFutureErased = call Net::M_setFutureErased; (playerId: u8) { remember(&Eraser::futureErased, playerId); } }
own_fn! { pub fn setFutureShifted = call Net::M_setFutureShifted; (playerId: u8) { Shifter::futureShift.set(Helpers::playerById(playerId)); } }
own_fn! { pub fn setFutureShielded = call Net::M_setFutureShielded; (playerId: u8) { Medic::futureShielded.set(Helpers::playerById(playerId)); Medic::usedShield.set(true); } }
own_fn! { pub fn setFutureSpelled = call Net::M_setFutureSpelled; (playerId: u8) { remember(&Witch::futureSpelled, playerId); } }
own_fn! { pub fn placeNinjaTrace = call Net::M_placeNinjaTrace; (buff: Array_u8) {
    NinjaTrace::new(flat(&buff), Ninja::traceTime.get());
    if me() != Ninja::ninja.get() { Ninja::ninjaMarked.clear(); }
} }
own_fn! { pub fn setInvisible = call Net::M_setInvisible; (playerId: u8, flag: u8) {
    let target = Helpers::playerById(playerId);
    if !target.alive() { return; }
    let c = target.cosmetics();
    let text = c.colorBlindText();
    let look = |body: Color, shown: bool, alpha: f32| { c.currentBodySprite().BodySprite().set_color(body); text.gameObject().SetActive(shown); text.set_color(text.color().alpha(alpha)); };
    if flag == u8::MAX {
        look(WHITE, DataManager::Settings().Accessibility().ColorBlindMode(), 1.0);
        if Camouflager::camouflageTimer.get() <= 0.0 && !Helpers::MushroomSabotageActive() { Helpers::setDefaultLook(target, true); }
        Ninja::isInvisble.set(false);
        return;
    }
    grey(target);
    let a = if me().Data().Role().IsImpostor() || me().Data().IsDead() { 0.1 } else { 0.0 };
    look(Color::new(0.0, 0.0, 0.0, a), false, a);
    Ninja::invisibleTimer.set(Ninja::invisibleDuration.get());
    Ninja::isInvisble.set(true);
} }
own_fn! { pub fn placePortal = call Net::M_placePortal; (buff: Array_u8) { Portal::new(flat(&buff)); } }
own_fn! { pub fn usePortal = call Net::M_usePortal; (playerId: u8, exit: u8) { Portal::startTeleport(playerId, exit); } }
own_fn! { pub fn placeJackInTheBox = call Net::M_placeJackInTheBox; (buff: Array_u8) { JackInTheBox::new(flat(&buff)); } }
own_fn! { pub fn lightsOut = call Net::M_lightsOut; () {
    Trickster::lightsOutTimer.set(Trickster::lightsOutDuration.get());
    // If the local player is impostor indicate lights out
    if Helpers::hasImpVision(GameData::Instance().GetPlayerById(me().PlayerId())) { CustomMessage::new("Lights are out", Trickster::lightsOutDuration.get()); }
} }
own_fn! { pub fn placeCamera = call Net::M_placeCamera; (buff: Array_u8) {
    let model = UObject::find::<SurvCamera>(false);
    if !model.alive() { return; } // Mira HQ
    SecurityGuard::remainingScrews.set(SecurityGuard::remainingScrews.get() - SecurityGuard::camPrice.get());
    SecurityGuard::placedCameras.set(SecurityGuard::placedCameras.get() + 1);
    let at = place(&buff);
    let camera = instantiate_free(model);
    let t = camera.transform();
    t.set_position(Vector3::new(at.x, at.y, model.transform().position().z - 1.0));
    camera.set_CamName(&format!("Security Camera {}", SecurityGuard::placedCameras.get()));
    camera.set_Offset(Vector3::new(0.0, 0.0, camera.Offset().z));
    if matches!(GameOptionsManager::Instance().currentNormalGameOptions().MapId(), 2 | 4) { t.set_localRotation(Quaternion { x: 0.0, y: 0.0, z: 1.0, w: 1.0 }); } // Polus and Airship
    if SubmergedCompatibility::IsSubmerged() {
        // remove 2d box collider of console, so that no barrier can be created. (irrelevant for now, but who knows... maybe we need it later)
        let console = t.FindChild("FixConsole");
        if console.alive() { destroy(console.get::<BoxCollider2D>()); }
    }
    let guard = me() == SecurityGuard::securityGuard.get();
    camera.gameObject().SetActive(guard);
    if guard { camera.get::<SpriteRenderer>().set_color(Color::new(1.0, 1.0, 1.0, 0.5)); }
    options::camerasToAdd.get().add(&camera);
} }
own_fn! { pub fn sealVent = call Net::M_sealVent; (ventId: i32) {
    let Some(vent) = MapUtilities::CachedShipStatus.get().AllVents().iter().find(|v| v.alive() && v.Id() == ventId) else { return };
    SecurityGuard::remainingScrews.set(SecurityGuard::remainingScrews.get() - SecurityGuard::ventPrice.get());
    if me() == SecurityGuard::securityGuard.get() {
        let mut animator = vent.get::<SpriteAnim>();
        vent.set_ExitVentAnim(AnimationClip::NULL);
        vent.set_EnterVentAnim(AnimationClip::NULL);
        let mut picture = if animator.alive() { SecurityGuard::getAnimatedVentSealedSprite() } else { SecurityGuard::getStaticVentSealedSprite() };
        let mut rend = vent.myRend();
        if Helpers::isFungle() {
            picture = SecurityGuard::getFungleVentSealedSprite();
            let child = vent.transform().GetChild(3);
            rend = child.get::<SpriteRenderer>();
            animator = child.get::<SpriteAnim>();
        }
        if animator.alive() { animator.Stop(); }
        rend.set_sprite(picture);
        if SubmergedCompatibility::IsSubmerged() {
            if vent.Id() == 0 { vent.myRend().set_sprite(SecurityGuard::getSubmergedCentralUpperSealedSprite()); }
            if vent.Id() == 14 { vent.myRend().set_sprite(SecurityGuard::getSubmergedCentralLowerSealedSprite()); }
        }
        rend.set_color(Color::new(1.0, 1.0, 1.0, 0.5));
        vent.set_name(&format!("FutureSealedVent_{}", vent.name()));
    }
    options::ventsToSeal.get().add(&vent);
} }
own_fn! { pub fn arsonistWin = call Net::M_arsonistWin; () {
    Arsonist::triggerArsonistWin.set(true);
    let arsonist = Arsonist::arsonist.get();
    for p in players() {
        if p == arsonist || p.Data().IsDead() { continue; }
        p.Exiled();
        GameHistory::overrideDeathReasonAndKiller(p, Death::Arson, arsonist);
    }
} }
own_fn! { pub fn lawyerSetTarget = call Net::M_lawyerSetTarget; (playerId: u8) { Lawyer::target.set(Helpers::playerById(playerId)); } }
own_fn! { pub fn lawyerPromotesToPursuer = call Net::M_lawyerPromotesToPursuer; () {
    let (p, client) = (Lawyer::lawyer.get(), Lawyer::target.get());
    Lawyer::clearAndReload(false);
    Pursuer::pursuer.set(p);
    if p.PlayerId() == me().PlayerId() && client.alive() { clear_info(client); }
} }
fn close_guesser() { if d::MeetingHudPatch::guesserUI.get().alive() { d::MeetingHudPatch::guesserUIExitButton.get().OnClick().Invoke(); } }
fn role_of(id: u8) -> Option<RoleInfo> { d::RoleInfo::allRoleInfos.get().own().find(|x| RoleInfoBody::of(x).roleId.get().0 as u8 == id) }
own_fn! { pub fn guesserShoot = call Net::M_guesserShoot; (killerId: u8, dyingTargetId: u8, guessedTargetId: u8, guessedRoleId: u8) {
    let dying = Helpers::playerById(dyingTargetId);
    if !dying.alive() { return; }
    let client = Lawyer::target.get();
    if client.alive() && dying == client { Lawyer::targetWasGuessed.set(true); } // Lawyer shouldn't be exiled with the client for guesses
    let partner = if Lovers::bothDie.get() { Lovers::getPartner(dying) } else { PlayerControl::NULL }; // Lover check
    if client.alive() && partner == client { Lawyer::targetWasGuessed.set(true); } // Lawyer shouldn't be exiled with the client for guesses
    let guesser = Helpers::playerById(killerId);
    let thief = Thief::thief.get();
    if thief.alive() && thief.PlayerId() == killerId && Thief::canStealWithGuess.get() {
        if !thief.Data().IsDead() && !Thief::isFailedThiefKill(dying, guesser, role_of(guessedRoleId).unwrap_or(RoleInfo::NULL)) { thiefStealsRole(dying.PlayerId()); }
    }
    let mut lawyer_too = false;
    let lawyer = Lawyer::lawyer.get();
    if lawyer.alive() && !Lawyer::isProsecutor.get() && lawyer.PlayerId() == killerId && Lawyer::target.get().alive() && Lawyer::target.get().PlayerId() == dyingTargetId {
        // Lawyer guessed client.
        if me() == lawyer {
            HudManager::Instance().KillOverlay().ShowKillAnimation(lawyer.Data(), lawyer.Data());
            close_guesser();
        }
        lawyer.Exiled();
        lawyer_too = true;
        GameHistory::overrideDeathReasonAndKiller(lawyer, Death::LawyerSuicide, guesser);
    }
    dying.Exiled();
    GameHistory::overrideDeathReasonAndKiller(dying, Death::Guess, guesser);
    let partner_id = if partner.alive() { partner.PlayerId() } else { dyingTargetId };
    HandleGuesser::remainingShots(killerId, true);
    if Constants::ShouldPlaySfx() { SoundManager::Instance().PlaySound(dying.KillSfx(), false, 0.8, AudioMixerGroup::NULL); }
    let meeting = MeetingHud::Instance();
    if meeting.alive() {
        for area in meeting.playerStates().iter() {
            let id = area.TargetPlayerId();
            // (the Lawyer may have become somebody else while he died)
            if id == dyingTargetId || id == partner_id || lawyer_too && Lawyer::lawyer.get().PlayerId() == id {
                area.SetDead(area.DidReport(), true, false);
                area.Overlay().gameObject().SetActive(true);
                MeetingHudPatch::swapperCheckAndReturnSwap(meeting, id);
            }
            // Give players back their vote if target is shot dead
            let vote = area.VotedFor();
            if vote != dyingTargetId && vote != partner_id && (!lawyer_too || Lawyer::lawyer.get().PlayerId() != vote) { continue; }
            area.UnsetVote();
            if Helpers::playerById(id).AmOwner() { meeting.ClearVote(); }
        }
        if AmongUsClient::Instance().AmHost() { meeting.CheckForEndVoting(); }
    }
    if HudManager::Instance().alive() && guesser.alive() {
        if me() == dying { HudManager::Instance().KillOverlay().ShowKillAnimation(guesser.Data(), dying.Data()); close_guesser(); }
        else if partner.alive() && me() == partner { HudManager::Instance().KillOverlay().ShowKillAnimation(partner.Data(), partner.Data()); close_guesser(); }
    }
    // remove shoot button from targets for all guessers and close their guesserUI
    let mine = me().PlayerId();
    if history::GuesserGM::isGuesser(mine) && me() != guesser && !me().Data().IsDead() && history::GuesserGM::remainingShots(mine, false) > 0 && meeting.alive() {
        for area in meeting.playerStates().iter() {
            if area.TargetPlayerId() != dying.PlayerId() && !(partner.alive() && area.TargetPlayerId() == partner.PlayerId()) { continue; }
            let button = area.transform().FindChild("ShootButton");
            if button.alive() { UObject::Destroy(button.gameObject()); }
        }
        if d::MeetingHudPatch::guesserUI.get().alive() && d::MeetingHudPatch::guesserUIExitButton.get().alive() {
            let current = d::MeetingHudPatch::guesserCurrentTarget.get();
            if current == dying.PlayerId() || partner.alive() && current == partner.PlayerId() { d::MeetingHudPatch::guesserUIExitButton.get().OnClick().Invoke(); }
        }
    }
    let guessed = Helpers::playerById(guessedTargetId);
    if me().Data().IsDead() && guessed.alive() && guesser.alive() {
        let role = role_of(guessedRoleId).map_or(String::new(), |r| RoleInfoBody::of(&r).name.get().to_string());
        let msg = format!("{} guessed the role {role} for {}!", guesser.Data().PlayerName(), guessed.Data().PlayerName());
        if AmongUsClient::Instance().AmClient() && HudManager::Instance().alive() { HudManager::Instance().Chat().AddChat(guesser, &msg, true); }
        if msg.to_lowercase().contains("who") { UnityTelemetry::Instance().SendWho(); }
    }
} }
own_fn! { pub fn setBlanked = call Net::M_setBlanked; (playerId: u8, value: u8) {
    let target = Helpers::playerById(playerId);
    if !target.alive() { return; }
    let list = Pursuer::blankedList.get();
    drop_player(&list, playerId);
    if value > 0 { list.add(&target); }
} }
own_fn! { pub fn bloody = call Net::M_bloody; (killerPlayerId: u8, bloodyPlayerId: u8) {
    if Bloody::active.get().has(&killerPlayerId) { return; }
    Bloody::active.get().set(&killerPlayerId, &Bloody::duration.get());
    let map = Bloody::bloodyKillerMap.get();
    if map.has(&killerPlayerId) { panic!("An item with the same key has already been added. Key: {killerPlayerId}"); }
    map.set(&killerPlayerId, &bloodyPlayerId);
} }
own_fn! { pub fn setFirstKill = call Net::M_setFirstKill; (playerId: u8) {
    let target = Helpers::playerById(playerId);
    if target.alive() { options::firstKillPlayer.set(target); }
} }
own_fn! { pub fn setTiebreak = call Net::M_setTiebreak; () { Tiebreaker::isTiebreak.set(true); } }
own_fn! { pub fn thiefStealsRole = call Net::M_thiefStealsRole; (playerId: u8) {
    let target = Helpers::playerById(playerId);
    let thief = Thief::thief.get();
    if !target.alive() { return; }
    let steal = |seats: &[Seat]| for s in seats { if target == s.get() { s.set(thief); } };
    steal(&[&Sheriff::sheriff]);
    if target == Jackal::jackal.get() {
        Jackal::jackal.set(thief);
        Jackal::formerJackals.get().add(&target);
    }
    if target == Sidekick::sidekick.get() {
        Sidekick::sidekick.set(thief);
        Jackal::formerJackals.get().add(&target);
        make_guesser(thief.PlayerId());
    }
    steal(&[&Guesser::evilGuesser, &Godfather::godfather, &Mafioso::mafioso, &Janitor::janitor, &Morphling::morphling, &Camouflager::camouflager, &Vampire::vampire, &Eraser::eraser, &Trickster::trickster, &Cleaner::cleaner, &Warlock::warlock, &BountyHunter::bountyHunter]);
    if target == Witch::witch.get() {
        Witch::witch.set(thief);
        // In a meeting, if the thief guesses the witch, all targets are saved or no target is saved. (The `else` of the original belongs to
        // the inner question: outside of a meeting the list stays as it is.)
        if MeetingHud::Instance().alive() { if Witch::witchVoteSavesTargets.get() { Witch::futureSpelled.set(new()); } else { drop_player(&Witch::futureSpelled.get(), thief.PlayerId()); } }
    }
    steal(&[&Ninja::ninja, &Bomber::bomber]);
    if target == Yoyo::yoyo.get() {
        Yoyo::yoyo.set(thief);
        Yoyo::markedLocation.clear();
    }
    if target.Data().Role().IsImpostor() {
        RoleManager::Instance().SetRole(thief, RoleTypes::Impostor);
        HudManager::Instance().KillButton().SetCoolDown(thief.killTimer(), GameOptionsManager::Instance().currentNormalGameOptions().KillCooldown());
    }
    if Lawyer::lawyer.get().alive() && target == Lawyer::target.get() { Lawyer::target.set(thief); }
    if thief == me() { CustomButton::ResetAllCooldowns(); }
    Thief::clearAndReload();
    Thief::formerThief.set(thief); // After clearAndReload, else it would get reset...
} }
own_fn! { pub fn setTrap = call Net::M_setTrap; (buff: Array_u8) {
    if !Trapper::trapper.get().alive() { return; }
    Trapper::charges.set(Trapper::charges.get() - 1);
    Trap::new(flat(&buff));
} }
own_fn! { pub fn triggerTrap = call Net::M_triggerTrap; (playerId: u8, trapId: u8) { Trap::triggerTrap(playerId, trapId); } }
own_fn! { pub fn setGuesserGm = call Net::M_setGuesserGm; (playerId: u8) { let p = Helpers::playerById(playerId); if p.alive() { history::GuesserGM::new_guesser(p); } } }

// ---------------------------------------------------------------------------------------------- game modes

own_fn! { pub fn shareTimer = call Net::M_shareTimer; (punish: f32) { d::HideNSeek::timer.set(d::HideNSeek::timer.get() - punish); } }
own_fn! { pub fn huntedShield = call Net::M_huntedShield; (playerId: u8) {
    let shields = d::Hunted::timeshieldActive.get();
    if !shields.contains(&playerId) { shields.add(&playerId); }
    lerp(HudManager::Instance(), d::Hunted::shieldDuration.get(), move |p| if p == 1.0 { d::Hunted::timeshieldActive.get().remove(&playerId); });
} }
own_fn! { pub fn huntedRewindTime = call Net::M_huntedRewindTime; (playerId: u8) {
    d::Hunted::timeshieldActive.get().remove(&playerId); // Shield is no longer active when rewinding
    SoundEffectsManager::stop("timemasterShield"); // Shield sound stopped when rewinding
    if playerId == me().PlayerId() { HudManagerStartPatch::resetHuntedRewindButton(); }
    blue_screen(d::Hunted::shieldRewindTime.get());
    if me().Data().Role().IsImpostor() { run_back(); } // only rewind hunter
} }
own_fn! { pub fn propHuntStartTimer = call Net::M_propHuntStartTimer; (blackout: bool) {
    use d::PropHunt::*;
    if blackout { blackOutTimer.set(initialBlackoutTime.get()); PropHunt::transformLayers(); }
    else { timerRunning.set(true); blackOutTimer.set(0.0); }
    startTime.set(utc_now());
    for p in players() { if p.Data().Role().IsImpostor() { p.MyPhysics().SetBodyType(PlayerBodyTypes::Seeker); } }
} }
own_fn! { pub fn propHuntSetProp = call Net::M_propHuntSetProp; (playerId: u8, propName: Str, posX: f32) {
    let p = Helpers::playerById(playerId);
    let prop = PropHunt::FindPropByNameAndPos(propName, posX);
    if !prop.alive() { return; }
    let own = prop.get::<SpriteRenderer>();
    p.get::<SpriteRenderer>().set_sprite(if own.alive() { own } else { prop.get_in_children::<SpriteRenderer>(false) }.sprite());
    p.transform().set_localScale(prop.transform().lossyScale());
    p.set_Visible(false);
    history::PROPS.borrow_mut().insert(p.PlayerId(), (propName.to_string(), posX));
} }
fn until(list: &Var<Dict_u8_f32>, id: u8, time: f32) { let l = list.get(); if l.has(&id) { panic!("An item with the same key has already been added. Key: {id}"); } l.set(&id, &time); }
own_fn! { pub fn propHuntSetRevealed = call Net::M_propHuntSetRevealed; (playerId: u8) {
    use d::PropHunt::*;
    sound("morphlingMorph");
    until(&isCurrentlyRevealed, playerId, revealDuration.get());
    timer.set(timer.get() - revealPunish.get());
} }
own_fn! { pub fn propHuntSetInvis = call Net::M_propHuntSetInvis; (playerId: u8) { until(&d::PropHunt::invisPlayers, playerId, d::PropHunt::invisDuration.get()); } }
own_fn! { pub fn propHuntSetSpeedboost = call Net::M_propHuntSetSpeedboost; (playerId: u8) { until(&d::PropHunt::speedboostActive, playerId, d::PropHunt::speedboostDuration.get()); } }

// ---------------------------------------------------------------------------------------------- other

own_fn! { pub fn receiveGhostInfo = call Net::M_receiveGhostInfo; (senderId: u8, reader: MessageReader) {
    use RPCProcedure_GhostInfoTypes as G;
    let sender = Helpers::playerById(senderId);
    let player = || Helpers::playerById(reader.ReadByte());
    match G(reader.ReadByte() as i32) {
        G::HandcuffNoticed => Deputy::setHandcuffedKnows(true, senderId),
        G::HandcuffOver => { Deputy::handcuffedKnows.get().remove(&senderId); }
        G::ArsonistDouse => Arsonist::dousedPlayers.get().add(&player()),
        G::BountyTarget => BountyHunter::bounty.set(player()),
        G::NinjaMarked => Ninja::ninjaMarked.set(player()),
        G::WarlockTarget => Warlock::curseVictim.set(player()),
        G::MediumInfo | G::DetectiveOrMedicInfo => { let text = reader.ReadString(); if Helpers::shouldShowGhostInfo() { HudManager::Instance().Chat().AddChat(sender, text, true); } }
        G::BlankUsed => { Pursuer::blankedList.get().remove(&sender); }
        G::VampireTimer => CustomButtonBody::of(&d::HudManagerStartPatch::vampireKillButton.get()).Timer.set(reader.ReadByte() as f32),
        G::DeathReasonAndKiller => { let who = player(); let why = Death(reader.ReadByte() as i32); GameHistory::overrideDeathReasonAndKiller(who, why, player()) }
        _ => {}
    }
} }
own_fn! { pub fn placeBomb = call Net::M_placeBomb; (buff: Array_u8) { if Bomber::bomber.get().alive() { Bomb::new(flat(&buff)); } } }
own_fn! { pub fn defuseBomb = call Net::M_defuseBomb; () {
    let _ = guard(|| {
        let at = BombBody::of(&Bomber::bomb.get()).bomb.get().transform().position();
        SoundEffectsManager::playAtPosition("bombDefused", Vector2::new(at.x, at.y), 15.0, Bomber::hearRange.get(), false);
    });
    Bomber::clearBomb(true);
    let b = d::HudManagerStartPatch::bomberButton.get();
    let b = CustomButtonBody::of(&b);
    b.Timer.set(b.MaxTimer.get());
    b.isEffectActive.set(false);
    b.actionButton.get().cooldownTimerText().set_color(Palette::EnabledColor());
} }
own_fn! { pub fn shareRoom = call Net::M_shareRoom; (playerId: u8, roomId: u8) { Snitch::playerRoomMap.get().set(&playerId, &roomId); } }
own_fn! { pub fn yoyoMarkLocation = call Net::M_yoyoMarkLocation; (buff: Array_u8) {
    if !Yoyo::yoyo.get().alive() { return; }
    Yoyo::markLocation(place(&buff));
    Silhouette::new(place(&buff), -1.0, false);
} }
own_fn! { pub fn yoyoBlink = call Net::M_yoyoBlink; (isFirstJump: bool, buff: Array_u8) {
    let yoyo = Yoyo::yoyo.get();
    let Some(&own::Value::At(marked)) = own::value(&Yoyo::markedLocation.get()) else { return };
    if !yoyo.alive() { return; }
    yoyo.NetTransform().SnapTo(Vector2::new(marked.x, marked.y));
    if let Some(s) = d::Silhouette::silhouettes.get().own().find(|s| { let p = SilhouetteBody::of(s).gameObject.get().transform().position(); p.x == marked.x && p.y == marked.y }) { SilhouetteBody::of(&s).permanent.set(false); }
    // Create Silhoutte At Start Position:
    if isFirstJump {
        Yoyo::markLocation(place(&buff));
        Silhouette::new(place(&buff), Yoyo::blinkDuration.get(), true);
    } else {
        Silhouette::new(place(&buff), 5.0, true);
        Yoyo::markedLocation.clear();
    }
    let id = yoyo.PlayerId();
    if Chameleon::chameleon.get().own().any(|x| x.PlayerId() == id) { Chameleon::lastMoved.get().set(&id, &engine::time()); } // Make the Yoyo visible if chameleon!
} }
own_fn! { pub fn breakArmor = call Net::M_breakArmor; () {
    let armored = Armored::armored.get();
    if !armored.alive() || Armored::isBrokenArmor.get() { return; }
    Armored::isBrokenArmor.set(true);
    if me().Data().IsDead() { armored.ShowFailedMurder(); }
} }

// ---------------------------------------------------------------------------------------------- the reader

patch! { RECEIVE = PlayerControl::M_HandleRpc, (this: PlayerControl, callId: u8, reader: MessageReader); postfix {
    use CustomRPC as C;
    let r = reader;
    let byte = || r.ReadByte();
    match C(callId as i32) {
        // Main Controls
        C::ResetVaribles => resetVariables(),
        C::ShareOptions => HandleShareOptions(byte(), r),
        C::ForceEnd => forceEnd(),
        C::WorkaroundSetRoles => workaroundSetRoles(byte(), r),
        C::SetRole => { let role = byte(); setRole(role, byte()) }
        C::SetModifier => { let (id, player) = (byte(), byte()); setModifier(id, player, byte()) }
        C::VersionHandshake => {
            let (major, minor, patch) = (byte(), byte(), byte());
            let timer = r.ReadSingle();
            if !AmongUsClient::Instance().AmHost() && timer >= 0.0 { d::GameStartManagerPatch::timer.set(timer); }
            let owner = r.ReadPackedInt32();
            let (mut revision, mut id) = (0xFF, vec![0u8; 16]);
            if r.Length() - r.Position() >= 17 { // enough bytes left to read
                revision = byte();
                id = r.ReadBytes(16).iter().collect();
            }
            versionHandshake(major as i32, minor as i32, patch as i32, if revision == 0xFF { -1 } else { revision as i32 }, Helpers::guid(&id), owner)
        }
        C::UseUncheckedVent => { let vent = r.ReadPackedInt32(); let who = byte(); useUncheckedVent(vent, who, byte()) }
        C::UncheckedMurderPlayer => { let (source, target) = (byte(), byte()); uncheckedMurderPlayer(source, target, byte()) }
        C::UncheckedExilePlayer => uncheckedExilePlayer(byte()),
        C::UncheckedCmdReportDeadBody => { let source = byte(); uncheckedCmdReportDeadBody(source, byte()) }
        C::DynamicMapOption => dynamicMapOption(byte()),
        C::SetGameStarting => setGameStarting(),
        // Role functionality
        C::EngineerFixLights => engineerFixLights(),
        C::EngineerFixSubmergedOxygen => engineerFixSubmergedOxygen(),
        C::EngineerUsedRepair => engineerUsedRepair(),
        C::CleanBody => { let body = byte(); cleanBody(body, byte()) }
        C::TimeMasterRewindTime => timeMasterRewindTime(),
        C::TimeMasterShield => timeMasterShield(),
        C::MedicSetShielded => medicSetShielded(byte()),
        C::ShieldedMurderAttempt => shieldedMurderAttempt(),
        C::ShifterShift => shifterShift(byte()),
        C::SwapperSwap => { let a = byte(); swapperSwap(a, byte()) }
        C::MayorSetVoteTwice => Mayor::voteTwice.set(r.ReadBoolean()),
        C::MorphlingMorph => morphlingMorph(byte()),
        C::CamouflagerCamouflage => camouflagerCamouflage(),
        C::VampireSetBitten => { let id = byte(); vampireSetBitten(id, byte()) }
        C::PlaceGarlic => placeGarlic(bytes(r)),
        C::TrackerUsedTracker => trackerUsedTracker(byte()),
        C::DeputyUsedHandcuffs => deputyUsedHandcuffs(byte()),
        C::DeputyPromotes => deputyPromotes(),
        C::JackalCreatesSidekick => jackalCreatesSidekick(byte()),
        C::SidekickPromotes => sidekickPromotes(),
        C::ErasePlayerRoles => { let id = byte(); erasePlayerRoles(id, true); Eraser::alreadyErased.get().add(&id) }
        C::SetFutureErased => setFutureErased(byte()),
        C::SetFutureShifted => setFutureShifted(byte()),
        C::SetFutureShielded => setFutureShielded(byte()),
        C::PlaceNinjaTrace => placeNinjaTrace(bytes(r)),
        C::PlacePortal => placePortal(bytes(r)),
        C::UsePortal => { let id = byte(); usePortal(id, byte()) }
        C::PlaceJackInTheBox => placeJackInTheBox(bytes(r)),
        C::LightsOut => lightsOut(),
        C::PlaceCamera => placeCamera(bytes(r)),
        C::SealVent => sealVent(r.ReadPackedInt32()),
        C::ArsonistWin => arsonistWin(),
        C::GuesserShoot => { let (killer, dying, guessed) = (byte(), byte(), byte()); guesserShoot(killer, dying, guessed, byte()) }
        C::LawyerSetTarget => lawyerSetTarget(byte()),
        C::LawyerPromotesToPursuer => lawyerPromotesToPursuer(),
        C::SetBlanked => { let id = byte(); setBlanked(id, byte()) }
        C::SetFutureSpelled => setFutureSpelled(byte()),
        C::Bloody => { let killer = byte(); bloody(killer, byte()) }
        C::SetFirstKill => setFirstKill(byte()),
        C::SetTiebreak => setTiebreak(),
        C::SetInvisible => { let id = byte(); setInvisible(id, byte()) }
        C::ThiefStealsRole => thiefStealsRole(byte()),
        C::SetTrap => setTrap(bytes(r)),
        C::TriggerTrap => { let id = byte(); triggerTrap(id, byte()) }
        C::PlaceBomb => placeBomb(bytes(r)),
        C::DefuseBomb => defuseBomb(),
        C::ShareGamemode => shareGamemode(byte()),
        C::StopStart => stopStart(byte()),
        C::YoyoMarkLocation => yoyoMarkLocation(bytes(r)),
        C::YoyoBlink => { let first = byte() == u8::MAX; yoyoBlink(first, bytes(r)) }
        C::BreakArmor => breakArmor(),
        // Game mode
        C::SetGuesserGm => setGuesserGm(byte()),
        C::ShareTimer => shareTimer(r.ReadSingle()),
        C::HuntedShield => huntedShield(byte()),
        C::HuntedRewindTime => huntedRewindTime(byte()),
        C::PropHuntStartTimer => propHuntStartTimer(r.ReadBoolean()),
        C::SetProp => { let id = byte(); let name = r.ReadString(); propHuntSetProp(id, name, r.ReadSingle()) }
        C::SetRevealed => propHuntSetRevealed(byte()),
        C::PropHuntSetInvis => propHuntSetInvis(byte()),
        C::PropHuntSetSpeedboost => propHuntSetSpeedboost(byte()),
        C::DraftModePickOrder => RoleDraft::receivePickOrder(byte() as i32, r),
        C::DraftModePick => { let id = byte(); RoleDraft::receivePick(id, byte()) }
        C::ShareGhostInfo => receiveGhostInfo(byte(), r),
        // Other functionality
        C::ShareRoom => { let id = byte(); shareRoom(id, byte()) }
        C::EventKick => { let source = Helpers::playerById(byte()); let target = Helpers::playerById(byte()); EventUtility::handleKick(source, target, r.ReadSingle()) }
        _ => {}
    }
} }

il2::on_test! { "tor" => |a| match a { // what the tests call in the DLL of C# otherwise
    ["resetVariables"] => { resetVariables(); "done".into() }
    ["setRole", role, player] => match (role.parse(), player.parse()) { (Ok(r), Ok(p)) => { setRole(r, p); "done".into() } _ => "two numbers".into() },
    _ => "resetVariables | setRole <role> <player>".into(),
}; }
