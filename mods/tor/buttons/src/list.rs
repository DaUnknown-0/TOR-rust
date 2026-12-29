//! Buttons.cs: every button of the roles and what a click on it does.
//! A button is one `put(slot, New { .. })`; what it does are plain functions, so nothing is kept alive between two rounds.
use crate::button::{self, RUNNING};
use crate::things::{boxes, portal};
use d::ButtonPositions as At;
use d::HudManagerStartPatch::*;
use d::{Bomb, EventUtility as EventState, Hunted as HuntedState, Hunter as HunterState, JackInTheBox, Portal, PropHunt as PropState};
use tor::HudManagerStartPatch as Net;
use tor::MurderAttemptResult as Attempt;
use tor::RPCProcedure_GhostInfoTypes as Told;
use tor_rules::prelude::*;

type Slot = Var<CustomButton>;

// ---------------------------------------------------------------------------------------------- a button

struct New {
    picture: Sprite,
    at: Vector3,
    key: Option<KeyCode>,
    /// The left side of the screen
    mirror: bool,
    text: &'static str,
    click: fn(),
    /// Does the own player have it?
    has: fn() -> bool,
    could: fn() -> bool,
    /// The end of a meeting
    meeting: fn(),
    /// How long a click works, and what then
    lasts: Option<(f32, fn())>,
}
fn new_button() -> New { New { picture: Sprite::NULL, at: Vector3::ZERO, key: None, mirror: false, text: "", click: || {}, has: || false, could: || true, meeting: || {}, lasts: None } }

extern "C" fn run(f: usize) { static COUNT: il2::hook::Count = il2::hook::Count::new(); COUNT.run("click", (), || unsafe { core::mem::transmute::<usize, fn()>(f)() }) }
extern "C" fn ask(f: usize) -> i32 { static COUNT: il2::hook::Count = il2::hook::Count::new(); COUNT.run("question of a button", 0, || unsafe { core::mem::transmute::<usize, fn() -> bool>(f)() } as i32) }
fn act(f: fn()) -> Managed { il2::host::action(run, f as usize) }
fn question(f: fn() -> bool) -> Managed { il2::host::func_bool(ask, f as usize) }

fn put(slot: &Slot, n: New) {
    let (lasts, end) = n.lasts.unwrap_or((0.0, || {}));
    slot.set(button::with_effect(act(n.click), question(n.has), question(n.could), act(n.meeting), n.picture, n.at, hud(), n.key.map(|k| k.0), n.lasts.is_some(), lasts, act(end), n.mirror, Str::new(n.text)));
}

/// What the functions of a button do with it
trait Do {
    fn on<R>(&self, f: impl FnOnce(&CustomButtonBody) -> R) -> R;
    /// The cooldown begins.
    fn full(&self) { self.on(|b| b.Timer.set(b.MaxTimer.get())); }
    /// The effect is over, the numbers are white again.
    fn calm(&self) { self.on(|b| { b.isEffectActive.set(false); b.actionButton.get().cooldownTimerText().set_color(Palette::EnabledColor()); }); }
    fn reset(&self) { self.full(); self.calm(); }
    fn wait(&self, s: f32) { self.on(|b| b.Timer.set(s)); }
    fn works(&self) -> bool { self.on(|b| b.isEffectActive.get()) }
    /// The target is gone while the effect runs.
    fn stop(&self) { self.on(|b| { b.Timer.set(0.0); b.isEffectActive.set(false); }); }
    fn effect(&self, on: bool) { self.on(|b| b.HasEffect.set(on)); }
    fn look(&self, s: Sprite) { self.on(|b| b.Sprite.set(s)); }
    fn face(&self) -> SpriteRenderer { self.on(|b| b.actionButton.get().graphic()) }
    fn name(&self, s: &str) { self.on(|b| b.buttonText.set(Str::new(s))); }
    fn action(&self) -> ActionButton { self.on(|b| b.actionButton.get()) }
}
impl Do for Slot { fn on<R>(&self, f: impl FnOnce(&CustomButtonBody) -> R) -> R { let b = self.get(); f(CustomButtonBody::of(&b)) } }

/// The small number over a button
fn counter(slot: &Slot, text: &Var<TMP_Text>, by: Vector3) {
    let from: TMP_Text = slot.action().cooldownTimerText().up();
    let t = instantiate(from, from.transform().parent());
    t.set_text("");
    t.set_enableWordWrapping(false);
    t.transform().set_localScale(Vector3::new(0.5, 0.5, 0.5));
    t.transform().set_localPosition(t.transform().localPosition() + by);
    text.set(t);
}
const ABOVE: Vector3 = Vector3::new(-0.05, 0.7, 0.0);
const LOWER: Vector3 = Vector3::new(-0.05, 0.55, -1.0);
fn count(text: &Var<TMP_Text>, s: String) { if let Some(t) = text.get().live() { say(t, &s); } }

// ---------------------------------------------------------------------------------------------- what they have in common

fn hud() -> HudManager { HudManager::Instance() }
fn dead() -> bool { me().Data().IsDead() }
/// The own player has this role and lives.
fn mine(role: &Var<PlayerControl>) -> bool { let p = role.get(); p.alive() && p == me() && !dead() }
fn moves() -> bool { me().CanMove() }
fn some(p: &Var<PlayerControl>) -> bool { p.get().alive() }
fn here() -> Vector3 { me().transform().position() }
fn map_id() -> u8 { GameOptionsManager::Instance().currentNormalGameOptions().MapId() }
fn halt() { me().NetTransform().Halt(); } // Stop current movement
fn kill_picture() -> Sprite { hud().KillButton().graphic().sprite() }
fn body_near() -> bool { hud().ReportButton().graphic().color() == Palette::EnabledColor() }
fn attempt(killer: PlayerControl, target: PlayerControl) -> Attempt { Helpers::checkMuderAttempt(killer, target, false, false, false, false) }
fn kill(killer: u8, target: u8) {
    send(CustomRPC::UncheckedMurderPlayer, |w| { w.Write_Byte(killer); w.Write_Byte(target); w.Write_Byte(u8::MAX); });
    RPCProcedure::uncheckedMurderPlayer(killer, target, u8::MAX);
}
fn note(kind: Told, player: u8) { tell_ghosts(kind, |w| w.Write_Byte(player)); }
/// A place as the messages of The Other Roles have it: x and y, eight bytes. It goes out in the order of the other messages of the player.
fn tell_place(id: CustomRPC, at: Vector3, first: Option<u8>) -> Array_u8 {
    let mut b = [0u8; 8];
    b[..4].copy_from_slice(&at.x.to_le_bytes());
    b[4..].copy_from_slice(&at.y.to_le_bytes());
    let w = AmongUsClient::Instance().StartRpc(me().NetId(), id.0 as u8, SendOption::Reliable);
    if let Some(f) = first { w.Write_Byte(f); }
    w.WriteBytesAndSize(bytes(&b));
    w.EndMessage();
    Array_u8::made(b)
}
/// Janitor, Cleaner, Vulture: the body in front of the player disappears.
fn clean(by: PlayerControl) -> bool {
    let me = me();
    let (here, reach) = (me.GetTruePosition(), me.MaxReportDistance());
    for c in Physics2D::OverlapCircleAll(here, reach, Constants::PlayersOnlyMask()).iter() {
        let Some(b) = c.get::<DeadBody>().live() else { continue };
        let at = b.TruePosition();
        if b.Reported() || at.distance(here) > reach || !me.CanMove() || PhysicsHelpers::AnythingBetween(here, at, Constants::ShipAndObjectsMask(), false) { continue; }
        let (body, by) = (GameData::Instance().GetPlayerById(b.ParentId()).PlayerId(), by.PlayerId());
        send(CustomRPC::CleanBody, |w| { w.Write_Byte(body); w.Write_Byte(by); });
        RPCProcedure::cleanBody(body, by);
        return true;
    }
    false
}
fn map_open() -> bool { MapBehaviour::Instance().live().is_some_and(|m| m.isActiveAndEnabled()) }
fn open_admin(bodies: bool) { if !map_open() { hud().InitMap(); MapBehaviour::Instance().ShowCountOverlay(true, true, bodies); } }
fn close_admin() { if map_open() { MapBehaviour::Instance().Close(); } }
/// The minigame of a console of the map (vitals, cameras, door log), wherever the player stands. False when the map has none.
fn open_console(slot: &Var<Minigame>, names: &[&str]) -> bool {
    let Some(camera) = Camera::main().live().map(|c| c.transform()) else { return false };
    if !slot.get().alive() {
        let Some(c) = UObject::find_all::<SystemConsole>(false).iter().find(|c| { let n = c.gameObject().name().to_string(); names.iter().any(|x| n.contains(x)) }) else { return false };
        slot.set(instantiate(c.MinigamePrefab(), camera));
    }
    let g = slot.get();
    g.transform().SetParent_Transform_Boolean(camera, false);
    g.transform().set_localPosition(Vector3::new(0.0, 0.0, -50.0));
    g.Begin(PlayerTask::NULL);
    true
}
fn close_console(slot: &Var<Minigame>) { if Minigame::Instance().alive() && slot.get().alive() { slot.get().ForceClose(); } }
/// A sabotage that somebody can repair
fn broken() -> bool {
    use TaskTypes as T;
    let air = if SubmergedCompatibility::IsSubmerged() { Some(SubmergedCompatibility::RetrieveOxygenMask()) } else { None };
    me().myTasks().iter().map(|t| t.TaskType()).any(|t| matches!(t, T::FixLights | T::RestoreOxy | T::ResetReactor | T::ResetSeismic | T::FixComms | T::StopCharles) || Some(t) == air)
}
fn floor_of(at: Vector3) { if SubmergedCompatibility::IsSubmerged() { SubmergedCompatibility::ChangeFloor(at.y > -7.0); } }
fn marked() -> Option<Vector3> { match own::value(&Yoyo::markedLocation.get()) { Some(&own::Value::At(v)) => Some(v), _ => None } }

