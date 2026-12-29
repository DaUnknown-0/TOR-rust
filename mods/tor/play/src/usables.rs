//! UsablesPatch.cs, first part: vents, the buttons of the game, the emergency button, what a role may not repair.
use crate::death::{hide_n_seek_of_the_game, mini_factor};
use tor_rules::prelude::*;
use d::HudManagerStartPatch as Buttons;

const FAR: f32 = f32::MAX;
fn starts(name: Str, with: &str) -> bool { let n = name.units(); n.len() >= with.len() && with.encode_utf16().zip(n).all(|(a, b)| a == *b) }
fn is_box(v: Vent) -> bool { starts(v.name(), "JackInTheBoxVent_") }
fn is(role: &Var<PlayerControl>) -> bool { role.get().alive() && role.get() == me() }
fn trapped() -> bool { Trapper::playersOnMap.get().own().contains(&me().PlayerId()) }
fn cuffed() -> bool { Deputy::handcuffedPlayers.get().own().contains(&me().PlayerId()) }

/// How far away the vent is, whether it can be used from here, and whether at all.
fn can_use(vent: Vent, pc: NetworkedPlayerInfo) -> (f32, bool, bool) {
    const NO: (f32, bool, bool) = (FAR, false, false);
    let p = pc.Object();
    if pc.IsDead() || !(p.CanMove() || p.inVent()) { return NO; }
    let role = Helpers::roleCanUseVents(p);
    if !(p.inVent() || role) { return NO; }
    // asked last: every question for the name makes a new text
    let name = vent.name();
    if starts(name, "SealedVent_") { return NO; }
    let (from, to) = (p.Collider().bounds().center, vent.transform().position());
    let distance = Vector2::from(from).distance(to.into());
    // Submerged Compatability if needed: as submerged does, only change stuff for vents 9 and 14 of submerged. Code partially provided by AlexejheroYTB
    if SubmergedCompatibility::IsSubmerged() {
        if SubmergedCompatibility::getInTransition() { return NO; }
        match vent.Id() {
            9 if !me().inVent() => return NO, // Cannot enter vent 9 (Engine Room Exit Only Vent)!
            14 => return if role { (distance, distance <= vent.UsableDistance(), true) } else { NO }, // Lower Central
            _ => {}
        }
    }
    let boxed = starts(name, "JackInTheBoxVent_");
    // Only the Trickster can use the Jack-In-The-Boxes!
    if boxed && Trickster::trickster.get() != me() { return NO; }
    // Reduce the usable distance to reduce the risk of gettings stuck while trying to jump into the box if it's placed near objects
    let reach = if boxed { 0.4 } else { vent.UsableDistance() };
    let here = distance <= reach && (boxed || !PhysicsHelpers::AnythingBetween_Collider2D_Vector2_Vector2_Int32_Boolean(p.Collider(), from.into(), to.into(), Constants::ShipOnlyMask(), false));
    (distance, here, true)
}
patch! { CAN_USE = Vent::M_CanUse, (this: Vent, pc: NetworkedPlayerInfo, can: *mut bool, could: *mut bool) -> (r: f32); prefix {
    if hide_n_seek_of_the_game() { return Run; }
    let (distance, here, at_all) = can_use(this, pc);
    r = distance;
    unsafe { *can = here; *could = at_all; }
    Skip
} }
// Manually modifying the VentButton to use Vent.Use again in order to trigger the Vent.Use prefix patch
patch! { CLICK = VentButton::M_DoClick, (this: VentButton); prefix {
    if this.currentTarget().alive() && !Deputy::handcuffedKnows.get().has(&me().PlayerId()) { this.currentTarget().Use(); }
    Skip
} }
patch! { USE = Vent::M_Use, (this: Vent); prefix {
    if hide_n_seek_of_the_game() { return Run; }
    if use_vent(this) { Run } else { Skip }
} }
own_fn! { pub fn use_vent = call tor::VentUsePatch::M_Prefix; (vent: Vent) -> bool {
    // Deputy handcuff disables the vents
    if cuffed() { Deputy::setHandcuffedKnows(true, u8::MAX); return false; }
    if trapped() { return false; }
    let (me, mut can, mut could) = (me(), false, false);
    vent.CanUse(me.Data(), &mut can, &mut could);
    if !can { return false; } // No need to execute the native method as using is disallowed anyways
    let (enter, id) = (!me.inVent(), vent.Id());
    let arrows = enter && me != Spy::spy.get();
    if is_box(vent) {
        vent.SetButtons(arrows);
        let (who, way) = (me.PlayerId(), if enter { u8::MAX } else { 0 });
        send(CustomRPC::UseUncheckedVent, |w| { w.WritePacked(id); w.Write_Byte(who); w.Write_Byte(way); });
        tor::RPCProcedure::useUncheckedVent(id, who, way);
        sound("tricksterUseBoxVent");
        return false;
    }
    if enter { me.MyPhysics().RpcEnterVent(id); } else { me.MyPhysics().RpcExitVent(id); }
    vent.SetButtons(arrows);
    false
} }
patch! { MOVE = Vent::M_TryMoveToVent, (this: Vent, to: Vent, error: *mut Str) -> (moved: bool); prefix { if trapped() { Skip } else { Run } } }
patch! { SHOWN = PlayerControl::M_FixedUpdate, (this: PlayerControl); postfix {
    if !this.AmOwner() || !HudManager::InstanceExists() { return; }
    let hud = HudManager::Instance();
    if hud.ReportButton().isActiveAndEnabled() && Helpers::roleCanUseVents(this) { stay_shown(hud.ImpostorVentButton().gameObject(), true); }
} }
patch! { BOX_BUTTON = VentButton::M_SetTarget, (this: VentButton, target: Vent); while { Trickster::trickster.get().alive() } postfix {
    if !is(&Trickster::trickster) { return; }
    // Trickster render special vent button
    let plain = &d::VentButtonSetTargetPatch::defaultVentSprite;
    if !plain.get().alive() { plain.set(this.graphic().sprite()); }
    let on_box = this.currentTarget().alive() && is_box(this.currentTarget());
    this.graphic().set_sprite(if on_box { Trickster::getTricksterVentButtonSprite() } else { plain.get() });
    this.buttonLabelText().set_enabled(!on_box);
} }

