//! PlayerControlPatch.cs, first part: whom a role aims at, and the outlines of players and vents.
use crate::glow;
use tor::PlayerControlFixedUpdatePatch as Net;
use tor_rules::prelude::*;

const NONE: PlayerControl = PlayerControl::NULL;
const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
/// `role != null && role == LocalPlayer`
pub fn mine(role: &Var<PlayerControl>) -> bool { let p = role.get(); p.alive() && p == me() }
fn some_if(on: &Var<bool>, p: &Var<PlayerControl>) -> PlayerControl { if on.get() { p.get() } else { NONE } }

own_fn! { pub fn setTarget = call Net::M_setTarget; (onlyCrewmates: bool, targetPlayersInVents: bool, untargetablePlayers: List_PlayerControl, targetingPlayer: PlayerControl) -> PlayerControl {
    let mut near = GameOptionsData::KillDistances().get(GameOptionsManager::Instance().currentNormalGameOptions().KillDistance().clamp(0, 2) as usize);
    if !d::MapUtilities::CachedShipStatus.get().alive() { return NONE; }
    let from = if targetingPlayer.alive() { targetingPlayer } else { me() };
    if from.Data().IsDead() { return NONE; }
    let (own, here, mask) = (from.PlayerId(), from.GetTruePosition(), Constants::ShipAndObjectsMask());
    let (mut best, mut spared) = (NONE, None);
    for i in GameData::Instance().AllPlayers().iter() {
        if i.Disconnected() || i.PlayerId() == own || i.IsDead() || onlyCrewmates && i.Role().IsImpostor() { continue; }
        let p = i.Object();
        if !p.alive() || p.inVent() && !targetPlayersInVents { continue; }
        let way = p.GetTruePosition() - here;
        let far = way.magnitude();
        if far > near { continue; }
        // the list is only read when somebody is near at all
        if spared.get_or_insert_with(|| if untargetablePlayers.is_null() { Vec::new() } else { untargetablePlayers.to_vec() }).contains(&p) { continue; }
        if !PhysicsHelpers::AnyNonTriggersBetween(here, way.normalized(), far, mask) { best = p; near = far; }
    }
    best
} }
/// setTarget() without a list
fn aim() -> PlayerControl { setTarget(false, false, List_PlayerControl::NULL, NONE) }
fn aim_but(crew_only: bool, in_vents: bool, spared: impl IntoIterator<Item = PlayerControl>) -> PlayerControl {
    setTarget(crew_only, in_vents, List_PlayerControl::made(spared.into_iter().filter(|p| !p.is_null())), NONE)
}
own_fn! { pub fn setPlayerOutline = call Net::M_setPlayerOutline; (target: PlayerControl, color: Color) {
    if let Some(r) = glow::body(target) { glow::outline(r.material(), Some(color.alpha(Chameleon::visibility(target.PlayerId())))); }
} }

own_fn! { pub fn setBasePlayerOutlines = call Net::M_setBasePlayerOutlines; () {
    let shown = Camouflager::camouflageTimer.get() <= 0.0 && !Helpers::MushroomSabotageActive();
    let (morphling, as_who) = (Morphling::morphling.get(), Morphling::morphTarget.get());
    let morphed = as_who.alive() && Morphling::morphTimer.get() > 0.0;
    let first = if TORMapOptions::shieldFirstKill.get() { TORMapOptions::firstKillPlayer.get() } else { NONE };
    let ghost = me().Data().IsDead();
    for p in players() {
        let Some(r) = glow::body(p) else { continue };
        let with = if shown && first.alive() && first == (if morphed && p == morphling { as_who } else { p }) { Some(Color::new(0.0, 0.0, 1.0, 1.0)) }
            else if shown && Medic::shieldVisible(p) { Some(Medic::shieldedColor.get()) }
            else if ghost && p == Armored::armored.get() && !Armored::isBrokenArmor.get() { Some(YELLOW) }
            else { None };
        glow::outline(r.material(), with);
    }
} }

own_fn! { pub fn medicSetTarget = call Net::M_medicSetTarget; () {
    if !mine(&Medic::medic) { return; }
    let p = aim();
    Medic::currentTarget.set(p);
    if !Medic::usedShield.get() { setPlayerOutline(p, Medic::shieldedColor.get()); }
} }
own_fn! { pub fn shifterSetTarget = call Net::M_shifterSetTarget; () {
    if !mine(&Shifter::shifter) { return; }
    let p = aim();
    Shifter::currentTarget.set(p);
    if !Shifter::futureShift.get().alive() { setPlayerOutline(p, YELLOW); }
} }
own_fn! { pub fn trackerSetTarget = call Net::M_trackerSetTarget; () {
    if !mine(&Tracker::tracker) { return; }
    let p = aim();
    Tracker::currentTarget.set(p);
    if !Tracker::usedTracker.get() { setPlayerOutline(p, Tracker::color.get()); }
} }
/// Whoever simply takes the closest player.
fn simple(role: &Var<PlayerControl>, target: &Var<PlayerControl>, color: &Var<Color>) {
    if !mine(role) { return; }
    let p = aim();
    target.set(p);
    setPlayerOutline(p, color.get());
}
own_fn! { pub fn morphlingSetTarget = call Net::M_morphlingSetTarget; () { simple(&Morphling::morphling, &Morphling::currentTarget, &Morphling::color); } }
own_fn! { pub fn sheriffSetTarget = call Net::M_sheriffSetTarget; () { simple(&Sheriff::sheriff, &Sheriff::currentTarget, &Sheriff::color); } }
own_fn! { pub fn deputySetTarget = call Net::M_deputySetTarget; () { simple(&Deputy::deputy, &Deputy::currentTarget, &Deputy::color); } }
own_fn! { pub fn pursuerSetTarget = call Net::M_pursuerSetTarget; () { simple(&Pursuer::pursuer, &Pursuer::target, &Pursuer::color); } }