// ---------------------------------------------------------------------------------------------- called by others

own_fn! { pub fn setCustomButtonCooldowns = call Net::M_setCustomButtonCooldowns; () {
    if !initialized.get() && !(HudManager::InstanceExists() && il2::hook::guard(|| createButtonsPostfix(hud())).is_ok()) {
        return il2::warning!("Button cooldowns not set, either the gamemode does not require them or there's something wrong.");
    }
    for (b, max) in [
        (&engineerRepairButton, 0.0), (&janitorCleanButton, Janitor::cooldown.get()), (&sheriffKillButton, Sheriff::cooldown.get()), (&deputyHandcuffButton, Deputy::handcuffCooldown.get()),
        (&timeMasterShieldButton, TimeMaster::cooldown.get()), (&medicShieldButton, 0.0), (&shifterShiftButton, 0.0), (&morphlingButton, Morphling::cooldown.get()),
        (&camouflagerButton, Camouflager::cooldown.get()), (&portalmakerPlacePortalButton, Portalmaker::cooldown.get()), (&usePortalButton, Portalmaker::usePortalCooldown.get()),
        (&portalmakerMoveToPortalButton, Portalmaker::usePortalCooldown.get()), (&hackerButton, Hacker::cooldown.get()), (&hackerVitalsButton, Hacker::cooldown.get()),
        (&hackerAdminTableButton, Hacker::cooldown.get()), (&vampireKillButton, Vampire::cooldown.get()), (&trackerTrackPlayerButton, 0.0), (&garlicButton, 0.0),
        (&jackalKillButton, Jackal::cooldown.get()), (&sidekickKillButton, Sidekick::cooldown.get()), (&jackalSidekickButton, Jackal::createSidekickCooldown.get()),
        (&eraserButton, Eraser::cooldown.get()), (&placeJackInTheBoxButton, Trickster::placeBoxCooldown.get()), (&lightsOutButton, Trickster::lightsOutCooldown.get()),
        (&cleanerCleanButton, Cleaner::cooldown.get()), (&warlockCurseButton, Warlock::cooldown.get()), (&securityGuardButton, SecurityGuard::cooldown.get()),
        (&securityGuardCamButton, SecurityGuard::cooldown.get()), (&arsonistButton, Arsonist::cooldown.get()), (&vultureEatButton, Vulture::cooldown.get()),
        (&mediumButton, Medium::cooldown.get()), (&pursuerButton, Pursuer::cooldown.get()), (&trackerTrackCorpsesButton, Tracker::corpsesTrackingCooldown.get()),
        (&witchSpellButton, Witch::cooldown.get()), (&ninjaButton, Ninja::cooldown.get()), (&thiefKillButton, Thief::cooldown.get()),
        (&mayorMeetingButton, GameManager::Instance().LogicOptions().GetEmergencyCooldown() as f32), (&trapperButton, Trapper::cooldown.get()), (&bomberButton, Bomber::bombCooldown.get()),
        (&yoyoButton, Yoyo::markCooldown.get()), (&yoyoAdminTableButton, Yoyo::adminCooldown.get()), (&hunterLighterButton, HunterState::lightCooldown.get()),
        (&hunterAdminTableButton, HunterState::AdminCooldown.get()), (&hunterArrowButton, HunterState::ArrowCooldown.get()), (&huntedShieldButton, HuntedState::shieldCooldown.get()),
        (&defuseButton, 0.0), (&propDisguiseButton, 1.0), (&propHuntUnstuckButton, PropState::unstuckCooldown.get()), (&propHuntRevealButton, PropState::revealCooldown.get()),
        (&propHuntInvisButton, PropState::invisCooldown.get()), (&propHuntSpeedboostButton, PropState::speedboostCooldown.get()), (&propHuntAdminButton, PropState::adminCooldown.get()),
        (&propHuntFindButton, PropState::findCooldown.get()), (&zoomOutButton, 0.0),
    ] { b.on(|b| b.MaxTimer.set(max)); }
    for (b, lasts) in [
        (&yoyoAdminTableButton, 10.0), (&timeMasterShieldButton, TimeMaster::shieldDuration.get()), (&hackerButton, Hacker::duration.get()), (&hackerVitalsButton, Hacker::duration.get()),
        (&hackerAdminTableButton, Hacker::duration.get()), (&vampireKillButton, Vampire::delay.get()), (&camouflagerButton, Camouflager::duration.get()), (&morphlingButton, Morphling::duration.get()),
        (&lightsOutButton, Trickster::lightsOutDuration.get()), (&arsonistButton, Arsonist::duration.get()), (&mediumButton, Medium::duration.get()),
        (&trackerTrackCorpsesButton, Tracker::corpsesTrackingDuration.get()), (&witchSpellButton, Witch::spellCastingDuration.get()), (&securityGuardCamButton, SecurityGuard::duration.get()),
        (&hunterLighterButton, HunterState::lightDuration.get()), (&hunterArrowButton, HunterState::ArrowDuration.get()), (&huntedShieldButton, HuntedState::shieldDuration.get()),
        (&defuseButton, Bomber::defuseDuration.get()), (&bomberButton, Bomber::destructionTime.get() + Bomber::bombActiveAfter.get()), (&propHuntUnstuckButton, PropState::unstuckDuration.get()),
        (&propHuntRevealButton, PropState::revealDuration.get()), (&propHuntInvisButton, PropState::invisDuration.get()), (&propHuntSpeedboostButton, PropState::speedboostDuration.get()),
        (&propHuntAdminButton, PropState::adminDuration.get()), (&propHuntFindButton, PropState::findDuration.get()),
    ] { b.on(|b| b.EffectDuration.set(lasts)); }
    defuseButton.wait(0.0);
    // Already set the timer to the max, as the button is enabled during the game and not available at the start
    lightsOutButton.full();
} }
own_fn! { pub fn resetTimeMasterButton = call Net::M_resetTimeMasterButton; () { timeMasterShieldButton.reset(); SoundEffectsManager::stop("timemasterShield"); } }
own_fn! { pub fn resetHuntedRewindButton = call Net::M_resetHuntedRewindButton; () { huntedShieldButton.reset(); SoundEffectsManager::stop("timemasterShield"); } }

/// The buttons a handcuffed player sees instead of his own, by player
static CUFFED: MainCell<RefCell<Vec<(u8, Vec<CustomButton>)>>> = MainCell::new(RefCell::new(Vec::new()));
fn replacement(for_button: &CustomButton, at: Option<Vector3>, could: Option<fn() -> bool>) -> CustomButton {
    let b = CustomButtonBody::of(for_button);
    let mut at = at.unwrap_or(b.PositionOffset.get()); // For non custom buttons, we can set these manually.
    at.z = -0.1;
    let could = could.map_or_else(|| b.CouldUse.get(), question);
    let new = button::with_effect(act(|| {}), question(|| true), could, act(|| {}), Deputy::getHandcuffedButtonSprite(), at, b.hudManager.get(), b.hotkey.get(), true, Deputy::handcuffDuration.get(), act(|| {}), b.mirror.get(), Str::new(""));
    let n = CustomButtonBody::of(&new);
    n.Timer.set(n.EffectDuration.get());
    n.actionButton.get().cooldownTimerText().set_color(RUNNING);
    n.isEffectActive.set(true);
    new
}
// Disables / Enables all Buttons (except the ones disabled in the Deputy class), and replaces them with new buttons.
own_fn! { pub fn setAllButtonsHandcuffedStatus = call Net::M_setAllButtonsHandcuffedStatus; (handcuffed: bool, reset: bool) {
    if reset { return CUFFED.borrow_mut().clear(); }
    let id = me().PlayerId();
    let all = d::CustomButton::buttons.get();
    let known = CUFFED.borrow().iter().position(|c| c.0 == id);
    match known {
        None if handcuffed => {
            CUFFED.borrow_mut().push((id, Vec::new()));
            let add = |new: CustomButton| if let Some(c) = CUFFED.borrow_mut().iter_mut().find(|c| c.0 == id) { c.1.push(new); };
            for b in all.to_vec() {
                let body = CustomButtonBody::of(&b);
                if own::ask(&body.HasButton.get()) { add(replacement(&b, None, None)); } // The new buttons are the only non-handcuffed buttons now!
                body.isHandcuffed.set(true);
            }
            // Non Custom (Vanilla) Buttons. The Originals are disabled / hidden in UpdatePatch.cs already, just need to replace them. Can use any button, as we replace onclick etc anyways.
            let any = arsonistButton.get();
            // Kill Button if enabled for the Role
            if hud().KillButton().isActiveAndEnabled() { add(replacement(&any, Some(At::upperRowRight.get()), Some(|| hud().KillButton().currentTarget().alive()))); }
            // Vent Button if enabled
            if Helpers::roleCanUseVents(me()) { add(replacement(&any, Some(At::upperRowCenter.get()), Some(|| hud().ImpostorVentButton().currentTarget().alive()))); }
            // Report Button
            let at = if me().Data().Role().IsImpostor() { At::lowerRowRight.get() } else { Vector3::new(-1.0, -0.06, 0.0) };
            add(replacement(&any, Some(at), Some(body_near)));
        }
        // Reset to original. Disables the replacements, enables the original buttons.
        Some(i) if !handcuffed => {
            let (_, new) = CUFFED.borrow_mut().remove(i);
            for b in new {
                CustomButtonBody::of(&b).HasButton.set(question(|| false));
                button::Update(b.clone()); // To make it disappear properly.
                all.remove(&b);
            }
            for b in all.to_vec() { CustomButtonBody::of(&b).isHandcuffed.set(false); }
        }
        _ => {}
    }
} }

