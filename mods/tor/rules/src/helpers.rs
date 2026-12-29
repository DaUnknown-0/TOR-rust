//! Helpers.cs: what everything else of The Other Roles asks.
use crate::prelude::*;
use tor::Helpers as Net;
use tor::MurderAttemptResult as Attempt;

/// 4.8.0
pub const VERSION: [u8; 3] = [4, 8, 0];
/// In the handshake C# sends the id of its DLL. Ours is "TOR-RS " and our own number (`version.txt`): the C# mod and every other build of ours differ.
pub const BUILD_ID: [u8; 16] = {
    let (name, number) = (b"TOR-RS ", include_str!("../../version.txt").trim_ascii_end().as_bytes());
    let mut id = [0; 16];
    let mut i = 0;
    while i < name.len() { id[i] = name[i]; i += 1; }
    while i < 16 && i - name.len() < number.len() { id[i] = number[i - name.len()]; i += 1; }
    id
};

own_fn! { pub fn playerById = call Net::M_playerById; (id: u8) -> PlayerControl { players().find(|p| p.PlayerId() == id).unwrap_or(PlayerControl::NULL) } }
own_fn! { pub fn allPlayersById = call Net::M_allPlayersById; () -> Dict_u8_PlayerControl {
    let all = Dict_u8_PlayerControl::new();
    for p in players() { all.set(&p.PlayerId(), &p); }
    all
} }
/// Nobody is bitten any more, for everybody.
fn forget_bite() {
    send(CustomRPC::VampireSetBitten, |w| { w.Write_Byte(u8::MAX); w.Write_Byte(u8::MAX); });
    RPCProcedure::vampireSetBitten(u8::MAX, u8::MAX);
}
own_fn! { pub fn handleVampireBiteOnBodyReport = call Net::M_handleVampireBiteOnBodyReport; () {
    // Murder the bitten player and reset bitten (regardless whether the kill was successful or not)
    checkMurderAttemptAndKill(d::Vampire::vampire.get(), d::Vampire::bitten.get(), true, false, false, false);
    forget_bite();
} }
own_fn! { pub fn refreshRoleDescription = call Net::M_refreshRoleDescription; (player: PlayerControl) {
    let mut lines: Vec<String> = info::getRoleInfoForPlayer(player, true).to_vec().iter().map(|i| getRoleString(i.clone()).to_string()).collect();
    let tasks = player.myTasks();
    let mut gone = Vec::new();
    for (i, t) in tasks.copy().into_iter().enumerate() {
        if !t.obj().is::<ImportantTextTask>() { continue; }
        let text = ImportantTextTask(t.0).Text().to_string();
        match lines.iter().position(|l| *l == text) { Some(k) => { lines.remove(k); } None => gone.push((i, t)) }
    }
    for (i, t) in gone.into_iter().rev() {
        t.OnRemove();
        tasks.remove_at(i);
        UObject::Destroy(t.gameObject());
    }
    // the first of the list, so the last one stands on top
    for line in lines {
        let t = GameObject::named("RoleTask").add::<ImportantTextTask>();
        t.transform().SetParent_Transform_Boolean(player.transform(), false);
        t.set_Text(&line);
        tasks.insert(0, PlayerTask(t.0));
    }
} }
own_fn! { pub fn getRoleString = call Net::M_getRoleString; (roleInfo: RoleInfo) -> Str {
    let i = RoleInfoBody::of(&roleInfo);
    let name = i.name.get().to_string();
    let line = match name.as_str() {
        "Jackal" => format!("{name}: Kill everyone{}", if d::Jackal::canCreateSidekick.get() { " and recruit a Sidekick" } else { "" }),
        "Invert" => format!("{name}: {} ({})", i.shortDescription.get(), d::Invert::meetings.get()),
        _ => format!("{name}: {}", i.shortDescription.get()),
    };
    Str::new(&crate::prelude::cs(i.color.get(), line))
} }
own_fn! { pub fn isD = call Net::M_isD; (playerId: u8) -> bool { playerId % 2 == 0 } }
own_fn! { pub fn isLighterColor = call Net::M_isLighterColor; (target: PlayerControl) -> bool { isD(target.PlayerId()) } }
own_fn! { pub fn isCustomServer = call Net::M_isCustomServer; () -> bool {
    let s = ServerManager::Instance();
    s.alive() && ![StringNames::ServerNA, StringNames::ServerEU, StringNames::ServerAS].contains(&s.CurrentRegion().TranslateName())
} }
own_fn! { pub fn hasFakeTasks = call Net::M_hasFakeTasks; (player: PlayerControl) -> bool {
    [&d::Jester::jester, &d::Jackal::jackal, &d::Sidekick::sidekick, &d::Arsonist::arsonist, &d::Vulture::vulture].iter().any(|r| r.get() == player) || d::Jackal::formerJackals.get().contains(&player)
} }
own_fn! { pub fn canBeErased = call Net::M_canBeErased; (player: PlayerControl) -> bool { player != d::Jackal::jackal.get() && player != d::Sidekick::sidekick.get() && !d::Jackal::formerJackals.get().contains(&player) } }
own_fn! { pub fn shouldShowGhostInfo = call Net::M_shouldShowGhostInfo; () -> bool {
    let me = me();
    me.alive() && me.Data().IsDead() && d::TORMapOptions::ghostsSeeInformation.get() || AmongUsClient::Instance().GameState() == InnerNetClient_GameStates::Ended
} }
own_fn! { pub fn clearAllTasks = call Net::M_clearAllTasks; (player: PlayerControl) {
    if !player.alive() { return; }
    for t in player.myTasks().copy() {
        t.OnRemove();
        UObject::Destroy(t.gameObject());
    }
    player.myTasks().clear();
    if player.Data().alive() && !player.Data().Tasks().0.is_null() { player.Data().Tasks().clear(); }
} }
fn map() -> u8 { GameOptionsManager::Instance().CurrentGameOptions().MapId() }
own_fn! { pub fn isSkeld = call Net::M_isSkeld; () -> bool { map() == 0 } }
own_fn! { pub fn isMira = call Net::M_isMira; () -> bool { map() == 1 } }
own_fn! { pub fn isPolus = call Net::M_isPolus; () -> bool { map() == 2 } }
own_fn! { pub fn isAirship = call Net::M_isAirship; () -> bool { map() == 4 } }
own_fn! { pub fn isFungle = call Net::M_isFungle; () -> bool { map() == 5 } }
own_fn! { pub fn MushroomSabotageActive = call Net::M_MushroomSabotageActive; () -> bool { me().myTasks().iter().any(|t| t.TaskType() == TaskTypes::MushroomMixupSabotage) } }

