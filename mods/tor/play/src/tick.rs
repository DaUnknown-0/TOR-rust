//! PlayerControlPatch.cs, second part: what happens to every player in every physics step, and the timers of the own role.
use crate::{aim, aim::mine};
use tor::PlayerControlFixedUpdatePatch as Net;
use tor_rules::prelude::*;
use RPCProcedure_GhostInfoTypes as Told;

fn dt() -> f32 { engine::fixed_delta_time() }
fn count_down(t: &Var<f32>) { t.set(t.get() - dt()); }
/// `button.MaxTimer`, `arrow.arrow` ...
fn shown(a: &Arrow) -> GameObject { ArrowBody::of(a).arrow.get() }
/// Is it time to look again? For what searches the whole scene: ten times a second is enough.
fn due(last: &'static MainCell<Cell<f32>>) -> bool { let now = engine::time(); let yes = now < last.get() || now - last.get() > 0.09; if yes { last.set(now); } yes }

own_fn! { pub fn setPetVisibility = call Net::M_setPetVisibility; () {
    let ghost = me().Data().IsDead();
    for p in players() { p.cosmetics().SetPetVisible(!ghost || !p.Data().IsDead()); }
} }

/// The path of the own player, the newest place first. The Time Master walks everybody back on it.
fn place(of: &Managed) -> (Vector3, bool) { let of = Tuple_Vector3_bool(of.clone()); let p = PlaceBody::of(&of); (p.m_Item1.get(), p.m_Item2.get()) }
own_fn! { pub fn bendTimeUpdate = call Net::M_bendTimeUpdate; () {
    let (me, path) = (me(), d::GameHistory::localPlayerPositions.get());
    let all = path.own();
    if !TimeMaster::isRewinding.get() {
        let most = (TimeMaster::rewindTime.get() / dt()).round_ties_even();
        while all.len() as f32 >= most && !all.is_empty() { all.remove_at(all.len() - 1); }
        all.0.borrow_mut().insert(0, Var::holding(PlaceBody::pair(me.transform().position(), me.CanMove()).0));
        return;
    }
    if all.is_empty() {
        TimeMaster::isRewinding.set(false);
        me.set_moveable(true);
        return;
    }
    let (at, free) = place(&all.get(0));
    if free {
        if me.inVent() {
            for vent in d::MapUtilities::CachedShipStatus.get().AllVents().iter() {
                let (mut can, mut could) = (false, false);
                vent.CanUse(me.Data(), &mut can, &mut could);
                if can { me.MyPhysics().RpcExitVent(vent.Id()); vent.SetButtons(false); }
            }
        }
        me.transform().set_position(at);
    } else if all.any(|x| place(x).1) { me.transform().set_position(at); }
    if SubmergedCompatibility::IsSubmerged() { SubmergedCompatibility::ChangeFloor(at.y > -7.0); }
    all.remove_at(0);
    if all.len() > 1 { all.remove_at(0); } // Skip every second position to rewind twice as fast, but never skip the last position
} }

own_fn! { pub fn deputyCheckPromotion = call Net::M_deputyCheckPromotion; (isMeeting: bool) {
    // If LocalPlayer is Deputy, the Sheriff is disconnected and Deputy promotion is enabled, then trigger promotion
    if !mine(&Deputy::deputy) || Deputy::promotesToSheriff.get() == 0 || Deputy::deputy.get().Data().IsDead() || Deputy::promotesToSheriff.get() == 2 && !isMeeting { return; }
    if gone(Sheriff::sheriff.get()) || Sheriff::sheriff.get().Data().IsDead() {
        send(CustomRPC::DeputyPromotes, |_| {});
        RPCProcedure::deputyPromotes();
    }
} }
own_fn! { pub fn sidekickCheckPromotion = call Net::M_sidekickCheckPromotion; () {
    if !mine(&Sidekick::sidekick) || Sidekick::sidekick.get().Data().IsDead() || !Sidekick::promotesToJackal.get() { return; }
    if gone(Jackal::jackal.get()) { promote_sidekick(); }
} }
fn gone(p: PlayerControl) -> bool { !p.alive() || p.Data().alive() && p.Data().Disconnected() }
pub fn promote_sidekick() {
    send(CustomRPC::SidekickPromotes, |_| {});
    RPCProcedure::sidekickPromotes();
}
pub fn promote_lawyer() {
    send(CustomRPC::LawyerPromotesToPursuer, |_| {});
    RPCProcedure::lawyerPromotesToPursuer();
}
own_fn! { pub fn lawyerUpdate = call Net::M_lawyerUpdate; () {
    if !mine(&Lawyer::lawyer) { return; }
    let client = Lawyer::target.get();
    if client.alive() && client.Data().Disconnected() && !Lawyer::lawyer.get().Data().IsDead() { promote_lawyer(); }
} }

own_fn! { pub fn detectiveUpdateFootPrints = call Net::M_detectiveUpdateFootPrints; () {
    if !mine(&Detective::detective) { return; }
    count_down(&Detective::timer);
    if Detective::timer.get() > 0.0 { return; }
    Detective::timer.set(Detective::footprintIntervall.get());
    let me = me();
    for p in players() { if p.alive() && p != me && !p.Data().IsDead() && !p.inVent() { FootprintHolder::Instance().MakeFootprint(p); } }
} }
own_fn! { pub fn deputyUpdate = call Net::M_deputyUpdate; () {
    if !me().alive() { return; }
    let (known, id) = (Deputy::handcuffedKnows.get(), me().PlayerId());
    if !known.get(&id).is_some_and(|left| left <= 0.0) { return; }
    known.remove(&id);
    Deputy::setHandcuffedKnows(false, u8::MAX); // Resets the buttons
    tell_ghosts(Told::HandcuffOver, |_| {});
} }

/// Where a marked player is: himself, or his body once he is dead. None: nowhere on the map.
fn place_of(p: PlayerControl) -> (bool, Vector3) {
    if !p.Data().IsDead() { return (true, p.transform().position()); }
    let id = p.PlayerId();
    UObject::find_all::<DeadBody>(false).iter().find(|b| b.ParentId() == id).map_or((false, p.transform().position()), |b| (true, b.transform().position()))
}
own_fn! { pub fn ninjaUpdate = call Net::M_ninjaUpdate; () {
    let (me, ninja) = (me(), Ninja::ninja.get());
    if Ninja::isInvisble.get() && Ninja::invisibleTimer.get() <= 0.0 && ninja == me {
        let id = ninja.PlayerId();
        send(CustomRPC::SetInvisible, |w| { w.Write_Byte(id); w.Write_Byte(u8::MAX); });
        RPCProcedure::setInvisible(id, u8::MAX);
    }
    let arrow = Ninja::arrow.get();
    if arrow.is_null() || !shown(&arrow).alive() { return; }
    let marked = Ninja::ninjaMarked.get();
    if !mine(&Ninja::ninja) || !Ninja::knowsTargetLocation.get() || !marked.alive() || me.Data().IsDead() { return stay_shown(shown(&arrow), false); }
    static SEARCHED: MainCell<Cell<f32>> = MainCell::new(Cell::new(0.0));
    if marked.Data().IsDead() && !due(&SEARCHED) { return arrow.Update(); }
    let (there, at) = place_of(marked);
    arrow.Update_Vector3_Nullable(at, &Managed::NULL);
    stay_shown(shown(&arrow), there);
} }

fn drop_arrows(list: &Var<List_Arrow>) {
    for a in list.get().to_vec() { destroy_arrow(&a); }
    list.set(new());
}
/// One arrow for every place. They are made anew when their number changed.
fn point_at(list: &Var<List_Arrow>, places: &[Vector3], color: Color) {
    let fresh = list.get().len() as usize != places.len();
    if fresh { drop_arrows(list); }
    let all = list.get();
    for (i, at) in places.iter().enumerate() {
        if fresh {
            let a = Arrow::new(color);
            shown(&a).SetActive(true);
            all.add(&a);
        }
        let a = all.own().get(i);
        if !a.is_null() { a.Update_Vector3_Nullable(*at, &Managed::NULL); }
    }
}
own_fn! { pub fn trackerUpdate = call Net::M_trackerUpdate; () {
    let (tracker, tracked, arrow, meter) = (Tracker::tracker.get(), Tracker::tracked.get(), Tracker::arrow.get(), Tracker::DangerMeterParent.get());
    let own = mine(&Tracker::tracker);
    if !arrow.is_null() && shown(&arrow).alive() {
        if !own {
            stay_shown(shown(&arrow), false);
            if meter.alive() { stay_shown(meter, false); }
            return;
        }
        let mode = Tracker::trackingMode.get();
        let (points, warms) = (mode == 0 || mode == 2, mode == 1 || mode == 2);
        if tracked.alive() && !tracker.Data().IsDead() {
            count_down(&Tracker::timeUntilUpdate);
            if Tracker::timeUntilUpdate.get() <= 0.0 {
                let (there, at) = place_of(tracked);
                if warms { Arrow::UpdateProximity(at); }
                if points { arrow.Update_Vector3_Nullable(at, &Managed::NULL); shown(&arrow).SetActive(there); }
                Tracker::timeUntilUpdate.set(Tracker::updateIntervall.get());
            } else if points { arrow.Update(); }
        } else if tracker.Data().IsDead() {
            if meter.alive() { stay_shown(meter, false); }
            if Tracker::Meter.get().alive() { stay_shown(Tracker::Meter.get().gameObject(), false); }
        }
    }
    // Handle corpses tracking
    if own && Tracker::corpsesTrackingTimer.get() >= 0.0 && !tracker.Data().IsDead() { point_at(&Tracker::localArrows, &Tracker::deadBodyPositions.get().to_vec(), Tracker::color.get()); }
    else if !Tracker::localArrows.get().own().is_empty() { drop_arrows(&Tracker::localArrows); }
} }
own_fn! { pub fn vultureUpdate = call Net::M_vultureUpdate; () {
    if !mine(&Vulture::vulture) || Vulture::localArrows.get().is_null() || !Vulture::showArrows.get() { return; }
    if Vulture::vulture.get().Data().IsDead() { if !Vulture::localArrows.get().own().is_empty() { drop_arrows(&Vulture::localArrows); } return; }
    static SEARCHED: MainCell<Cell<f32>> = MainCell::new(Cell::new(0.0));
    if !due(&SEARCHED) { for a in Vulture::localArrows.get().to_vec() { if !a.is_null() { a.Update(); } } return; }
    let bodies: Vec<Vector3> = UObject::find_all::<DeadBody>(false).iter().map(|b| b.transform().position()).collect();
    point_at(&Vulture::localArrows, &bodies, BLUE);
} }
const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);
const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);