/// The player whose outfit the Morphling has, small on the button. None: he disappears.
fn show_target(target: Option<PlayerControl>) {
    let Some(p) = target else {
        if targetDisplay.get().alive() { let g = targetDisplay.get().gameObject(); g.SetActive(false); destroy(g); targetDisplay.clear(); }
        return;
    };
    let button = morphlingButton.action();
    button.cooldownTimerText().transform().set_localPosition(Vector3::new(0.0, 0.0, -1.0)); // Before the poolable player
    let shown = instantiate(d::IntroCutsceneOnDestroyPatch::playerPrefab.get(), button.transform());
    targetDisplay.set(shown);
    let outfit = p.Data().DefaultOutfit();
    p.SetPlayerMaterialColors(shown.cosmetics().currentBodySprite().BodySprite());
    shown.SetSkin(outfit.SkinId(), outfit.ColorId());
    shown.SetHat(outfit.HatId(), outfit.ColorId());
    shown.cosmetics().nameText().set_text(""); // Hide the name!
    shown.transform().set_localPosition(Vector3::new(0.0, 0.22, -0.01));
    shown.transform().set_localScale(Vector3::new(0.33, 0.33, 0.33));
    Helpers::setSemiTransparent(shown, false, 0.25);
    shown.gameObject().SetActive(true);
}

own_fn! { pub fn Postfix = call Net::M_Postfix; (__instance: HudManager) {
    initialized.set(false);
    let _ = il2::hook::guard(|| createButtonsPostfix(__instance));
} }
patch! { BUTTONS = HudManager::M_Start, (this: HudManager); postfix { Postfix(this); } }

// ---------------------------------------------------------------------------------------------- the buttons

own_fn! { pub fn createButtonsPostfix = call Net::M_createButtonsPostfix; (__instance: HudManager) {
    // get map id, or raise error to wait...
    let third_map = map_id() == 3;
    crew();
    portals();
    killers();
    neutrals();
    late(third_map);
    modes();
    // Set the default (or settings from the previous game) timers / durations when spawning the buttons
    initialized.set(true);
    setCustomButtonCooldowns();
    CUFFED.borrow_mut().clear();
} }

fn crew() {
    // Engineer Repair
    put(&engineerRepairButton, New { picture: Engineer::getButtonSprite(), at: At::upperRowRight.get(), key: Some(KeyCode::F), click: || {
        engineerRepairButton.wait(0.0);
        send(CustomRPC::EngineerUsedRepair, |_| {});
        RPCProcedure::engineerUsedRepair();
        sound("engineerRepair");
        let fix = |what: SystemTypes, how: &[u8]| for h in how { Helpers::RpcRepairSystem(MapUtilities::CachedShipStatus.get(), what, *h); };
        for t in me().myTasks().copy() {
            match t.TaskType() {
                TaskTypes::FixLights => { send(CustomRPC::EngineerFixLights, |_| {}); RPCProcedure::engineerFixLights(); }
                TaskTypes::RestoreOxy => fix(SystemTypes::LifeSupp, &[64, 65]),
                TaskTypes::ResetReactor => fix(SystemTypes::Reactor, &[16]),
                TaskTypes::ResetSeismic => fix(SystemTypes::Laboratory, &[16]),
                TaskTypes::FixComms => fix(SystemTypes::Comms, &[16, 17]),
                TaskTypes::StopCharles => fix(SystemTypes::Reactor, &[16, 17]),
                t if SubmergedCompatibility::IsSubmerged() && t == SubmergedCompatibility::RetrieveOxygenMask() => { send(CustomRPC::EngineerFixSubmergedOxygen, |_| {}); RPCProcedure::engineerFixSubmergedOxygen(); }
                _ => {}
            }
        }
    }, has: || mine(&Engineer::engineer) && Engineer::remainingFixes.get() > 0, could: || broken() && Engineer::remainingFixes.get() > 0 && moves(), ..new_button() });

    // Janitor Clean
    put(&janitorCleanButton, New { picture: Janitor::getButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F),
        click: || if clean(Janitor::janitor.get()) { janitorCleanButton.full(); sound("cleanerClean"); },
        has: || mine(&Janitor::janitor), could: || body_near() && moves(), meeting: || janitorCleanButton.full(), ..new_button() });

    // Sheriff Kill
    put(&sheriffKillButton, New { picture: kill_picture(), at: At::upperRowRight.get(), key: Some(KeyCode::Q), click: || {
        let (sheriff, target) = (Sheriff::sheriff.get(), Sheriff::currentTarget.get());
        let result = attempt(sheriff, target);
        if result == Attempt::SuppressKill { return; }
        if result == Attempt::PerformKill {
            let dies = target.Data().Role().IsImpostor() && (target != Mini::mini.get() || Mini::isGrownUp()) || Sheriff::spyCanDieToSheriff.get() && Spy::spy.get() == target
                || Sheriff::canKillNeutrals.get() && Helpers::isNeutral(target) || Jackal::jackal.get() == target || Sidekick::sidekick.get() == target;
            let target = if dies { target.PlayerId() } else { me().PlayerId() };
            // Armored sheriff shot doesnt kill if backfired
            if target == sheriff.PlayerId() && Helpers::checkArmored(sheriff, true, true, true) { return; }
            kill(sheriff.Data().PlayerId(), target);
        }
        sheriffKillButton.full();
        Sheriff::currentTarget.clear();
    }, has: || mine(&Sheriff::sheriff), could: || some(&Sheriff::currentTarget) && moves(), meeting: || sheriffKillButton.full(), ..new_button() });

    // Deputy Handcuff
    fn promoted() -> bool { let s = Sheriff::sheriff.get(); s.alive() && s == me() && s == Sheriff::formerDeputy.get() }
    put(&deputyHandcuffButton, New { picture: Deputy::getButtonSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || {
        // If the deputy is now the sheriff, sheriffs target, else deputies target
        let target = if Sheriff::sheriff.get() == me() { Sheriff::currentTarget.get() } else { Deputy::currentTarget.get() }.PlayerId();
        send(CustomRPC::DeputyUsedHandcuffs, |w| w.Write_Byte(target));
        RPCProcedure::deputyUsedHandcuffs(target);
        Deputy::currentTarget.clear();
        deputyHandcuffButton.full();
        sound("deputyHandcuff");
    }, has: || mine(&Deputy::deputy) || promoted() && Deputy::keepsHandcuffsOnPromotion.get() && !dead(), could: || {
        let left = Deputy::remainingHandcuffs.get();
        count(&deputyButtonHandcuffsText, format!("{left}"));
        let deputy = Deputy::deputy.get();
        (deputy.alive() && deputy == me() && some(&Deputy::currentTarget) || promoted() && some(&Sheriff::currentTarget)) && left > 0.0 && moves()
    }, meeting: || deputyHandcuffButton.full(), ..new_button() });
    counter(&deputyHandcuffButton, &deputyButtonHandcuffsText, ABOVE);

    // Time Master Rewind Time
    put(&timeMasterShieldButton, New { picture: TimeMaster::getButtonSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || {
        send(CustomRPC::TimeMasterShield, |_| {});
        RPCProcedure::timeMasterShield();
        sound("timemasterShield");
    }, has: || mine(&TimeMaster::timeMaster), could: moves, meeting: || timeMasterShieldButton.reset(),
        lasts: Some((TimeMaster::shieldDuration.get(), || { timeMasterShieldButton.full(); SoundEffectsManager::stop("timemasterShield"); })), ..new_button() });

    // Medic Shield
    put(&medicShieldButton, New { picture: Medic::getButtonSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || {
        medicShieldButton.wait(0.0);
        let (later, target) = (Medic::setShieldAfterMeeting.get(), Medic::currentTarget.get().PlayerId());
        send(if later { CustomRPC::SetFutureShielded } else { CustomRPC::MedicSetShielded }, |w| w.Write_Byte(target));
        if later { RPCProcedure::setFutureShielded(target) } else { RPCProcedure::medicSetShielded(target) }
        Medic::meetingAfterShielding.set(false);
        sound("medicShield");
    }, has: || mine(&Medic::medic), could: || !Medic::usedShield.get() && some(&Medic::currentTarget) && moves(), ..new_button() });

    // Shifter shift
    put(&shifterShiftButton, New { picture: Shifter::getButtonSprite(), at: Vector3::new(0.0, 1.0, 0.0), mirror: true, click: || {
        let target = Shifter::currentTarget.get().PlayerId();
        send(CustomRPC::SetFutureShifted, |w| w.Write_Byte(target));
        RPCProcedure::setFutureShifted(target);
        sound("shifterShift");
    }, has: || mine(&Shifter::shifter) && !some(&Shifter::futureShift), could: || some(&Shifter::currentTarget) && !some(&Shifter::futureShift) && moves(), ..new_button() });

    // Morphling morph
    put(&morphlingButton, New { picture: Morphling::getSampleSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), click: || {
        if let Some(t) = Morphling::sampledTarget.get().live() {
            let t = t.PlayerId();
            send(CustomRPC::MorphlingMorph, |w| w.Write_Byte(t));
            RPCProcedure::morphlingMorph(t);
            Morphling::sampledTarget.clear();
            morphlingButton.on(|b| b.EffectDuration.set(Morphling::duration.get()));
            sound("morphlingMorph");
        } else if let Some(t) = Morphling::currentTarget.get().live() {
            Morphling::sampledTarget.set(t);
            morphlingButton.look(Morphling::getMorphSprite());
            morphlingButton.on(|b| b.EffectDuration.set(1.0));
            sound("morphlingSample");
            show_target(Some(t)); // Add poolable player to the button so that the target outfit is shown
        }
    }, has: || mine(&Morphling::morphling), could: || (some(&Morphling::currentTarget) || some(&Morphling::sampledTarget)) && moves() && !Helpers::MushroomSabotageActive(), meeting: || {
        morphlingButton.reset();
        morphlingButton.look(Morphling::getSampleSprite());
        Morphling::sampledTarget.clear();
        show_target(None);
    }, lasts: Some((Morphling::duration.get(), || if !some(&Morphling::sampledTarget) {
        morphlingButton.full();
        morphlingButton.look(Morphling::getSampleSprite());
        sound("morphlingMorph");
        show_target(None); // Reset the poolable player
    })), ..new_button() });

    // Camouflager camouflage
    put(&camouflagerButton, New { picture: Camouflager::getButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), click: || {
        send(CustomRPC::CamouflagerCamouflage, |_| {});
        RPCProcedure::camouflagerCamouflage();
        sound("morphlingMorph");
    }, has: || mine(&Camouflager::camouflager), could: moves, meeting: || camouflagerButton.reset(), lasts: Some((Camouflager::duration.get(), || { camouflagerButton.full(); sound("morphlingMorph"); })), ..new_button() });

    // Hacker button
    put(&hackerButton, New { picture: Hacker::getButtonSprite(), at: At::upperRowRight.get(), key: Some(KeyCode::F), click: || {
        Hacker::hackerTimer.set(Hacker::duration.get());
        sound("hackerHack");
    }, has: || mine(&Hacker::hacker), meeting: || hackerButton.reset(), lasts: Some((0.0, || hackerButton.full())), ..new_button() });
    put(&hackerAdminTableButton, New { picture: Hacker::getAdminSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::G), mirror: map_id() == 3, text: "ADMIN", click: || {
        open_admin(true);
        if Hacker::cantMove.get() { me().set_moveable(false); }
        halt();
        Hacker::chargesAdminTable.set(Hacker::chargesAdminTable.get() - 1);
    }, has: || mine(&Hacker::hacker), could: || {
        count(&hackerAdminTableChargesText, format!("{} / {}", Hacker::chargesAdminTable.get(), Hacker::toolsNumber.get()));
        Hacker::chargesAdminTable.get() > 0
    }, meeting: || hackerAdminTableButton.reset(), lasts: Some((0.0, || {
        hackerAdminTableButton.full();
        if !hackerVitalsButton.works() { me().set_moveable(true); }
        close_admin();
    })), ..new_button() });
    counter(&hackerAdminTableButton, &hackerAdminTableChargesText, ABOVE);
    fn vitals_name() -> &'static str { if Helpers::isMira() { "DOORLOG" } else { "VITALS" } }
    put(&hackerVitalsButton, New { picture: Hacker::getVitalsSprite(), at: At::lowerRowCenter.get(), key: Some(KeyCode::H), text: vitals_name(), click: || {
        if !(if map_id() != 1 { open_console(&Hacker::vitals, &["panel_vitals", "Vitals"]) } else { open_console(&Hacker::doorLog, &["SurvLogConsole"]) }) { return; }
        if Hacker::cantMove.get() { me().set_moveable(false); }
        halt();
        Hacker::chargesVitals.set(Hacker::chargesVitals.get() - 1);
    }, has: || mine(&Hacker::hacker) && !matches!(map_id(), 0 | 3), could: || {
        count(&hackerVitalsChargesText, format!("{} / {}", Hacker::chargesVitals.get(), Hacker::toolsNumber.get()));
        hackerVitalsButton.face().set_sprite(if Helpers::isMira() { Hacker::getLogSprite() } else { Hacker::getVitalsSprite() });
        hackerVitalsButton.action().OverrideText(vitals_name());
        Hacker::chargesVitals.get() > 0
    }, meeting: || hackerVitalsButton.reset(), lasts: Some((0.0, || {
        hackerVitalsButton.full();
        if !hackerAdminTableButton.works() { me().set_moveable(true); }
        close_console(if Helpers::isMira() { &Hacker::doorLog } else { &Hacker::vitals });
    })), ..new_button() });
    counter(&hackerVitalsButton, &hackerVitalsChargesText, ABOVE);

    // Tracker button
    put(&trackerTrackPlayerButton, New { picture: Tracker::getButtonSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || {
        let target = Tracker::currentTarget.get().PlayerId();
        send(CustomRPC::TrackerUsedTracker, |w| w.Write_Byte(target));
        RPCProcedure::trackerUsedTracker(target);
        sound("trackerTrackPlayer");
    }, has: || mine(&Tracker::tracker), could: || moves() && some(&Tracker::currentTarget) && !Tracker::usedTracker.get(), meeting: || {
        if Tracker::resetTargetAfterMeeting.get() { Tracker::resetTracked(); } else if Tracker::currentTarget.get().live().is_some_and(|t| t.Data().IsDead()) { Tracker::currentTarget.clear(); }
    }, ..new_button() });
    put(&trackerTrackCorpsesButton, New { picture: Tracker::getTrackCorpsesButtonSprite(), at: At::lowerRowCenter.get(), key: Some(KeyCode::G), click: || {
        Tracker::corpsesTrackingTimer.set(Tracker::corpsesTrackingDuration.get());
        sound("trackerTrackCorpses");
    }, has: || mine(&Tracker::tracker) && Tracker::canTrackCorpses.get(), could: moves, meeting: || trackerTrackCorpsesButton.reset(),
        lasts: Some((Tracker::corpsesTrackingDuration.get(), || trackerTrackCorpsesButton.full())), ..new_button() });
}