/// Whom an Impostor may kill: nobody who looks like one of them.
fn red_target() -> PlayerControl {
    if !(Spy::spy.get().alive() || Sidekick::wasSpy.get() || Jackal::wasSpy.get()) {
        return aim_but(true, true, [some_if(&Sidekick::wasImpostor, &Sidekick::sidekick), some_if(&Jackal::wasImpostor, &Jackal::jackal)]);
    }
    if Spy::impostorsCanKillAnyone.get() { return setTarget(false, true, List_PlayerControl::NULL, NONE); }
    aim_but(true, true, [Spy::spy.get(), some_if(&Sidekick::wasTeamRed, &Sidekick::sidekick), some_if(&Jackal::wasTeamRed, &Jackal::jackal)])
}
own_fn! { pub fn vampireSetTarget = call Net::M_vampireSetTarget; () {
    if !mine(&Vampire::vampire) { return; }
    let p = red_target();
    let near = |g: &Garlic| GarlicBody::of(g).garlic.get().transform().position().xy().distance(p.transform().position().xy()) <= 1.91;
    Vampire::targetNearGarlic.set(p.alive() && d::Garlic::garlics.get().own().any(near));
    Vampire::currentTarget.set(p);
    setPlayerOutline(p, Vampire::color.get());
} }
own_fn! { pub fn impostorSetTarget = call Net::M_impostorSetTarget; () {
    let (me, button) = (me(), HudManager::Instance().KillButton());
    // SetTarget draws the outline as well
    button.SetTarget(if me.Data().Role().IsImpostor() && me.CanMove() && !me.Data().IsDead() { red_target() } else { NONE });
} }

/// The Mini cannot be killed as long as it is small.
fn small_mini() -> PlayerControl { if Mini::mini.get().alive() && !Mini::isGrownUp() { Mini::mini.get() } else { NONE } }
own_fn! { pub fn jackalSetTarget = call Net::M_jackalSetTarget; () {
    if !mine(&Jackal::jackal) { return; }
    // The Sidekick is only spared if the Jackal can make one out of an Impostor
    let p = aim_but(false, false, [some_if(&Jackal::canCreateSidekickFromImpostor, &Sidekick::sidekick), small_mini()]);
    Jackal::currentTarget.set(p);
    setPlayerOutline(p, Palette::ImpostorRed());
} }
own_fn! { pub fn sidekickSetTarget = call Net::M_sidekickSetTarget; () {
    if !mine(&Sidekick::sidekick) { return; }
    let p = aim_but(false, false, [Jackal::jackal.get(), small_mini()]);
    Sidekick::currentTarget.set(p);
    if Sidekick::canKill.get() { setPlayerOutline(p, Palette::ImpostorRed()); }
} }
own_fn! { pub fn thiefSetTarget = call Net::M_thiefSetTarget; () {
    if !mine(&Thief::thief) { return; }
    let p = aim_but(false, false, [small_mini()]);
    Thief::currentTarget.set(p);
    setPlayerOutline(p, Thief::color.get());
} }
/// Spy and the members of team Jackal who look red
fn looks_red() -> [PlayerControl; 3] { [Spy::spy.get(), some_if(&Sidekick::wasTeamRed, &Sidekick::sidekick), some_if(&Jackal::wasTeamRed, &Jackal::jackal)] }
own_fn! { pub fn eraserSetTarget = call Net::M_eraserSetTarget; () {
    if !mine(&Eraser::eraser) { return; }
    let any = Eraser::canEraseAnyone.get();
    let p = aim_but(!any, false, if any { [NONE; 3] } else { looks_red() });
    Eraser::currentTarget.set(p);
    setPlayerOutline(p, Eraser::color.get());
} }
own_fn! { pub fn witchSetTarget = call Net::M_witchSetTarget; () {
    if !mine(&Witch::witch) { return; }
    let (casting, any) = (Witch::spellCastingTarget.get(), Witch::canSpellAnyone.get());
    let p = if casting.alive() { aim_but(!any, false, players().filter(|p| p.PlayerId() != casting.PlayerId())) } // stay on the one the spell is cast on
        else { aim_but(!any, false, if any { [NONE; 3] } else { looks_red() }) }; // also those who are spelled already, to hide spells that were blanks or blocked by shields
    Witch::currentTarget.set(p);
    setPlayerOutline(p, Witch::color.get());
} }
own_fn! { pub fn ninjaSetTarget = call Net::M_ninjaSetTarget; () {
    if !mine(&Ninja::ninja) { return; }
    let any = Spy::impostorsCanKillAnyone.get();
    let spared = if any { [NONE; 3] } else { looks_red() };
    let p = aim_but(!Spy::spy.get().alive() || !any, false, spared.into_iter().chain([small_mini()]));
    Ninja::currentTarget.set(p);
    setPlayerOutline(p, Ninja::color.get());
} }
own_fn! { pub fn arsonistSetTarget = call Net::M_arsonistSetTarget; () {
    if !mine(&Arsonist::arsonist) { return; }
    let now = Arsonist::douseTarget.get();
    let p = if now.alive() { aim_but(false, false, players().filter(|p| p.PlayerId() != now.PlayerId())) } else { setTarget(false, false, Arsonist::dousedPlayers.get(), NONE) };
    Arsonist::currentTarget.set(p);
    if p.alive() { setPlayerOutline(p, Arsonist::color.get()); }
} }
own_fn! { pub fn warlockSetTarget = call Net::M_warlockSetTarget; () {
    if !mine(&Warlock::warlock) { return; }
    let victim = Warlock::curseVictim.get();
    // If the cursed victim is disconnected or dead reset the curse so a new curse can be applied
    if victim.alive() && (victim.Data().Disconnected() || victim.Data().IsDead()) { Warlock::resetCurse(); }
    let victim = Warlock::curseVictim.get();
    let (p, target) = if victim.alive() { (setTarget(false, false, List_PlayerControl::NULL, victim), &Warlock::curseVictimTarget) } else { (aim(), &Warlock::currentTarget) };
    target.set(p);
    setPlayerOutline(p, Warlock::color.get());
} }