/// Who looks like the Mini right now
fn small(p: PlayerControl) -> bool {
    let (mini, morphling, morphed) = (Mini::mini.get(), Morphling::morphling.get(), Morphling::morphTimer.get() > 0.0);
    mini.alive() && Camouflager::camouflageTimer.get() <= 0.0 && !(mini == morphling && morphed) && (p == mini || morphling.alive() && p == morphling && morphed && Morphling::morphTarget.get() == mini) && !Helpers::MushroomSabotageActive()
}
own_fn! { pub fn playerSizeUpdate = call Net::M_playerSizeUpdate; (p: PlayerControl) {
    let scale = if small(p) { Mini::growingProgress() * 0.35 + 0.35 } else { 0.7 };
    let (t, collider) = (p.transform(), CircleCollider2D(p.Collider().0));
    let size = Vector3::new(scale, scale, 1.0);
    if t.localScale() != size { t.set_localScale(size); }
    // the player gets smaller, so the collider has to be larger by the same factor
    let radius = tor::Mini::defaultColliderRadius * 0.7 / scale;
    if collider.radius() != radius { collider.set_radius(radius); }
    let down = Vector2::new(0.0, -tor::Mini::defaultColliderOffset);
    if collider.offset() != down { collider.set_offset(down); }
} }