/// The bite: the others hear about it, the ghosts see how long it takes, then the victim dies wherever it is.
fn bite() {
    Vampire::bitten.set(Vampire::currentTarget.get());
    let set = |victim: u8, off: u8| { send(CustomRPC::VampireSetBitten, |w| { w.Write_Byte(victim); w.Write_Byte(off); }); RPCProcedure::vampireSetBitten(victim, off); };
    set(Vampire::bitten.get().PlayerId(), 0); // Notify players about bitten
    let mut last = Vampire::delay.get() as u8;
    lerp(hud(), Vampire::delay.get(), move |p| { // Delayed action
        let now = vampireKillButton.on(|b| b.Timer.get()) as u8;
        if now != last { last = now; note(Told::VampireTimer, now); }
        // Perform kill if possible and reset bitten (regardless whether the kill was successful or not)
        if p == 1.0 && Helpers::checkMurderAttemptAndKill(Vampire::vampire.get(), Vampire::bitten.get(), false, false, false, false) == Attempt::PerformKill { set(u8::MAX, u8::MAX); }
    });
    sound("vampireBite");
}

fn portals() {
    put(&vampireKillButton, New { picture: Vampire::getButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::Q), click: || {
        let (vampire, target) = (Vampire::vampire.get(), Vampire::currentTarget.get());
        match attempt(vampire, target) {
            Attempt::PerformKill if Vampire::targetNearGarlic.get() => {
                kill(vampire.PlayerId(), target.PlayerId());
                vampireKillButton.effect(false); // Block effect on this click
                vampireKillButton.full();
            }
            Attempt::PerformKill => { bite(); vampireKillButton.effect(true); } // Trigger effect on this click
            Attempt::BlankKill => { vampireKillButton.full(); vampireKillButton.effect(false); }
            _ => vampireKillButton.effect(false),
        }
    }, has: || mine(&Vampire::vampire), could: || {
        let (near, can) = (Vampire::targetNearGarlic.get(), Vampire::canKillNearGarlics.get());
        vampireKillButton.face().set_sprite(if near && can { kill_picture() } else { Vampire::getButtonSprite() });
        vampireKillButton.on(|b| b.showButtonText.set(near && can));
        some(&Vampire::currentTarget) && moves() && (!near || can)
    }, meeting: || vampireKillButton.reset(), lasts: Some((0.0, || vampireKillButton.full())), ..new_button() });
    vampireKillButton.effect(false);

    put(&garlicButton, New { picture: Vampire::getGarlicButtonSprite(), at: Vector3::new(0.0, -0.06, 0.0), mirror: true, click: || {
        Vampire::localPlacedGarlic.set(true);
        RPCProcedure::placeGarlic(&tell_place(CustomRPC::PlaceGarlic, here(), None));
        sound("garlic");
    }, has: || !Vampire::localPlacedGarlic.get() && !dead() && Vampire::garlicsActive.get() && !d::HideNSeek::isHideNSeekGM.get() && !PropState::isPropHuntGM.get(),
        could: || moves() && !Vampire::localPlacedGarlic.get(), ..new_button() });

    put(&portalmakerPlacePortalButton, New { picture: Portalmaker::getPlacePortalButtonSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || {
        portalmakerPlacePortalButton.full();
        RPCProcedure::placePortal(&tell_place(CustomRPC::PlacePortal, here(), None));
        sound("tricksterPlaceBox");
    }, has: || mine(&Portalmaker::portalmaker) && Portal::secondPortal.get().is_null(), could: || moves() && Portal::secondPortal.get().is_null(), meeting: || portalmakerPlacePortalButton.full(), ..new_button() });

    /// The player waits in the portal and stands at the other one in the middle of it.
    fn travel(how: u8, exit: Vector3) {
        let id = me().PlayerId();
        // Ghosts can portal too, but non-blocking and only with a local animation
        if !dead() { send(CustomRPC::UsePortal, |w| { w.Write_Byte(id); w.Write_Byte(how); }); }
        RPCProcedure::usePortal(id, how);
        usePortalButton.full();
        portalmakerMoveToPortalButton.wait(usePortalButton.on(|b| b.MaxTimer.get()));
        sound("portalUse");
        let mut there = false;
        lerp(hud(), Portal::teleportDuration.get(), move |p| { // Delayed action
            me().set_moveable(false);
            halt();
            // C# only looks between 0.50 and 0.53: with few frames nobody travels
            if p >= 0.5 && !there && !MeetingHud::Instance().alive() { floor_of(exit); me().NetTransform().RpcSnapTo(exit.xy()); there = true; }
            if p == 1.0 { me().set_moveable(true); }
        });
    }
    fn at_portal() -> bool { portal::locationNearEntry(here().xy()) }
    fn maker() -> bool { me() == Portalmaker::portalmaker.get() }
    put(&usePortalButton, New { picture: Portalmaker::getUsePortalButtonSprite(), at: Vector3::new(0.9, -0.06, 0.0), key: Some(KeyCode::J), mirror: true, click: || {
        let at = here();
        let solo = !at_portal();
        let (exit, entry) = if solo { (portal::at(true), at.xy()) } else { let e = portal::findExit(at.xy()); (Vector3::new(e.x, e.y, 0.0), portal::findEntry(at.xy())) };
        me().NetTransform().RpcSnapTo(entry);
        travel(solo as u8, exit);
    }, has: || {
        let ready = Portal::bothPlacedAndEnabled.get();
        if ready && maker() { count(&portalmakerButtonText1, if at_portal() || !Portalmaker::canPortalFromAnywhere.get() { String::new() } else { portal::first_room() }); }
        ready
    }, could: || moves() && (at_portal() || Portalmaker::canPortalFromAnywhere.get() && maker()) && !Portal::isTeleporting.get(), meeting: || usePortalButton.full(), ..new_button() });
    put(&portalmakerMoveToPortalButton, New { picture: Portalmaker::getUsePortalButtonSprite(), at: Vector3::new(0.9, 1.0, 0.0), key: Some(KeyCode::G), mirror: true, click: || travel(2, portal::at(false)),
        has: || Portalmaker::canPortalFromAnywhere.get() && Portal::bothPlacedAndEnabled.get() && maker(), could: || moves() && !at_portal() && !Portal::isTeleporting.get(),
        meeting: || portalmakerMoveToPortalButton.wait(usePortalButton.on(|b| b.MaxTimer.get())), ..new_button() });
    counter(&usePortalButton, &portalmakerButtonText1, LOWER);
    counter(&portalmakerMoveToPortalButton, &portalmakerButtonText2, LOWER);
}