fn system(t: SystemTypes) -> ISystemType { ShipStatus::Instance().Systems().get(t).unwrap_or(ISystemType::NULL) }
fn sabotage() -> SabotageSystemType { SabotageSystemType(system(SystemTypes::Sabotage).0) }
own_fn! { pub fn RpcRepairSystem = call Net::M_RpcRepairSystem; (shipStatus: ShipStatus, systemType: SystemTypes, amount: u8) { shipStatus.RpcUpdateSystem(systemType, amount); } }
own_fn! { pub fn sabotageActive = call Net::M_sabotageActive; () -> bool { sabotage().AnyActive() } }
own_fn! { pub fn sabotageTimer = call Net::M_sabotageTimer; () -> f32 { sabotage().Timer() } }
own_fn! { pub fn canUseSabotage = call Net::M_canUseSabotage; () -> bool {
    let (s, doors) = (sabotage(), system(SystemTypes::Doors));
    GameManager::Instance().SabotagesEnabled() && s.Timer() <= 0.0 && !s.AnyActive() && !(!doors.is_null() && IActivatable(doors.0).IsActive())
} }
own_fn! { pub fn setSemiTransparent = call Net::M_setSemiTransparent; (player: PoolablePlayer, value: bool, alpha: f32) {
    let alpha = if value { alpha } else { 1.0 };
    for r in player.gameObject().all_in_children::<SpriteRenderer>(false).iter() { r.set_color(r.color().alpha(alpha)); }
    let t = player.cosmetics().nameText();
    t.set_color(t.color().alpha(alpha));
} }
own_fn! { pub fn cs = call Net::M_cs; (c: Color, s: Str) -> Str { Str::new(&crate::prelude::cs(c, s)) } }
own_fn! { pub fn lineCount = call Net::M_lineCount; (text: Str) -> i32 { text.to_string().matches('\n').count() as i32 } }