/// The text "Info" beside a name, made from the name. Other mods look for it by its name.
fn below(name: TextMeshPro, y: f32, size: f32) -> TextMeshPro {
    let parent = name.transform().parent();
    let known = parent.FindChild("Info");
    if known.alive() && known.get::<TextMeshPro>().alive() { return known.get(); }
    let t = instantiate(name, parent);
    let at = t.transform().localPosition();
    t.transform().set_localPosition(Vector3 { y: at.y + y, ..at });
    t.set_fontSize(t.fontSize() * size);
    t.gameObject().set_name("Info");
    if y > 0.0 { t.set_color(t.color().alpha(1.0)); }
    t
}
/// Finished and all tasks of a player. Over the function that other mods change.
fn tasks_of(p: PlayerControl) -> (i32, i32) { let t = Tuple_i32_i32(history::taskInfo(p.Data())); let t = TasksBody::of(&t); (t.m_Item1.get(), t.m_Item2.get()) }
own_fn! { pub fn updatePlayerInfo = call Net::M_updatePlayerInfo; () {
    let (me, meeting) = (me(), MeetingHud::Instance());
    let areas: Vec<PlayerVoteArea> = if meeting.alive() && !meeting.playerStates().is_null() { meeting.playerStates().iter().collect() } else { Vec::new() };
    let lawyer = Lawyer::lawyerKnowsRole.get() && me == Lawyer::lawyer.get();
    let ghost = me.Data().IsDead();
    let (see_roles, see_tasks) = (TORMapOptions::ghostsSeeRoles.get(), TORMapOptions::ghostsSeeInformation.get());
    for p in players() {
        // Colorblind Text in Meeting
        let area = areas.iter().copied().find(|a| a.TargetPlayerId() == p.PlayerId()).unwrap_or(PlayerVoteArea::NULL);
        if area.alive() && engine::active_self(area.ColorBlindName().gameObject()) {
            let t = area.ColorBlindName().transform();
            stay_at(t, Vector3::new(0.3384, 0.23334, -0.01));
            let size = Vector3::new(0.72, 0.8, 0.8);
            if t.localScale() != size { t.set_localScale(size); }
        }
        // Colorblind Text During the round
        let c = p.cosmetics();
        let color_name = c.colorBlindText();
        if color_name.alive() && c.showColorBlindText() && engine::active_self(color_name.gameObject()) { stay_at(color_name.transform(), Vector3::new(0.0, -1.0, 0.0)); }
        // This moves both the name AND the colorblindtext behind objects (if the player is behind the object), like the rock on polus
        let names = c.nameText().transform().parent();
        stay_at(names, Vector3 { z: -0.0001, ..names.localPosition() });

        let client = lawyer && p == Lawyer::target.get();
        if !(client || p == me || ghost) { continue; }
        let info = below(c.nameText(), 0.225, 0.75);
        let vote = if area.alive() { below(area.NameText(), -0.2, 0.6) } else { TextMeshPro::NULL };
        // Set player name higher to align in middle
        if vote.alive() { stay_at(area.NameText().transform(), Vector3::new(0.3384, 0.0311, -0.1)); }

        let (done, all) = tasks_of(p);
        let tasks = if all > 0 { format!("<color=#FAD934FF>({done}/{all})</color>") } else { String::new() };
        let role = |modifiers: bool| info::GetRolesString(p, true, modifiers, false).to_string();
        let full = || role(TORMapOptions::ghostsSeeModifier.get());
        let both = |role: &str| format!("{role} {tasks}").trim().to_string();
        let (text, in_meeting) = if p == me {
            let role = if ghost { full() } else { role(false) };
            let panel = HudManager::Instance().TaskPanel();
            if panel.alive() { say(panel.tab().transform().FindChild("TabText_TMP").get::<TextMeshPro>(), &format!("Tasks {tasks}")); }
            let vote = both(&role);
            (if p == Swapper::swapper.get() { role + &cs(Swapper::color.get(), format!(" ({})", Swapper::charges.get())) } else { role }, vote)
        } else {
            let t = if see_roles && see_tasks { both(&full()) } else if see_tasks { tasks.clone() } else if see_roles || client { full() } else { String::new() };
            (t.clone(), t)
        };
        say(info, &text);
        stay_shown(info.gameObject(), p.Visible());
        if vote.alive() { say(vote, if meeting.state() == MeetingHud_VoteStates::Results { "" } else { &in_meeting }); }
    }
} }