fn killers() {
    // Jackal Sidekick Button
    put(&jackalSidekickButton, New { picture: Jackal::getSidekickButtonSprite(), at: At::lowerRowCenter.get(), key: Some(KeyCode::F), click: || {
        let target = Jackal::currentTarget.get().PlayerId();
        send(CustomRPC::JackalCreatesSidekick, |w| w.Write_Byte(target));
        RPCProcedure::jackalCreatesSidekick(target);
        sound("jackalSidekick");
    }, has: || Jackal::canCreateSidekick.get() && mine(&Jackal::jackal), could: || Jackal::canCreateSidekick.get() && some(&Jackal::currentTarget) && moves(), meeting: || jackalSidekickButton.full(), ..new_button() });
    fn strike(by: &Var<PlayerControl>, target: &Var<PlayerControl>, button: &Slot) {
        if Helpers::checkMurderAttemptAndKill(by.get(), target.get(), false, true, false, false) == Attempt::SuppressKill { return; }
        button.full();
        target.clear();
    }
    // Jackal Kill
    put(&jackalKillButton, New { picture: kill_picture(), at: At::upperRowRight.get(), key: Some(KeyCode::Q), click: || strike(&Jackal::jackal, &Jackal::currentTarget, &jackalKillButton),
        has: || mine(&Jackal::jackal), could: || some(&Jackal::currentTarget) && moves(), meeting: || jackalKillButton.full(), ..new_button() });
    // Sidekick Kill
    put(&sidekickKillButton, New { picture: kill_picture(), at: At::upperRowRight.get(), key: Some(KeyCode::Q), click: || strike(&Sidekick::sidekick, &Sidekick::currentTarget, &sidekickKillButton),
        has: || Sidekick::canKill.get() && mine(&Sidekick::sidekick), could: || some(&Sidekick::currentTarget) && moves(), meeting: || sidekickKillButton.full(), ..new_button() });
    put(&jackalAndSidekickSabotageLightsButton, New { picture: Trickster::getLightsOutButtonSprite(), at: At::upperRowCenter.get(), key: Some(KeyCode::G), click: || {
        ShipStatus::Instance().RpcUpdateSystem(SystemTypes::Sabotage, SystemTypes::Electrical.0 as u8);
        sound("ligherLight");
    }, has: || Jackal::canSabotageLights.get() && mine(&Jackal::jackal) || Sidekick::canSabotageLights.get() && mine(&Sidekick::sidekick), could: || {
        let t = Helpers::sabotageTimer();
        // this will give imps time to do another sabotage.
        if t > jackalAndSidekickSabotageLightsButton.on(|b| b.Timer.get()) || Helpers::sabotageActive() { jackalAndSidekickSabotageLightsButton.wait(t + 5.0); }
        Helpers::canUseSabotage()
    }, meeting: || jackalAndSidekickSabotageLightsButton.wait(Helpers::sabotageTimer() + 5.0), ..new_button() });

    // Eraser erase button
    put(&eraserButton, New { picture: Eraser::getButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), click: || {
        eraserButton.on(|b| b.MaxTimer.set(b.MaxTimer.get() + 10.0));
        eraserButton.full();
        let target = Eraser::currentTarget.get().PlayerId();
        send(CustomRPC::SetFutureErased, |w| w.Write_Byte(target));
        RPCProcedure::setFutureErased(target);
        sound("eraserErase");
    }, has: || mine(&Eraser::eraser), could: || moves() && some(&Eraser::currentTarget), meeting: || eraserButton.full(), ..new_button() });

    put(&placeJackInTheBoxButton, New { picture: Trickster::getPlaceBoxButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), click: || {
        placeJackInTheBoxButton.full();
        RPCProcedure::placeJackInTheBox(&tell_place(CustomRPC::PlaceJackInTheBox, here(), None));
        sound("tricksterPlaceBox");
    }, has: || mine(&Trickster::trickster) && !boxes::hasJackInTheBoxLimitReached(), could: || moves() && !boxes::hasJackInTheBoxLimitReached(), meeting: || placeJackInTheBoxButton.full(), ..new_button() });
    fn vents() -> bool { boxes::hasJackInTheBoxLimitReached() && JackInTheBox::boxesConvertedToVents.get() }
    put(&lightsOutButton, New { picture: Trickster::getLightsOutButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), click: || {
        send(CustomRPC::LightsOut, |_| {});
        RPCProcedure::lightsOut();
        sound("lighterLight");
    }, has: || mine(&Trickster::trickster) && vents(), could: || moves() && vents(), meeting: || {
        lightsOutButton.full();
        lightsOutButton.on(|b| b.isEffectActive.set(false));
        lightsOutButton.face().set_color(Palette::EnabledColor());
    }, lasts: Some((Trickster::lightsOutDuration.get(), || { lightsOutButton.full(); sound("lighterLight"); })), ..new_button() });

    // Cleaner Clean
    put(&cleanerCleanButton, New { picture: Cleaner::getButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), click: || {
        let cleaner = Cleaner::cleaner.get();
        if clean(cleaner) { cleanerCleanButton.full(); cleaner.set_killTimer(cleanerCleanButton.on(|b| b.MaxTimer.get())); sound("cleanerClean"); }
    }, has: || mine(&Cleaner::cleaner), could: || body_near() && moves(), meeting: || cleanerCleanButton.full(), ..new_button() });

    // Warlock curse
    put(&warlockCurseButton, New { picture: Warlock::getCurseButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), click: || {
        if !some(&Warlock::curseVictim) {
            // Apply Curse
            let victim = Warlock::currentTarget.get();
            Warlock::curseVictim.set(victim);
            warlockCurseButton.look(Warlock::getCurseKillButtonSprite());
            warlockCurseButton.wait(1.0);
            sound("warlockCurse");
            note(Told::WarlockTarget, victim.PlayerId()); // Ghost Info
        } else if some(&Warlock::curseVictimTarget) {
            if Helpers::checkMurderAttemptAndKill(Warlock::warlock.get(), Warlock::curseVictimTarget.get(), false, false, false, false) == Attempt::SuppressKill { return; }
            // If blanked or killed
            if Warlock::rootTime.get() > 0.0 {
                AntiTeleport::position.set(here());
                me().set_moveable(false);
                halt(); // Stop current movement so the warlock is not just running straight into the next object
                lerp(hud(), Warlock::rootTime.get(), |p| if p == 1.0 { me().set_moveable(true); }); // Delayed action
            }
            Warlock::curseVictim.clear();
            Warlock::curseVictimTarget.clear();
            warlockCurseButton.look(Warlock::getCurseButtonSprite());
            warlockCurseButton.full();
            Warlock::warlock.get().set_killTimer(warlockCurseButton.on(|b| b.MaxTimer.get()));
            note(Told::WarlockTarget, u8::MAX); // This will set it to null!
        }
    }, has: || mine(&Warlock::warlock), could: || (if some(&Warlock::curseVictim) { some(&Warlock::curseVictimTarget) } else { some(&Warlock::currentTarget) }) && moves(), meeting: || {
        warlockCurseButton.full();
        warlockCurseButton.look(Warlock::getCurseButtonSprite());
        Warlock::curseVictim.clear();
        Warlock::curseVictimTarget.clear();
    }, ..new_button() });
}