own_fn! { pub fn hidePlayerName = call Net::M_hidePlayerName; (source: PlayerControl, target: PlayerControl) -> bool {
    if d::Camouflager::camouflageTimer.get() > 0.0 || MushroomSabotageActive() || SurveillanceMinigamePatch::nightVisionIsActive() { return true; } // No names are visible
    if d::Ninja::isInvisble.get() && d::Ninja::ninja.get() == target { return true; }
    if !d::TORMapOptions::hidePlayerNames.get() { return false; } // All names are visible
    if !source.alive() || !target.alive() { return true; }
    if source == target { return false; } // Player sees his own name
    let (jackal, sidekick, sheriff, deputy) = (d::Jackal::jackal.get(), d::Sidekick::sidekick.get(), d::Sheriff::sheriff.get(), d::Deputy::deputy.get());
    // Members of team Impostors see the names of Impostors/Spies
    if source.Data().Role().IsImpostor() && (target.Data().Role().IsImpostor() || target == d::Spy::spy.get() || target == sidekick && d::Sidekick::wasTeamRed.get() || target == jackal && d::Jackal::wasTeamRed.get()) { return false; }
    let lovers = [d::Lovers::lover1.get(), d::Lovers::lover2.get()];
    if lovers.contains(&source) && lovers.contains(&target) { return false; }
    if [jackal, sidekick].contains(&source) && [jackal, sidekick, d::Jackal::fakeSidekick.get()].contains(&target) { return false; }
    !(d::Deputy::knowsSheriff.get() && [sheriff, deputy].contains(&source) && [sheriff, deputy].contains(&target))
} }
own_fn! { pub fn setDefaultLook = call Net::M_setDefaultLook; (target: PlayerControl, enforceNightVisionUpdate: bool) {
    if MushroomSabotageActive() {
        let mix = FungleShipStatus(ShipStatus::Instance().0).specialSabotage();
        let outfit = mix.currentMixups().get(target.PlayerId()).expect("this player has no mixed outfit");
        target.MixUpOutfit(mix.ConvertToPlayerOutfit(outfit));
    } else {
        let f = target.Data().DefaultOutfit();
        setLook(target, target.Data().PlayerName(), f.ColorId(), f.HatId(), f.VisorId(), f.SkinId(), f.PetId(), enforceNightVisionUpdate);
    }
} }
own_fn! { pub fn setLook = call Net::M_setLook; (target: PlayerControl, playerName: Str, colorId: i32, hatId: Str, visorId: Str, skinId: Str, petId: Str, enforceNightVisionUpdate: bool) {
    target.RawSetColor(colorId);
    target.RawSetVisor(visorId, colorId);
    target.RawSetHat(hatId, colorId);
    if hidePlayerName(me(), target) { target.RawSetName("") } else { target.RawSetName(playerName) }
    let Ok(next) = guard(|| ShipStatus::Instance().CosmeticsCache().GetSkin(skinId)) else { return };
    let animations = target.MyPhysics().Animations();
    let skin = target.MyPhysics().myPlayer().cosmetics().skin();
    let (now, group) = (animations.Animator().GetCurrentAnimation(), animations.group());
    let clip = if now == group.RunAnim() { next.RunAnim() } else if now == group.SpawnAnim() { next.SpawnAnim() } else if now == group.EnterVentAnim() { next.EnterVentAnim() } else if now == group.ExitVentAnim() { next.ExitVentAnim() } else { next.IdleAnim() };
    let progress = animations.Animator().m_animator().GetCurrentAnimatorStateInfo(0).m_NormalizedTime;
    skin.set_skin(next);
    skin.UpdateMaterial();
    let anim = skin.animator();
    anim.Play(clip, 1.0);
    anim.m_animator().Play_String_Int32_Single("a", 0, progress % 1.0);
    anim.m_animator().Update(0.0);
    target.RawSetPet(petId, colorId);
    if enforceNightVisionUpdate { SurveillanceMinigamePatch::enforceNightVision(target); }
    roles::Chameleon::update(); // so that morphling and camo wont make the chameleons visible
} }
own_fn! { pub fn showFlash = call Net::M_showFlash; (color: Color, duration: f32, message: Str) {
    let hud = HudManager::Instance();
    if !hud.alive() || !hud.FullScreen().alive() { return; }
    hud.FullScreen().gameObject().SetActive(true);
    hud.FullScreen().set_enabled(true);
    let text = instantiate(hud.KillButton().cooldownTimerText(), hud.transform());
    text.set_text(message);
    text.set_enableWordWrapping(false);
    let t = text.transform();
    t.set_localScale(Vector3::ONE * 0.5);
    t.set_localPosition(t.localPosition() + Vector3::new(0.0, 2.0, -69.0));
    text.gameObject().SetActive(true);
    lerp(hud, duration, move |p| {
        let screen = HudManager::Instance().FullScreen();
        if screen.alive() {
            screen.set_color(color.alpha((if p < 0.5 { p } else { 1.0 - p } * 2.0 * 0.75).clamp(0.0, 1.0)));
            if p == 1.0 { screen.set_enabled(false); }
        }
        if p == 1.0 { destroy(text.gameObject()); }
    });
} }
own_fn! { pub fn roleCanUseVents = call Net::M_roleCanUseVents; (player: PlayerControl) -> bool {
    let is = |r: &Var<PlayerControl>| r.get().alive() && r.get() == player;
    if is(&d::Engineer::engineer) || d::Jackal::canUseVents.get() && is(&d::Jackal::jackal) || d::Sidekick::canUseVents.get() && is(&d::Sidekick::sidekick) || d::Spy::canEnterVents.get() && is(&d::Spy::spy)
        || d::Vulture::canUseVents.get() && is(&d::Vulture::vulture) || d::Thief::canUseVents.get() && is(&d::Thief::thief) { return true; }
    if !player.Data().alive() || !player.Data().Role().alive() || !player.Data().Role().CanVent() { return false; }
    let mine = |r: &Var<PlayerControl>| r.get().alive() && r.get() == me();
    let boss = d::Godfather::godfather.get();
    !(mine(&d::Janitor::janitor) || mine(&d::Mafioso::mafioso) && boss.alive() && !boss.Data().IsDead())
} }
own_fn! { pub fn checkArmored = call Net::M_checkArmored; (target: PlayerControl, breakShield: bool, showShield: bool, additionalCondition: bool) -> bool {
    let armored = d::Armored::armored.get();
    if !target.alive() || !armored.alive() || armored != target || d::Armored::isBrokenArmor.get() || !additionalCondition { return false; }
    if breakShield {
        send(CustomRPC::BreakArmor, |_| {});
        RPCProcedure::breakArmor();
    }
    if showShield { target.ShowFailedMurder(); }
    true
} }
own_fn! { pub fn checkMuderAttempt = call Net::M_checkMuderAttempt; (killer: PlayerControl, target: PlayerControl, blockRewind: bool, ignoreBlank: bool, ignoreIfKillerIsDead: bool, ignoreMedic: bool) -> Attempt {
    let role = info::main_role(target).unwrap_or(RoleInfo::NULL);
    // Modified vanilla checks
    if AmongUsClient::Instance().IsGameOver() { return Attempt::SuppressKill; }
    if !killer.alive() || !killer.Data().alive() || killer.Data().IsDead() && !ignoreIfKillerIsDead || killer.Data().Disconnected() { return Attempt::SuppressKill; } // Allow non Impostor kills compared to vanilla code
    if !target.alive() || !target.Data().alive() || target.Data().IsDead() || target.Data().Disconnected() { return Attempt::SuppressKill; } // Allow killing players in vents compared to vanilla code
    if GameOptionsManager::Instance().currentGameOptions().GameMode() == GameModes::HideNSeek || d::PropHunt::isPropHuntGM.get() { return Attempt::PerformKill; }
    // Handle first kill attempt
    if d::TORMapOptions::shieldFirstKill.get() && d::TORMapOptions::firstKillPlayer.get() == target { return Attempt::SuppressKill; }
    // Handle blank shot
    let id = killer.PlayerId();
    if !ignoreBlank && d::Pursuer::blankedList.get().own().any(|x| x.PlayerId() == id) {
        send(CustomRPC::SetBlanked, |w| { w.Write_Byte(id); w.Write_Byte(0); });
        RPCProcedure::setBlanked(id, 0);
        return Attempt::BlankKill;
    }
    let (shielded, mini, master, sheriff) = (d::Medic::shielded.get(), d::Mini::mini.get(), d::TimeMaster::timeMaster.get(), d::Sheriff::sheriff.get());
    // Block impostor shielded kill
    if !ignoreMedic && shielded.alive() && shielded == target {
        send_as(killer, CustomRPC::ShieldedMurderAttempt, |_| {});
        RPCProcedure::shieldedMurderAttempt();
        sound("fail");
        return Attempt::SuppressKill;
    }
    // Block impostor not fully grown mini kill
    if mini.alive() && target == mini && !roles::Mini::isGrownUp() { return Attempt::SuppressKill; }
    // Block Time Master with time shield kill
    if d::TimeMaster::shieldActive.get() && master.alive() && master == target {
        if !blockRewind { // Only rewind the attempt was not called because a meeting startet
            send_as(killer, CustomRPC::TimeMasterRewindTime, |_| {});
            RPCProcedure::timeMasterRewindTime();
        }
        return Attempt::SuppressKill;
    }
    // Thief if hit crew only kill if setting says so, but also kill the thief.
    if roles::Thief::isFailedThiefKill(target, killer, role) {
        if !checkArmored(killer, true, true, true) { d::Thief::suicideFlag.set(true); }
        return Attempt::SuppressKill;
    }
    // Block Armored with armor kill
    if checkArmored(target, true, killer == me(), !sheriff.alive() || id != sheriff.PlayerId() || isEvil(target) && d::Sheriff::canKillNeutrals.get() || isKiller(target)) { return Attempt::BlankKill; }
    // Block hunted with time shield kill
    if d::Hunted::timeshieldActive.get().contains(&target.PlayerId()) {
        send_as(killer, CustomRPC::HuntedRewindTime, |w| w.Write_Byte(target.PlayerId()));
        RPCProcedure::huntedRewindTime(target.PlayerId());
        return Attempt::SuppressKill;
    }
    if !TransportationToolPatches::isUsingTransportation(target) { Attempt::PerformKill } else if !blockRewind && killer == d::Vampire::vampire.get() { Attempt::DelayVampireKill } else { Attempt::SuppressKill }
} }
own_fn! { pub fn MurderPlayer = call Net::M_MurderPlayer; (player: PlayerControl, target: PlayerControl) { player.MurderPlayer(target, MurderResultFlags::Succeeded); } }
// MurderPlayer(killer, target, showAnimation): for everybody
own_fn! { pub fn murder = call Net::M_MurderPlayer_PlayerControl_PlayerControl_Boolean; (killer: PlayerControl, target: PlayerControl, showAnimation: bool) {
    let animation = if showAnimation { u8::MAX } else { 0 };
    // C# sends `cond ? byte.MaxValue : 0`, which is an int
    send(CustomRPC::UncheckedMurderPlayer, |w| { w.Write_Byte(killer.PlayerId()); w.Write_Byte(target.PlayerId()); w.Write_Int32(animation as i32); });
    RPCProcedure::uncheckedMurderPlayer(killer.PlayerId(), target.PlayerId(), animation);
} }
// The local player checks for the validity of the kill and performs it afterwards (different to vanilla, where the host performs all the checks)
own_fn! { pub fn checkMurderAttemptAndKill = call Net::M_checkMurderAttemptAndKill; (killer: PlayerControl, target: PlayerControl, isMeetingStart: bool, showAnimation: bool, ignoreBlank: bool, ignoreIfKillerIsDead: bool) -> Attempt {
    let r = checkMuderAttempt(killer, target, isMeetingStart, ignoreBlank, ignoreIfKillerIsDead, false);
    if r == Attempt::PerformKill { murder(killer, target, showAnimation); }
    else if r == Attempt::DelayVampireKill {
        lerp(HudManager::Instance(), 10.0, move |_| if !TransportationToolPatches::isUsingTransportation(target) && d::Vampire::bitten.get().alive() {
            forget_bite();
            murder(killer, target, showAnimation);
        });
    }
    r
} }
own_fn! { pub fn shareGameVersion = call Net::M_shareGameVersion; () {
    let c = AmongUsClient::Instance();
    send(CustomRPC::VersionHandshake, |w| {
        for n in VERSION { w.Write_Byte(n); }
        w.Write_Single(if c.AmHost() { d::GameStartManagerPatch::timer.get() } else { -1.0 });
        w.WritePacked(c.ClientId());
        w.Write_Byte(u8::MAX); // no fourth number
        w.Write_Array(bytes(&BUILD_ID));
    });
    let [a, b, e] = VERSION.map(i32::from);
    RPCProcedure::versionHandshake(a, b, e, -1, &guid(&BUILD_ID), c.ClientId());
} }
/// new Guid(byte[]), as the text the lobby shows
pub fn guid(b: &[u8]) -> Managed {
    let hex = |from: usize, order: &[usize]| order.iter().map(|i| format!("{:02x}", b.get(from + i).copied().unwrap_or_default())).collect::<String>();
    own::Value::text(Str::new(&[hex(0, &[3, 2, 1, 0]), hex(4, &[1, 0]), hex(6, &[1, 0]), hex(8, &[0, 1]), hex(10, &[0, 1, 2, 3, 4, 5])].join("-")))
}
own_fn! { pub fn getKillerTeamMembers = call Net::M_getKillerTeamMembers; (player: PlayerControl) -> List_PlayerControl {
    let (jackal, sidekick, red) = (d::Jackal::jackal.get(), d::Sidekick::sidekick.get(), player.Data().Role().IsImpostor());
    let mut team: Vec<PlayerControl> = Vec::new();
    for p in players() {
        if red && p.Data().Role().IsImpostor() && player.PlayerId() != p.PlayerId() && team.iter().all(|x| x.PlayerId() != p.PlayerId()) || player == jackal && p == sidekick || player == sidekick && p == jackal { team.push(p); }
    }
    List_PlayerControl::made(team)
} }
own_fn! { pub fn isNeutral = call Net::M_isNeutral; (player: PlayerControl) -> bool { info::main_role(player).is_some_and(|i| RoleInfoBody::of(&i).isNeutral.get()) } }
own_fn! { pub fn isKiller = call Net::M_isKiller; (player: PlayerControl) -> bool {
    player.Data().Role().IsImpostor() || isNeutral(player) && ![&d::Jester::jester, &d::Arsonist::arsonist, &d::Vulture::vulture, &d::Lawyer::lawyer, &d::Pursuer::pursuer].iter().any(|r| r.get() == player)
} }
own_fn! { pub fn isEvil = call Net::M_isEvil; (player: PlayerControl) -> bool { player.Data().Role().IsImpostor() || isNeutral(player) } }
own_fn! { pub fn toggleZoom = call Net::M_toggleZoom; (reset: bool) {
    let size = if reset || d::Helpers::zoomOutStatus.get() { 3.0 } else { 12.0 };
    let out = !d::Helpers::zoomOutStatus.get() && !reset;
    d::Helpers::zoomOutStatus.set(out);
    Camera::main().set_orthographicSize(size);
    // The UI is scaled too, else we cant click the buttons. Downside: map is super small.
    for c in Camera::allCameras().iter() { if c.alive() && c.gameObject().name().to_string() == "UI Camera" { c.set_orthographicSize(size); } }
    let button = GameObject::Find("TOGGLEZOOMBUTTON");
    if button.alive() {
        let part = |name: &str, file: &str| button.transform().Find(name).gameObject().get::<SpriteRenderer>().set_sprite(crate::pictures::load(file, 100.0));
        part("Inactive", if out { "Plus_Button.png" } else { "Minus_Button.png" });
        part("Active", if out { "Plus_ButtonActive.png" } else { "Minus_ButtonActive.png" });
        button.transform().set_localScale(Vector3::new(1.2, 1.2, 1.0) * if out { 4.0 } else { 1.0 });
    }
    // This will move button positions to the correct position.
    resolution_changed();
} }
own_fn! { pub fn hasImpVision = call Net::M_hasImpVision; (player: NetworkedPlayerInfo) -> bool {
    let id = player.PlayerId();
    let is = |r: &Var<PlayerControl>| r.get().alive() && r.get().PlayerId() == id;
    player.Role().IsImpostor() || d::Jackal::hasImpostorVision.get() && (is(&d::Jackal::jackal) || d::Jackal::formerJackals.get().own().any(|x| x.PlayerId() == id)) || d::Sidekick::hasImpostorVision.get() && is(&d::Sidekick::sidekick)
        || d::Spy::hasImpostorVision.get() && is(&d::Spy::spy) || d::Jester::hasImpostorVision.get() && is(&d::Jester::jester) || d::Thief::hasImpostorVision.get() && is(&d::Thief::thief)
} }
/// ResolutionManager.ResolutionChanged.Invoke with what the screen has now
pub fn resolution_changed() { let (w, h) = (Screen::width(), Screen::height()); let (aspect, full) = (w as f32 / h as f32, Screen::fullScreen()); invoke_raw(ResolutionManager::ResolutionChanged(), &[&raw const aspect as _, &raw const w as _, &raw const h as _, &raw const full as _]); }