/// Does a role get something back for the tasks it finished? `next` is the number of tasks for the next time.
fn earned(role: &Var<PlayerControl>, next: &Var<i32>, every: &Var<i32>) -> bool {
    if !mine(role) || me().Data().IsDead() || tasks_of(me()).0 != next.get() { return false; }
    next.set(next.get() + every.get());
    true
}
fn up_to(n: &Var<i32>, most: f32) { if most > n.get() as f32 { n.set(n.get() + 1); } }
own_fn! { pub fn securityGuardUpdate = call Net::M_securityGuardUpdate; () {
    if earned(&SecurityGuard::securityGuard, &SecurityGuard::rechargedTasks, &SecurityGuard::rechargeTasksNumber) { up_to(&SecurityGuard::charges, SecurityGuard::maxCharges.get() as f32); }
} }
own_fn! { pub fn hackerUpdate = call Net::M_hackerUpdate; () {
    if earned(&Hacker::hacker, &Hacker::rechargedTasks, &Hacker::rechargeTasksNumber) { for n in [&Hacker::chargesVitals, &Hacker::chargesAdminTable] { up_to(n, Hacker::toolsNumber.get()); } }
} }
own_fn! { pub fn trapperUpdate = call Net::M_trapperUpdate; () {
    if earned(&Trapper::trapper, &Trapper::rechargedTasks, &Trapper::rechargeTasksNumber) { up_to(&Trapper::charges, Trapper::maxCharges.get() as f32); }
} }
own_fn! { pub fn swapperUpdate = call Net::M_swapperUpdate; () {
    if !mine(&Swapper::swapper) || me().Data().IsDead() || tasks_of(me()).0 as f32 != Swapper::rechargedTasks.get() { return; }
    Swapper::rechargedTasks.set(Swapper::rechargedTasks.get() + Swapper::rechargeTasksNumber.get());
    Swapper::charges.set(Swapper::charges.get() + 1);
} }