fn neutrals() {
    // Security Guard button
    fn cameras() -> bool { !Helpers::isMira() && !Helpers::isFungle() && !SubmergedCompatibility::IsSubmerged() }
    fn cheapest() -> i32 { SecurityGuard::ventPrice.get().min(SecurityGuard::camPrice.get()) }
    put(&securityGuardButton, New { picture: SecurityGuard::getPlaceCameraButtonSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || {
        if let Some(v) = SecurityGuard::ventTarget.get().live() { // Seal vent
            let w = AmongUsClient::Instance().StartRpc(me().NetId(), CustomRPC::SealVent.0 as u8, SendOption::Reliable);
            w.WritePacked(v.Id());
            w.EndMessage();
            RPCProcedure::sealVent(v.Id());
            SecurityGuard::ventTarget.clear();
        } else if cameras() { // Place camera if there's no vent and it's not MiraHQ or Submerged
            RPCProcedure::placeCamera(&tell_place(CustomRPC::PlaceCamera, here(), None));
        }
        sound("securityGuardPlaceCam"); // Same sound used for both types (cam or vent)!
        securityGuardButton.full();
    }, has: || mine(&SecurityGuard::securityGuard) && SecurityGuard::remainingScrews.get() >= cheapest(), could: || {
        let (vent, left) = (SecurityGuard::ventTarget.get().alive(), SecurityGuard::remainingScrews.get());
        securityGuardButton.face().set_sprite(if !vent && cameras() { SecurityGuard::getPlaceCameraButtonSprite() } else { SecurityGuard::getCloseVentButtonSprite() });
        count(&securityGuardButtonScrewsText, format!("{left}/{}", SecurityGuard::totalScrews.get()));
        (if vent { left >= SecurityGuard::ventPrice.get() } else { cameras() && left >= SecurityGuard::camPrice.get() }) && moves()
    }, meeting: || securityGuardButton.full(), ..new_button() });
    counter(&securityGuardButton, &securityGuardButtonScrewsText, ABOVE);
    fn cam_name() -> &'static str { if Helpers::isMira() { "DOORLOG" } else { "SECURITY" } }
    put(&securityGuardCamButton, New { picture: SecurityGuard::getCamSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::G), text: cam_name(), click: || {
        let names: &[&str] = if Helpers::isMira() { &["SurvLogConsole"] } else if Helpers::isSkeld() || map_id() == 3 { &["SurvConsole"] } else if Helpers::isAirship() { &["task_cams"] } else { &["Surv_Panel", "Cam", "BinocularsSecurityConsole"] };
        if !open_console(&SecurityGuard::minigame, names) { return; }
        SecurityGuard::charges.set(SecurityGuard::charges.get() - 1);
        if SecurityGuard::cantMove.get() { me().set_moveable(false); }
        halt();
    }, has: || mine(&SecurityGuard::securityGuard) && SecurityGuard::remainingScrews.get() < cheapest() && !SubmergedCompatibility::IsSubmerged(), could: || {
        count(&securityGuardChargesText, format!("{} / {}", SecurityGuard::charges.get(), SecurityGuard::maxCharges.get()));
        securityGuardCamButton.face().set_sprite(if Helpers::isMira() { SecurityGuard::getLogSprite() } else { SecurityGuard::getCamSprite() });
        securityGuardCamButton.action().OverrideText(cam_name());
        moves() && SecurityGuard::charges.get() > 0
    }, meeting: || securityGuardCamButton.reset(), lasts: Some((0.0, || {
        securityGuardCamButton.full();
        close_console(&SecurityGuard::minigame);
        me().set_moveable(true);
    })), ..new_button() });
    counter(&securityGuardCamButton, &securityGuardChargesText, ABOVE);

    // Arsonist button
    put(&arsonistButton, New { picture: Arsonist::getDouseSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || {
        if Arsonist::dousedEveryoneAlive() {
            send(CustomRPC::ArsonistWin, |_| {});
            RPCProcedure::arsonistWin();
            arsonistButton.effect(false);
        } else if some(&Arsonist::currentTarget) {
            Arsonist::douseTarget.set(Arsonist::currentTarget.get());
            arsonistButton.effect(true);
            sound("arsonistDouse");
        }
    }, has: || mine(&Arsonist::arsonist), could: || {
        let all = Arsonist::dousedEveryoneAlive();
        if all { arsonistButton.face().set_sprite(Arsonist::getIgniteSprite()); }
        if arsonistButton.works() && Arsonist::douseTarget.get() != Arsonist::currentTarget.get() { Arsonist::douseTarget.clear(); arsonistButton.stop(); }
        moves() && (all || some(&Arsonist::currentTarget))
    }, meeting: || {
        arsonistButton.full();
        arsonistButton.on(|b| b.isEffectActive.set(false));
        Arsonist::douseTarget.clear();
    }, lasts: Some((Arsonist::duration.get(), || {
        let (target, doused) = (Arsonist::douseTarget.get(), Arsonist::dousedPlayers.get());
        if target.alive() { doused.add(&target); }
        if Arsonist::dousedEveryoneAlive() { arsonistButton.wait(0.0); } else { arsonistButton.full(); }
        for p in doused.to_vec().iter().filter(|p| p.alive()) { if let Some(face) = TORMapOptions::playerIcons.get().get(&p.PlayerId()) { Helpers::setSemiTransparent(face, false, 0.25); } }
        if target.alive() { note(Told::ArsonistDouse, target.PlayerId()); } // Ghost Info
        Arsonist::douseTarget.clear();
    })), ..new_button() });

    // Vulture Eat
    put(&vultureEatButton, New { picture: Vulture::getButtonSprite(), at: At::lowerRowCenter.get(), key: Some(KeyCode::F), click: || if clean(Vulture::vulture.get()) {
        vultureEatButton.full();
        Vulture::cooldown.set(vultureEatButton.on(|b| b.MaxTimer.get()));
        sound("vultureEat");
    }, has: || mine(&Vulture::vulture), could: || body_near() && moves(), meeting: || vultureEatButton.full(), ..new_button() });

    // Medium button
    fn target() -> Option<(DeadPlayer, PlayerControl)> { let t = Medium::target.get(); if t.is_null() { return None; } let p = DeadPlayerBody::of(&t).player.get(); Some((t, p)) }
    put(&mediumButton, New { picture: Medium::getQuestionSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || if let Some((t, _)) = target() {
        Medium::soulTarget.set(t);
        mediumButton.effect(true);
        sound("mediumAsk");
    }, has: || mine(&Medium::medium), could: || {
        if mediumButton.works() && !Medium::target.get().same(&Medium::soulTarget.get()) { Medium::soulTarget.clear(); mediumButton.stop(); }
        target().is_some() && moves()
    }, meeting: || {
        mediumButton.full();
        mediumButton.on(|b| b.isEffectActive.set(false));
        Medium::soulTarget.clear();
    }, lasts: Some((Medium::duration.get(), || {
        mediumButton.full();
        let Some((soul, player)) = target().filter(|t| t.1.alive()) else { return };
        let body = DeadPlayerBody::of(&soul);
        let msg = Medium::getInfo(player, body.killerIfExisting.get(), body.deathReason.get());
        hud().Chat().AddChat(me(), msg, true);
        // Ghost Info
        send(CustomRPC::ShareGhostInfo, |w| { w.Write_Byte(player.PlayerId()); w.Write_Byte(Told::MediumInfo.0 as u8); w.Write_String(msg); });
        // Remove soul
        if Medium::oneTimeUse.get() {
            let bodies = List_Tuple_DeadPlayer_Vector3(Medium::deadBodies.get());
            if let Some(i) = bodies.to_vec().iter().position(|b| SoulBody::of(b).m_Item1.get().same(&soul)) { bodies.remove_at(i); }
            let here = me().GetTruePosition();
            let far = |r: &SpriteRenderer| r.transform().position().xy().distance(here);
            let souls = Medium::souls.get();
            if let Some(r) = souls.to_vec().into_iter().filter(|r| r.alive()).min_by(|a, b| far(a).total_cmp(&far(b))) {
                lerp(hud(), 5.0, move |p| if r.alive() {
                    r.set_color(r.color().alpha((1.0 - p).clamp(0.0, 1.0)));
                    if p == 1.0 { destroy(r.gameObject()); }
                });
                souls.remove(&r);
            }
        }
        SoundEffectsManager::stop("mediumAsk");
    })), ..new_button() });

    // Pursuer button
    put(&pursuerButton, New { picture: Pursuer::getTargetSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || if let Some(t) = Pursuer::target.get().live() {
        let t = t.PlayerId();
        send(CustomRPC::SetBlanked, |w| { w.Write_Byte(t); w.Write_Byte(u8::MAX); });
        RPCProcedure::setBlanked(t, u8::MAX);
        Pursuer::target.clear();
        Pursuer::blanks.set(Pursuer::blanks.get() + 1);
        pursuerButton.full();
        sound("pursuerBlank");
    }, has: || mine(&Pursuer::pursuer) && Pursuer::blanks.get() < Pursuer::blanksNumber.get(), could: || {
        let left = Pursuer::blanksNumber.get() - Pursuer::blanks.get();
        count(&pursuerButtonBlanksText, format!("{left}"));
        left > 0 && moves() && some(&Pursuer::target)
    }, meeting: || pursuerButton.full(), ..new_button() });
    counter(&pursuerButton, &pursuerButtonBlanksText, ABOVE);

    // Witch Spell button
    put(&witchSpellButton, New { picture: Witch::getButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), click: || if let Some(t) = Witch::currentTarget.get().live() {
        Witch::spellCastingTarget.set(t);
        sound("witchSpell");
    }, has: || mine(&Witch::witch), could: || {
        if witchSpellButton.works() && Witch::spellCastingTarget.get() != Witch::currentTarget.get() { Witch::spellCastingTarget.clear(); witchSpellButton.stop(); }
        moves() && some(&Witch::currentTarget)
    }, meeting: || {
        witchSpellButton.full();
        witchSpellButton.on(|b| b.isEffectActive.set(false));
        Witch::spellCastingTarget.clear();
    }, lasts: Some((Witch::spellCastingDuration.get(), || {
        let Some(target) = Witch::spellCastingTarget.get().live() else { return };
        let result = attempt(Witch::witch.get(), target);
        if result == Attempt::PerformKill {
            let t = target.PlayerId();
            send(CustomRPC::SetFutureSpelled, |w| w.Write_Byte(t));
            RPCProcedure::setFutureSpelled(t);
        }
        if result == Attempt::BlankKill || result == Attempt::PerformKill {
            Witch::currentCooldownAddition.set(Witch::currentCooldownAddition.get() + Witch::cooldownAddition.get());
            witchSpellButton.on(|b| b.MaxTimer.set(Witch::cooldown.get() + Witch::currentCooldownAddition.get()));
            PlayerControlFixedUpdatePatch::miniCooldownUpdate(); // Modifies the MaxTimer if the witch is the mini
            witchSpellButton.full();
            if Witch::triggerBothCooldowns.get() {
                let times = if some(&Mini::mini) && me() == Mini::mini.get() { if Mini::isGrownUp() { 0.66 } else { 2.0 } } else { 1.0 };
                Witch::witch.get().set_killTimer(GameOptionsManager::Instance().currentNormalGameOptions().KillCooldown() * times);
            }
        } else { witchSpellButton.wait(0.0); }
        Witch::spellCastingTarget.clear();
    })), ..new_button() });
}