own_fn! { pub fn securityGuardSetTarget = call Net::M_securityGuardSetTarget; () {
    if !mine(&SecurityGuard::securityGuard) { return; }
    let ship = d::MapUtilities::CachedShipStatus.get();
    if !ship.alive() || ship.AllVents().is_null() { return; }
    let (here, mut best, mut close) = (me().GetTruePosition(), Vent::NULL, f32::MAX);
    for v in ship.AllVents().iter() {
        let far = v.transform().position().xy().distance(here);
        if far > v.UsableDistance() || far >= close { continue; }
        let name = v.gameObject().name().to_string();
        if ["JackInTheBoxVent_", "SealedVent_", "FutureSealedVent_"].iter().any(|n| name.starts_with(n)) { continue; }
        if v.Id() == 9 && SubmergedCompatibility::IsSubmerged() { continue; } // cannot seal submergeds exit only vent!
        close = far;
        best = v;
    }
    SecurityGuard::ventTarget.set(best);
} }
own_fn! { pub fn mediumSetTarget = call Net::M_mediumSetTarget; () {
    let (bodies, ship) = (Medium::deadBodies.get(), d::MapUtilities::CachedShipStatus.get());
    if !mine(&Medium::medium) || Medium::medium.get().Data().IsDead() || bodies.is_null() || !ship.alive() || ship.AllVents().is_null() || ship.AllVents().len() == 0 { return; }
    let (here, mut best, mut close) = (me().GetTruePosition(), DeadPlayer::NULL, f32::MAX);
    let reach = ship.AllVents().get(0).UsableDistance();
    for b in List_Tuple_DeadPlayer_Vector3(bodies).to_vec() {
        let b = SoulBody::of(&b);
        let far = b.m_Item2.get().xy().distance(here);
        if far <= reach && far < close { close = far; best = b.m_Item1.get(); }
    }
    Medium::target.set(best);
} }
own_fn! { pub fn engineerUpdate = call Net::M_engineerUpdate; () {
    let (me, ship) = (me(), d::MapUtilities::CachedShipStatus.get());
    let jackal = Engineer::highlightForTeamJackal.get() && (me == Jackal::jackal.get() || me == Sidekick::sidekick.get());
    if !(jackal || Engineer::highlightForImpostors.get() && me.Data().Role().IsImpostor()) || !ship.alive() || ship.AllVents().is_null() { return; }
    let engineer = Engineer::engineer.get();
    let inside = engineer.alive() && engineer.inVent();
    for v in ship.AllVents().iter() {
        if !v.alive() || !v.myRend().alive() { continue; }
        let m = v.myRend().material();
        if !m.alive() { continue; }
        if inside { glow::outline(m, Some(Engineer::color.get())); }
        else if m.GetColor_Int32(glow::ids()[2]) != RED { glow::outline(m, None); }
    }
} }