own_fn! { pub fn snitchUpdate = call Net::M_snitchUpdate; () {
    let snitch = Snitch::snitch.get();
    if !snitch.alive() || !Snitch::needsUpdate.get() { return; }
    let dead = snitch.Data().IsDead();
    let (done, all) = tasks_of(snitch);
    if all == 0 { return; }
    let text = d::Snitch::text.get();
    let told = Snitch::isRevealed.get() && match Snitch::targets.get() { Snitch_Targets::EvilPlayers => Helpers::isEvil(me()), Snitch_Targets::Killers => Helpers::isKiller(me()), _ => false };
    if !told { if text.alive() { destroy(text.gameObject()); d::Snitch::text.clear(); } }
    else if text.alive() { say(text, &if dead { "Snitch is dead!".to_string() } else { format!("Snitch is alive: {done}/{all}") }); }
    else {
        let hud = HudManager::Instance();
        let text = instantiate(hud.KillButton().cooldownTimerText(), hud.transform());
        text.set_enableWordWrapping(false);
        let t = text.transform();
        t.set_localScale(Vector3::ONE * 0.75);
        t.set_localPosition(t.localPosition() + Vector3::new(0.0, 1.8, -69.0));
        text.gameObject().SetActive(true);
        d::Snitch::text.set(text);
    }
    if dead { if !MeetingHud::Instance().alive() { Snitch::needsUpdate.set(false); } }
    else if all - done <= Snitch::taskCountForReveal.get() { Snitch::isRevealed.set(true); }
} }