fn late(third_map: bool) {
    // Ninja mark and assassinate button
    put(&ninjaButton, New { picture: Ninja::getMarkButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), click: || {
        if let Some(target) = Ninja::ninjaMarked.get().live() {
            // Murder attempt with teleport
            let ninja = Ninja::ninja.get();
            let result = attempt(ninja, target);
            let trace = |at: Vector3| RPCProcedure::placeNinjaTrace(&tell_place(CustomRPC::PlaceNinjaTrace, at, None));
            if result == Attempt::PerformKill {
                trace(here()); // Create first trace before killing
                send(CustomRPC::SetInvisible, |w| { w.Write_Byte(ninja.PlayerId()); w.Write_Byte(0); });
                RPCProcedure::setInvisible(ninja.PlayerId(), 0);
                // Perform Kill
                floor_of(target.transform().localPosition());
                kill(me().PlayerId(), target.PlayerId());
                trace(target.transform().position()); // Create Second trace after killing
            }
            if result == Attempt::BlankKill || result == Attempt::PerformKill {
                ninjaButton.full();
                ninja.set_killTimer(GameOptionsManager::Instance().currentNormalGameOptions().KillCooldown());
            } else if result == Attempt::SuppressKill { ninjaButton.wait(0.0); }
            Ninja::ninjaMarked.clear();
        } else if let Some(target) = Ninja::currentTarget.get().live() {
            Ninja::ninjaMarked.set(target);
            ninjaButton.wait(5.0);
            sound("warlockCurse");
            note(Told::NinjaMarked, target.PlayerId()); // Ghost Info
        }
    }, has: || mine(&Ninja::ninja), could: || {
        let marked = Ninja::ninjaMarked.get().live();
        ninjaButton.look(if marked.is_some() { Ninja::getKillButtonSprite() } else { Ninja::getMarkButtonSprite() });
        (some(&Ninja::currentTarget) || marked.is_some_and(|m| !TransportationToolPatches::isUsingTransportation(m))) && moves()
    }, meeting: || { ninjaButton.full(); Ninja::ninjaMarked.clear(); }, ..new_button() });

    put(&mayorMeetingButton, New { picture: Mayor::getMeetingSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), text: "Meeting", click: || {
        halt();
        Mayor::remoteMeetingsLeft.set(Mayor::remoteMeetingsLeft.get() - 1);
        Helpers::handleVampireBiteOnBodyReport(); // Manually call Vampire handling, since the CmdReportDeadBody Prefix won't be called
        let id = me().PlayerId();
        RPCProcedure::uncheckedCmdReportDeadBody(id, u8::MAX);
        send(CustomRPC::UncheckedCmdReportDeadBody, |w| { w.Write_Byte(id); w.Write_Byte(u8::MAX); });
        mayorMeetingButton.wait(1.0);
    }, has: || mine(&Mayor::mayor) && Mayor::meetingButton.get(), could: || {
        let left = Mayor::remoteMeetingsLeft.get();
        mayorMeetingButton.action().OverrideText(&*format!("Emergency ({left})"));
        !broken() && moves() && left > 0
    }, meeting: || mayorMeetingButton.full(), lasts: Some((0.0, || {})), ..new_button() });

    // Trapper button
    put(&trapperButton, New { picture: Trapper::getButtonSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || {
        RPCProcedure::setTrap(&tell_place(CustomRPC::SetTrap, here(), None));
        sound("trapperTrap");
        trapperButton.full();
    }, has: || mine(&Trapper::trapper), could: || {
        count(&trapperChargesText, format!("{} / {}", Trapper::charges.get(), Trapper::maxCharges.get()));
        moves() && Trapper::charges.get() > 0
    }, meeting: || trapperButton.full(), ..new_button() });
    counter(&trapperButton, &trapperChargesText, ABOVE);

    // Bomber button
    put(&bomberButton, New { picture: Bomber::getButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), click: || {
        let bomber = Bomber::bomber.get();
        if Helpers::checkMuderAttempt(bomber, bomber, false, false, false, true) != Attempt::BlankKill {
            RPCProcedure::placeBomb(&tell_place(CustomRPC::PlaceBomb, here(), None));
            sound("trapperTrap");
        }
        bomberButton.full();
        Bomber::isPlanted.set(true);
    }, has: || mine(&Bomber::bomber), could: || moves() && !Bomber::isPlanted.get(), meeting: || bomberButton.full(), lasts: Some((Bomber::destructionTime.get(), || bomberButton.reset())), ..new_button() });

    put(&defuseButton, New { picture: crate::things::bomb::getDefuseSprite(), at: Vector3::new(0.0, 1.0, 0.0), mirror: true, click: || defuseButton.effect(true), has: || {
        let above = shifterShiftButton.on(|b| own::ask(&b.HasButton.get()));
        defuseButton.on(|b| b.PositionOffset.set(Vector3::new(0.0, if above { 2.0 } else { 1.0 }, 0.0)));
        !Bomber::bomb.get().is_null() && Bomb::canDefuse.get() && !dead()
    }, could: || { if defuseButton.works() && !Bomb::canDefuse.get() { defuseButton.stop(); } moves() }, meeting: || defuseButton.stop(), lasts: Some((Bomber::defuseDuration.get(), || {
        send(CustomRPC::DefuseBomb, |_| {});
        RPCProcedure::defuseBomb();
        defuseButton.wait(0.0);
        Bomb::canDefuse.set(false);
    })), ..new_button() });

    put(&thiefKillButton, New { picture: kill_picture(), at: At::upperRowRight.get(), key: Some(KeyCode::Q), click: || {
        let (thief, target) = (Thief::thief.get(), Thief::currentTarget.get());
        let result = attempt(thief, target);
        if result == Attempt::BlankKill { return thiefKillButton.full(); }
        if Thief::suicideFlag.get() {
            // Suicide. The last number is four bytes long in the original, too.
            let id = thief.PlayerId();
            send(CustomRPC::UncheckedMurderPlayer, |w| { w.Write_Byte(id); w.Write_Byte(id); w.Write_Int32(0); });
            RPCProcedure::uncheckedMurderPlayer(id, id, 0);
            Helpers::clearAllTasks(thief);
        }
        if result != Attempt::PerformKill { return; }
        let id = target.PlayerId();
        // Steal role if survived.
        if !thief.Data().IsDead() {
            send(CustomRPC::ThiefStealsRole, |w| w.Write_Byte(id));
            RPCProcedure::thiefStealsRole(id);
        }
        // Kill the victim (after becoming their role - so that no win is triggered for other teams)
        kill(thief.PlayerId(), id);
    }, has: || mine(&Thief::thief), could: || some(&Thief::currentTarget) && moves(), meeting: || thiefKillButton.full(), ..new_button() });

    // Yoyo button
    fn mark_again() { yoyoButton.look(Yoyo::getMarkButtonSprite()); yoyoButton.name("Mark Location"); }
    put(&yoyoButton, New { picture: Yoyo::getMarkButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::F), text: "Mark Location", click: || match marked() {
        None => {
            RPCProcedure::yoyoMarkLocation(&tell_place(CustomRPC::YoyoMarkLocation, here(), None));
            sound("tricksterPlaceBox");
            yoyoButton.look(Yoyo::getBlinkButtonSprite());
            yoyoButton.wait(10.0);
            yoyoButton.effect(false);
            yoyoButton.name("Blink");
        }
        Some(exit) => {
            // Jump to location
            floor_of(exit);
            RPCProcedure::yoyoBlink(true, &tell_place(CustomRPC::YoyoBlink, here(), Some(u8::MAX)));
            yoyoButton.on(|b| b.EffectDuration.set(Yoyo::blinkDuration.get()));
            yoyoButton.wait(10.0);
            yoyoButton.effect(true);
            yoyoButton.name("Returning...");
            sound("morphlingMorph");
        }
    }, has: || mine(&Yoyo::yoyo), could: moves, meeting: || if Yoyo::markStaysOverMeeting.get() { yoyoButton.wait(10.0); } else {
        Yoyo::markedLocation.clear();
        yoyoButton.full();
        mark_again();
    }, lasts: Some((Yoyo::blinkDuration.get(), || {
        let yoyo = Yoyo::yoyo.get();
        if TransportationToolPatches::isUsingTransportation(yoyo) {
            return yoyoButton.on(|b| {
                b.Timer.set(0.5);
                b.DeputyTimer.set(0.5);
                b.isEffectActive.set(true);
                b.actionButton.get().cooldownTimerText().set_color(RUNNING);
            });
        }
        if yoyo.inVent() { hud().ImpostorVentButton().DoClick(); }
        // jump back!
        let Some(exit) = marked() else { return };
        let from = here();
        floor_of(exit);
        RPCProcedure::yoyoBlink(false, &tell_place(CustomRPC::YoyoBlink, from, Some(0)));
        yoyoButton.reset();
        yoyoButton.effect(false);
        mark_again();
        sound("morphlingMorph");
        if Minigame::Instance().alive() { Minigame::Instance().Close(); }
    })), ..new_button() });
    yoyoButton.effect(false);
    put(&yoyoAdminTableButton, New { picture: Hacker::getAdminSprite(), at: At::lowerRowCenter.get(), key: Some(KeyCode::G), mirror: third_map, text: "ADMIN", click: || open_admin(true),
        has: || Yoyo::hasAdminTable.get() && mine(&Yoyo::yoyo), meeting: || yoyoAdminTableButton.reset(), lasts: Some((0.0, || { yoyoAdminTableButton.full(); close_admin(); })), ..new_button() });

    // Invisible button!
    put(&zoomOutButton, New { at: Vector3::new(0.4, 2.8, 0.0), key: Some(KeyCode::KeypadPlus), click: || Helpers::toggleZoom(false), has: || {
        let me = me();
        if !me.alive() || !me.Data().IsDead() || me.Data().Role().IsImpostor() && !o::deadImpsBlockSabotage.on() { return false; }
        if !o::finishTasksBeforeHauntingOrZoomingOut.on() { return true; }
        let (done, all) = tor_rules::history::tasks(me.Data());
        all <= done
    }, ..new_button() });
    zoomOutButton.wait(0.0);
}