patch! { KILL = KillButton::M_DoClick, (this: KillButton); prefix {
    if d::PropHunt::isPropHuntGM.get() { d::KillAnimationCoPerformKillPatch::hideNextAnimation.set(true); return Skip; } // dont jump out of bounds!
    let me = me();
    if !this.isActiveAndEnabled() || !this.currentTarget().alive() || this.isCoolingDown() || me.Data().IsDead() || !me.CanMove() { return Skip; }
    if cuffed() { Deputy::setHandcuffedKnows(true, u8::MAX); return Skip; }
    // Use an unchecked kill command, to allow shorter kill cooldowns etc. without getting kicked
    if Helpers::checkMurderAttemptAndKill(me, this.currentTarget(), false, true, false, false) == MurderAttemptResult::BlankKill {
        let cooldown = GameOptionsManager::Instance().currentNormalGameOptions().KillCooldown();
        me.set_killTimer(cooldown);
        let own = [(&Cleaner::cleaner, &Buttons::cleanerCleanButton), (&Warlock::warlock, &Buttons::warlockCurseButton), (&Witch::witch, &Buttons::witchSpellButton), (&Ninja::ninja, &Buttons::ninjaButton)];
        if let Some((_, button)) = own.iter().find(|(role, _)| is(role)) {
            let b = button.get();
            let b = CustomButtonBody::of(&b);
            b.Timer.set(b.MaxTimer.get());
            me.set_killTimer(b.MaxTimer.get());
        } else if is(&Mini::mini) && me.Data().Role().IsImpostor() { me.SetKillTimer(cooldown * mini_factor()); }
    }
    this.SetTarget(PlayerControl::NULL);
    Skip
} }
// Mafia disable sabotage button for Janitor and sometimes for Mafioso
patch! { SABOTAGE = SabotageButton::M_Refresh, (this: SabotageButton); while { Janitor::janitor.get().alive() || Mafioso::mafioso.get().alive() } postfix {
    let boss = Godfather::godfather.get();
    if is(&Janitor::janitor) || is(&Mafioso::mafioso) && boss.alive() && !boss.Data().IsDead() { HudManager::Instance().SabotageButton().SetDisabled(); }
} }
patch! { REPORT = ReportButton::M_DoClick, (this: ReportButton); prefix {
    if this.isActiveAndEnabled() && cuffed() && this.graphic().color() == Palette::EnabledColor() { Deputy::setHandcuffedKnows(true, u8::MAX); }
    if Deputy::handcuffedKnows.get().has(&me().PlayerId()) { Skip } else { Run }
} }