/// The small figure of a player at the bottom left.
fn icon(id: u8) -> Option<GameObject> { d::TORMapOptions::playerIcons.get().get(&id).filter(|i| i.alive() && i.gameObject().alive()).map(|i| i.gameObject()) }
fn may_be_hunted(p: PlayerControl) -> bool {
    let i = p.Data();
    let partner = Lovers::getPartner(BountyHunter::bountyHunter.get());
    !i.IsDead() && !i.Disconnected() && !i.Role().IsImpostor() && p != Spy::spy.get() && !(p == Sidekick::sidekick.get() && Sidekick::wasTeamRed.get()) && !(p == Jackal::jackal.get() && Jackal::wasTeamRed.get())
        && (p != Mini::mini.get() || Mini::isGrownUp()) && (!partner.alive() || p != partner)
}
own_fn! { pub fn bountyHunterUpdate = call Net::M_bountyHunterUpdate; () {
    if !mine(&BountyHunter::bountyHunter) { return; }
    let text = BountyHunter::cooldownText.get();
    if me().Data().IsDead() {
        if BountyHunter::arrow.get().is_null() && text.0.is_null() && BountyHunter::bounty.get().is_null() { return; }
        destroy_arrow(&BountyHunter::arrow.get());
        BountyHunter::arrow.clear();
        if text.alive() { destroy(text.gameObject()); }
        BountyHunter::cooldownText.clear();
        BountyHunter::bounty.clear();
        hide_icons();
        return;
    }
    count_down(&BountyHunter::arrowUpdateTimer);
    count_down(&BountyHunter::bountyUpdateTimer);
    let mut bounty = BountyHunter::bounty.get();
    if !bounty.alive() || BountyHunter::bountyUpdateTimer.get() <= 0.0 {
        // Set new bounty
        BountyHunter::arrowUpdateTimer.set(0.0); // Force arrow to update
        BountyHunter::bountyUpdateTimer.set(BountyHunter::bountyDuration.get());
        let who: Vec<PlayerControl> = players().filter(|p| may_be_hunted(*p)).collect();
        if who.is_empty() {
            // nobody left to hunt: The Other Roles fails here in every step
            BountyHunter::bounty.clear();
            BountyHunter::bountyUpdateTimer.set(0.0);
            hide_icons();
            for g in [BountyHunter::arrow.get()].iter().filter(|a| !a.is_null()).map(shown) { stay_shown(g, false); }
            if text.alive() { stay_shown(text.gameObject(), false); }
            return;
        }
        bounty = who[random_from(0, who.len() as i32) as usize];
        BountyHunter::bounty.set(bounty);
        tell_ghosts(Told::BountyTarget, |w| w.Write_Byte(bounty.PlayerId()));
        // Show poolable player
        if HudManager::Instance().alive() && HudManager::Instance().UseButton().alive() {
            hide_icons();
            if let Some(g) = icon(bounty.PlayerId()) { g.SetActive(true); }
        }
    }
    let meeting = MeetingHud::Instance().alive();
    if meeting { if let Some(g) = icon(bounty.PlayerId()) { stay_shown(g, false); } }
    if text.alive() {
        say(text, &(BountyHunter::bountyUpdateTimer.get().clamp(0.0, BountyHunter::bountyDuration.get()).ceil() as i32).to_string());
        stay_shown(text.gameObject(), !meeting);
    }
    if BountyHunter::showArrow.get() {
        if BountyHunter::arrow.get().is_null() { BountyHunter::arrow.set(Arrow::new(RED)); }
        let arrow = BountyHunter::arrow.get();
        if BountyHunter::arrowUpdateTimer.get() <= 0.0 {
            arrow.Update_Vector3_Nullable(bounty.transform().position(), &Managed::NULL);
            BountyHunter::arrowUpdateTimer.set(BountyHunter::arrowUpdateIntervall.get());
        }
        arrow.Update();
    }
} }

own_fn! { pub fn morphlingAndCamouflagerUpdate = call Net::M_morphlingAndCamouflagerUpdate; () {
    use d::PlayerControlFixedUpdatePatch::mushroomSaboWasActive as was_mixed;
    let mixed = Helpers::MushroomSabotageActive();
    if mixed && !was_mixed.get() { was_mixed.set(true); }
    let (camouflage, morph) = (Camouflager::camouflageTimer.get(), Morphling::morphTimer.get());
    if camouflage != 0.0 { Camouflager::camouflageTimer.set((camouflage - dt()).max(0.0)); }
    if morph != 0.0 { Morphling::morphTimer.set((morph - dt()).max(0.0)); }
    if mixed { return; }
    let as_target = || {
        let (p, target) = (Morphling::morphling.get(), Morphling::morphTarget.get());
        if Morphling::morphTimer.get() <= 0.0 || !p.alive() || !target.alive() { return; }
        let l = target.Data().DefaultOutfit();
        Helpers::setLook(p, target.Data().PlayerName(), l.ColorId(), l.HatId(), l.VisorId(), l.SkinId(), l.PetId(), true);
    };
    // Camouflage reset and set Morphling look if necessary
    if camouflage > 0.0 && Camouflager::camouflageTimer.get() <= 0.0 { Camouflager::resetCamouflage(); as_target(); }
    // If the MushRoomSabotage ends while Morph is still active set the Morphlings look to the target's look
    if was_mixed.get() {
        as_target();
        if Camouflager::camouflageTimer.get() > 0.0 { let e = Str::new(""); for p in players() { Helpers::setLook(p, e, 6, e, e, e, e, true); } }
    }
    // Morphling reset (only if camouflage is inactive)
    if Camouflager::camouflageTimer.get() <= 0.0 && morph > 0.0 && Morphling::morphTimer.get() <= 0.0 && Morphling::morphling.get().alive() { Morphling::resetMorph(); }
    was_mixed.set(false);
} }