fn modes() {
    /// The hunt has less time after every help the hunter uses.
    fn punish(s: f32) { send(CustomRPC::ShareTimer, |w| w.Write_Single(s)); RPCProcedure::shareTimer(s); }
    fn hunter() -> bool { HideNSeek::isHunter() && !dead() }
    fn soon(b: &Slot) { b.wait(30.0); b.on(|b| b.isEffectActive.set(false)); b.face().set_color(Palette::EnabledColor()); }
    put(&hunterLighterButton, New { picture: Hunter::getLightSprite(), at: At::upperRowFarLeft.get(), key: Some(KeyCode::F), click: || {
        HunterState::lightActive.get().add(&me().PlayerId());
        sound("lighterLight");
        punish(HunterState::lightPunish.get());
    }, has: hunter, meeting: || soon(&hunterLighterButton), lasts: Some((HunterState::lightDuration.get(), || {
        HunterState::lightActive.get().remove(&me().PlayerId());
        hunterLighterButton.full();
        sound("lighterLight");
    })), ..new_button() });
    put(&hunterAdminTableButton, New { picture: Hacker::getAdminSprite(), at: At::lowerRowCenter.get(), key: Some(KeyCode::G), text: "ADMIN", click: || {
        open_admin(false);
        halt();
        punish(HunterState::AdminPunish.get());
    }, has: hunter, meeting: || hunterAdminTableButton.reset(), lasts: Some((HunterState::AdminDuration.get(), || { hunterAdminTableButton.full(); close_admin(); })), ..new_button() });
    put(&hunterArrowButton, New { picture: Hunter::getArrowSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::R), click: || {
        HunterState::arrowActive.set(true);
        sound("trackerTrackPlayer");
        punish(HunterState::ArrowPunish.get());
    }, has: hunter, meeting: || soon(&hunterArrowButton), lasts: Some((HunterState::ArrowDuration.get(), || {
        HunterState::arrowActive.set(false);
        hunterArrowButton.full();
        sound("trackerTrackPlayer");
    })), ..new_button() });
    put(&huntedShieldButton, New { picture: TimeMaster::getButtonSprite(), at: At::lowerRowRight.get(), key: Some(KeyCode::F), click: || {
        let id = me().PlayerId();
        send(CustomRPC::HuntedShield, |w| w.Write_Byte(id));
        RPCProcedure::huntedShield(id);
        sound("timemasterShield");
        HuntedState::shieldCount.set(HuntedState::shieldCount.get() - 1);
    }, has: || HideNSeek::isHunted() && !dead(), could: || {
        count(&huntedShieldCountText, format!("{}", HuntedState::shieldCount.get()));
        moves() && HuntedState::shieldCount.get() > 0
    }, meeting: || huntedShieldButton.reset(), lasts: Some((HuntedState::shieldDuration.get(), || { huntedShieldButton.full(); SoundEffectsManager::stop("timemasterShield"); })), ..new_button() });
    counter(&huntedShieldButton, &huntedShieldCountText, ABOVE);

    // Prop Hunt
    fn prop() -> bool { PropState::isPropHuntGM.get() && !dead() && !me().Data().Role().IsImpostor() }
    fn seeker() -> bool { PropState::isPropHuntGM.get() && !dead() && me().Data().Role().IsImpostor() }
    put(&propDisguiseButton, New { at: At::lowerRowRight.get(), key: Some(KeyCode::F), text: "DISGUISE", click: || if let Some(target) = PropState::currentTarget.get().live() {
        let (me, name, x) = (me(), target.name(), target.transform().position().x);
        me.transform().set_localScale(target.transform().lossyScale());
        send(CustomRPC::SetProp, |w| { w.Write_Byte(me.PlayerId()); w.Write_String(name); w.Write_Single(x); });
        RPCProcedure::propHuntSetProp(me.PlayerId(), name, x);
        sound("morphlingMorph");
        propDisguiseButton.wait(1.0);
    }, has: prop, could: || {
        let shown = propSpriteRenderer.get();
        let target = PropState::currentTarget.get().live();
        let own = target.and_then(|t| t.get::<SpriteRenderer>().live()).map_or(Sprite::NULL, |r| r.sprite());
        let below = if own.alive() { own } else { target.and_then(|t| t.GetComponentInChildren(il2::obj::type_of::<SpriteRenderer>()).cast::<SpriteRenderer>().live()).map_or(Sprite::NULL, |r| r.sprite()) };
        shown.set_sprite(below);
        if below.alive() {
            let (t, s) = (propSpriteHolder.get().transform(), shown.bounds().extents * 2.0);
            t.set_localScale(t.localScale() * (1.0 / (s.x * s.x + s.y * s.y + s.z * s.z).sqrt()));
        }
        own.alive()
    }, ..new_button() });
    let preview = GameObject::named("TORPropButtonPropSpritePreview");
    propSpriteHolder.set(preview);
    propSpriteRenderer.set(preview.add::<SpriteRenderer>());
    preview.transform().SetParent_Transform_Boolean(propDisguiseButton.on(|b| b.actionButtonGameObject.get()).transform(), false);
    preview.transform().set_localPosition(Vector3::new(0.0, 0.0, -2.0));
    put(&propHuntUnstuckButton, New { picture: PropHunt::getUnstuckButtonSprite(), at: At::upperRowLeft.get(), key: Some(KeyCode::LeftShift), text: "UNSTUCK", click: || me().Collider().set_enabled(false),
        has: || PropState::isPropHuntGM.get() && !dead(), lasts: Some((1.0, || { me().Collider().set_enabled(true); propHuntUnstuckButton.full(); })), ..new_button() });
    put(&propHuntRevealButton, New { picture: PropHunt::getRevealButtonSprite(), at: At::upperRowFarLeft.get(), key: Some(KeyCode::R), click: || {
        // select a random crewplayer to reveal.
        let all: Vec<u8> = players().filter(|p| !p.Data().Role().IsImpostor() && !p.Data().IsDead()).map(|p| p.PlayerId()).filter(|p| !PropState::isCurrentlyRevealed.get().has(p)).collect();
        if all.is_empty() { return; }
        let who = all[random(all.len() as i32) as usize];
        send(CustomRPC::SetRevealed, |w| w.Write_Byte(who));
        RPCProcedure::propHuntSetRevealed(who);
    }, has: seeker, could: || PropState::timer.get() - PropState::revealPunish.get() > 0.0, lasts: Some((5.0, || propHuntRevealButton.full())), ..new_button() });
    put(&propHuntInvisButton, New { picture: PropHunt::getInvisButtonSprite(), at: At::upperRowFarLeft.get(), key: Some(KeyCode::I), text: "INVIS", click: || {
        let id = me().PlayerId();
        send(CustomRPC::PropHuntSetInvis, |w| w.Write_Byte(id));
        RPCProcedure::propHuntSetInvis(id);
        sound("morphlingMorph");
    }, has: || prop() && PropState::enableInvis.get(), could: || tor_rules::history::PROPS.borrow().contains_key(&me().PlayerId()), lasts: Some((5.0, || { sound("morphlingMorph"); propHuntInvisButton.full(); })), ..new_button() });
    put(&propHuntSpeedboostButton, New { picture: PropHunt::getSpeedboostButtonSprite(), at: At::lowerRowCenter.get(), key: Some(KeyCode::G), text: "BOOST", click: || {
        let id = me().PlayerId();
        send(CustomRPC::PropHuntSetSpeedboost, |w| w.Write_Byte(id));
        RPCProcedure::propHuntSetSpeedboost(id);
        sound("timemasterShield");
    }, has: || prop() && PropState::enableSpeedboost.get(), lasts: Some((5.0, || { SoundEffectsManager::stop("timemasterShield"); propHuntSpeedboostButton.full(); })), ..new_button() });
    put(&propHuntAdminButton, New { picture: Hacker::getAdminSprite(), at: At::upperRowCenter.get(), key: Some(KeyCode::G), text: "ADMIN", click: || { open_admin(false); halt(); }, has: seeker, could: || {
        let vent = me().inVent();
        propHuntAdminButton.on(|b| b.PositionOffset.set(if vent { At::lowerRowRight.get() } else { At::upperRowCenter.get() }));
        !vent
    }, meeting: || { propHuntAdminButton.reset(); propHuntAdminButton.wait(hunterAdminTableButton.on(|b| b.MaxTimer.get())); },
        lasts: Some((PropState::adminDuration.get(), || { propHuntAdminButton.full(); close_admin(); })), ..new_button() });
    put(&propHuntFindButton, New { picture: PropHunt::getFindButtonSprite(), at: At::lowerRowCenter.get(), key: Some(KeyCode::F), text: "FIND", click: || sound("timemasterShield"), has: seeker, lasts: Some((5.0, || {
        SoundEffectsManager::stop("timemasterShield");
        propHuntFindButton.full();
        propHuntFindButton.on(|b| b.isEffectActive.set(false));
    })), ..new_button() });
    put(&eventKickButton, New { picture: EventUtility::getKickButtonSprite(), at: At::highRowRight.get(), key: Some(KeyCode::K), text: "KICK", click: || EventUtility::kickTarget(),
        has: || EventUtility::isEnabled() && Mini::mini.get().live().is_some_and(|m| !m.Data().IsDead() && me() != m), could: || EventState::currentTarget.get().alive(),
        lasts: Some((3.0, || eventKickButton.wait(69.0))), ..new_button() });
}