patch! { EMERGENCY = EmergencyMinigame::M_Update, (this: EmergencyMinigame); postfix {
    // Potentially deactivate the emergency button for Lawyer/Prosecutor, Jester and Swapper
    let no = if is(&Lawyer::lawyer) && !Lawyer::canCallEmergency.get() { if Lawyer::isProsecutor.get() { "The Prosecutor" } else { "The Lawyer" } }
        else if is(&Jester::jester) && !Jester::canCallEmergency.get() { "The Jester" }
        else if is(&Swapper::swapper) && !Swapper::canCallEmergency.get() { "The Swapper" } else { "" };
    let lid = |open: bool| { stay_shown(this.ClosedLid().gameObject(), !open); stay_shown(this.OpenLid().gameObject(), open); this.set_ButtonActive(open); };
    if !no.is_empty() {
        say(this.StatusText(), &format!("{no} can't start an emergency meeting"));
        say(this.NumberText(), "");
        return lid(false);
    }
    // Handle max number of meetings
    if this.state() != 1 { return; }
    let mine = me().RemainingEmergencies();
    let ship = (d::TORMapOptions::maxNumberOfMeetings.get() - d::TORMapOptions::meetingsCount.get()).max(0);
    say(this.NumberText(), &format!("{mine} and the ship has {ship}"));
    lid(mine.min(if is(&Mayor::mayor) { 1 } else { ship }) > 0);
} }

patch! { CONSOLE = Console::M_CanUse, (this: Console, pc: NetworkedPlayerInfo, can: *mut bool, could: *mut bool) -> (r: f32); prefix {
    let no = if is(&Swapper::swapper) { this.TaskTypes().iter().any(|t| t == TaskTypes::FixLights || t == TaskTypes::FixComms) } else { !this.AllowImpostor() && Helpers::hasFakeTasks(pc.Object()) };
    if !no { return Run; }
    r = FAR;
    unsafe { *can = false; *could = false; }
    Skip
} }
// Block Swapper from fixing comms and lights: deleting the task is no way, camera and admin table would work while comms are out
patch! { COMMS = TuneRadioMinigame::M_Begin, (this: TuneRadioMinigame, task: PlayerTask); while { Swapper::swapper.get().alive() } postfix { if is(&Swapper::swapper) { this.Close(); } } }
patch! { LIGHTS = SwitchMinigame::M_Begin, (this: SwitchMinigame, task: PlayerTask); while { Swapper::swapper.get().alive() } postfix { if is(&Swapper::swapper) { this.Close(); } } }

patch! { SCAN = MedScanMinigame::M_FixedUpdate, (this: MedScanMinigame); while { d::TORMapOptions::allowParallelMedBayScans.get() } prefix {
    this.medscan().set_CurrentUser(me().PlayerId());
    this.medscan().UsersList().clear();
    Run
} }
patch! { SABOTAGE_MAP = MapBehaviour::M_ShowSabotageMap, (this: MapBehaviour); prefix {
    if d::HideNSeek::isHideNSeekGM.get() { return if d::HideNSeek::canSabotage.get() { Run } else { Skip }; }
    if d::PropHunt::isPropHuntGM.get() { return Skip; }
    if me().Data().IsDead() && o::deadImpsBlockSabotage.on() { this.ShowNormalMap(); return Skip; }
    Run
} }