own_fn! { pub fn baitUpdate = call Net::M_baitUpdate; () {
    let active = Bait::active.get();
    if active.is_null() || active.own().is_empty() { return; }
    for (body, left) in active.to_vec() {
        active.set(&body, &(left - dt()));
        if left > 0.0 { continue; }
        active.remove(&body);
        let b = DeadPlayerBody::of(&body);
        let killer = b.killerIfExisting.get();
        if !killer.alive() || !is_me(killer.PlayerId()) { continue; }
        Helpers::handleVampireBiteOnBodyReport(); // Manually call Vampire handling, since the CmdReportDeadBody Prefix won't be called
        let (reporter, dead) = (killer.PlayerId(), b.player.get().PlayerId());
        RPCProcedure::uncheckedCmdReportDeadBody(reporter, dead);
        send(CustomRPC::UncheckedCmdReportDeadBody, |w| { w.Write_Byte(reporter); w.Write_Byte(dead); });
    }
} }
own_fn! { pub fn bloodyUpdate = call Net::M_bloodyUpdate; () {
    let active = Bloody::active.get();
    if active.is_null() || active.own().is_empty() { return; }
    for (id, left) in active.to_vec() {
        let killer = Helpers::playerById(id);
        active.set(&id, &(left - dt()));
        // the killer is dead, has left the game, or the time is up
        if left <= 0.0 || !killer.alive() || killer.Data().IsDead() { active.remove(&id); continue; }
        if let Some(victim) = Bloody::bloodyKillerMap.get().get(&id) { thunk!("call|TheOtherRoles.Objects.Bloodytrail|Drop|PlayerControl,PlayerControl" => (), killer => PlayerControl, Helpers::playerById(victim) => PlayerControl); }
    }
} }

// Mini set adapted button cooldown for Vampire, Sheriff, Jackal, Sidekick, Warlock, Cleaner
own_fn! { pub fn miniCooldownUpdate = call Net::M_miniCooldownUpdate; () {
    use d::HudManagerStartPatch::*;
    if !mine(&Mini::mini) { return; }
    let by = if Mini::isGrownUp() { 0.66 } else { 2.0 };
    for (button, cooldown) in [(&sheriffKillButton, Sheriff::cooldown.get()), (&vampireKillButton, Vampire::cooldown.get()), (&jackalKillButton, Jackal::cooldown.get()), (&sidekickKillButton, Sidekick::cooldown.get()), (&warlockCurseButton, Warlock::cooldown.get()),
        (&cleanerCleanButton, Cleaner::cooldown.get()), (&witchSpellButton, Witch::cooldown.get() + Witch::currentCooldownAddition.get()), (&ninjaButton, Ninja::cooldown.get()), (&thiefKillButton, Thief::cooldown.get())] {
        let button = button.get();
        if !button.is_null() { CustomButtonBody::of(&button).MaxTimer.set(cooldown * by); }
    }
} }

own_fn! { pub fn hunterUpdate = call Net::M_hunterUpdate; () {
    use d::{HideNSeek::*, Hunted, Hunter};
    if !isHideNSeekGM.get() { return; }
    let text = timerText.get();
    if !text.alive() {
        let hud = HudManager::Instance();
        if hud.alive() && hud.roomTracker().alive() {
            let g = instantiate(hud.roomTracker().gameObject(), hud.transform());
            UObject::DestroyImmediate(g.get::<RoomTracker>());
            timerText.set(g.get::<TMP_Text>());
            // Use local position to place it in the player's view instead of the world location
            let at = g.transform().localPosition();
            g.transform().set_localPosition(Vector3::new(0.0, if DataManager::Settings().Gameplay().StreamerMode() { 2.0 } else { -1.8 }, at.z));
        }
    } else {
        let seconds = timer.get() as i32;
        let (tag, color) = if isWaitingTimer.get() { ("#0000cc", BLUE) } else { ("#FF0000FF", RED) };
        say(text, &format!("<color={tag}> {:02}:{:02}</color>", seconds / 60, seconds % 60));
        say_in(text, color);
    }
    if HideNSeek::isHunted() && !Hunted::taskPunish.get() && !isWaitingTimer.get() {
        let (done, all) = tasks_of(me());
        if done == all {
            let less = taskPunish.get();
            send(CustomRPC::ShareTimer, |w| w.Write_Single(less));
            RPCProcedure::shareTimer(less);
            Hunted::taskPunish.set(true);
        }
    }
    if !HideNSeek::isHunter() { return; }
    let arrows = Hunter::localArrows.get();
    let prey: Vec<PlayerControl> = if Hunter::arrowActive.get() { players().filter(|p| !p.Data().IsDead() && !p.Data().Role().IsImpostor()).collect() } else { Vec::new() };
    while (arrows.len() as usize) < prey.len() { arrows.add(&Arrow::new(BLUE)); }
    for (i, a) in arrows.to_vec().iter().enumerate().filter(|(_, a)| !a.is_null()) {
        let p = prey.get(i);
        stay_shown(shown(a), p.is_some());
        if let Some(p) = p { a.Update_Vector3_Nullable(p.transform().position(), &Managed::NULL); }
    }
} }

own_fn! { pub fn Postfix = call Net::M_Postfix; (this: PlayerControl) {
    if AmongUsClient::Instance().GameState() != InnerNetClient_GameStates::Started || GameOptionsManager::Instance().currentGameOptions().GameMode() == GameModes::HideNSeek { return; }
    // Mini and Morphling shrink
    if !d::PropHunt::isPropHuntGM.get() { step!("playerSizeUpdate", playerSizeUpdate(this)); }
    if me() != this { return; }
    step!("setBasePlayerOutlines", aim::setBasePlayerOutlines());
    step!("refreshRoleDescription", Helpers::refreshRoleDescription(this));
    step!("updatePlayerInfo", updatePlayerInfo());
    step!("setPetVisibility", setPetVisibility());
    step!("bendTimeUpdate", bendTimeUpdate());
    step!("morphlingSetTarget", aim::morphlingSetTarget());
    step!("medicSetTarget", aim::medicSetTarget());
    step!("shifterSetTarget", aim::shifterSetTarget());
    step!("sheriffSetTarget", aim::sheriffSetTarget());
    step!("deputySetTarget", aim::deputySetTarget());
    step!("deputyUpdate", deputyUpdate());
    step!("detectiveUpdateFootPrints", detectiveUpdateFootPrints());
    step!("trackerSetTarget", aim::trackerSetTarget());
    step!("vampireSetTarget", aim::vampireSetTarget());
    step!("Garlic.UpdateAll", Garlic::UpdateAll());
    step!("Trap.Update", Trap::Update());
    step!("eraserSetTarget", aim::eraserSetTarget());
    step!("engineerUpdate", aim::engineerUpdate());
    step!("trackerUpdate", trackerUpdate());
    step!("jackalSetTarget", aim::jackalSetTarget());
    step!("sidekickSetTarget", aim::sidekickSetTarget());
    step!("impostorSetTarget", aim::impostorSetTarget());
    step!("warlockSetTarget", aim::warlockSetTarget());
    step!("deputyCheckPromotion", deputyCheckPromotion(false));
    step!("sidekickCheckPromotion", sidekickCheckPromotion());
    step!("securityGuardSetTarget", aim::securityGuardSetTarget());
    step!("securityGuardUpdate", securityGuardUpdate());
    step!("arsonistSetTarget", aim::arsonistSetTarget());
    step!("snitchUpdate", snitchUpdate());
    step!("bountyHunterUpdate", bountyHunterUpdate());
    step!("vultureUpdate", vultureUpdate());
    step!("mediumSetTarget", aim::mediumSetTarget());
    step!("morphlingAndCamouflagerUpdate", morphlingAndCamouflagerUpdate());
    step!("lawyerUpdate", lawyerUpdate());
    step!("pursuerSetTarget", aim::pursuerSetTarget());
    step!("witchSetTarget", aim::witchSetTarget());
    step!("ninjaSetTarget", aim::ninjaSetTarget());
    step!("NinjaTrace.UpdateAll", NinjaTrace::UpdateAll());
    step!("ninjaUpdate", ninjaUpdate());
    step!("thiefSetTarget", aim::thiefSetTarget());
    step!("Silhouette.UpdateAll", Silhouette::UpdateAll());
    step!("hackerUpdate", hackerUpdate());
    step!("swapperUpdate", swapperUpdate());
    step!("trapperUpdate", trapperUpdate());
    // -- MODIFIER--
    step!("baitUpdate", baitUpdate());
    step!("bloodyUpdate", bloodyUpdate());
    step!("miniCooldownUpdate", miniCooldownUpdate());
    step!("Chameleon.update", Chameleon::update());
    step!("Bomb.update", Bomb::update());
    // -- GAME MODE --
    step!("hunterUpdate", hunterUpdate());
    step!("PropHunt.update", PropHunt::update());
} }
patch! { TICK = PlayerControl::M_FixedUpdate, (this: PlayerControl); postfix { Postfix(this); } }
