//! MapOptions.cs, GameHistory.cs, TasksHandler.cs, MapUtilities.cs and who may guess: what a round remembers beside the roles.
use crate::prelude::*;

pub mod TORMapOptions {
    use crate::prelude::*;
    pub use d::TORMapOptions::*;
    own_fn! { pub fn clearAndReloadMapOptions = call tor::TORMapOptions::M_clearAndReloadMapOptions; () {
        meetingsCount.set(0);
        camerasToAdd.set(new());
        ventsToSeal.set(new());
        playerIcons.set(new());
        maxNumberOfMeetings.set(o::maxNumberOfMeetings.pick());
        blockSkippingInEmergencyMeetings.set(o::blockSkippingInEmergencyMeetings.on());
        noVoteIsSelfVote.set(o::noVoteIsSelfVote.on());
        hidePlayerNames.set(o::hidePlayerNames.on());
        allowParallelMedBayScans.set(o::allowParallelMedBayScans.on());
        shieldFirstKill.set(o::shieldFirstKill.on());
        firstKillPlayer.clear();
    } }
}

/// The player `id` in the list of the dead.
pub fn dead(id: u8) -> Option<DeadPlayer> { d::GameHistory::deadPlayers.get().own().find(|x| DeadPlayerBody::of(x).player.get().PlayerId() == id) }
own_fn! { pub fn new_dead = new "TheOtherRoles.DeadPlayer|PlayerControl,System.DateTime,TheOtherRoles.DeadPlayer+CustomDeathReason,PlayerControl"; (player: PlayerControl, timeOfDeath: Managed, deathReason: DeadPlayer_CustomDeathReason, killerIfExisting: PlayerControl) -> DeadPlayer {
    let b = DeadPlayerBody::default();
    b.player.set(player);
    b.timeOfDeath.set(timeOfDeath);
    b.deathReason.set(deathReason);
    b.killerIfExisting.set(killerIfExisting);
    b.make()
} }
/// PropHunt.currentObject: what every player looks like (name of the object, its x)
pub static PROPS: MainCell<RefCell<std::collections::BTreeMap<u8, (String, f32)>>> = MainCell::new(RefCell::new(std::collections::BTreeMap::new()));

pub mod GameHistory {
    use crate::prelude::*;
    pub use d::GameHistory::*;
    own_fn! { pub fn clearGameHistory = call tor::GameHistory::M_clearGameHistory; () {
        localPlayerPositions.set(new());
        deadPlayers.set(new());
    } }
    own_fn! { pub fn overrideDeathReasonAndKiller = call tor::GameHistory::M_overrideDeathReasonAndKiller; (player: PlayerControl, deathReason: DeadPlayer_CustomDeathReason, killer: PlayerControl) {
        if let Some(x) = history::dead(player.PlayerId()) {
            let b = DeadPlayerBody::of(&x);
            b.deathReason.set(deathReason);
            if killer.alive() { b.killerIfExisting.set(killer); }
        } else if player.alive() { deadPlayers.get().own().push(history::new_dead(player, utc_now(), deathReason, killer)); }
    } }
}

/// Finished and all tasks of a player that count.
pub fn tasks(p: NetworkedPlayerInfo) -> (i32, i32) {
    if !p.alive() || p.Disconnected() || p.Tasks().0.is_null() || !p.Object().alive() { return (0, 0); }
    let role = p.Role();
    if !role.alive() || !role.TasksCountTowardProgress() || Helpers::hasFakeTasks(p.Object()) || role.IsImpostor() { return (0, 0); }
    p.Tasks().iter().fold((0, 0), |(done, all), t| (done + t.Complete() as i32, all + 1))
}
own_fn! { pub fn taskInfo = call tor::TasksHandler::M_taskInfo; (playerInfo: NetworkedPlayerInfo) -> Managed { let (done, all) = tasks(playerInfo); TasksBody::pair(done, all).0 } }
patch! { RECOUNT = GameData::M_RecomputeTaskCounts, (this: GameData); prefix {
    let id = |p: PlayerControl| p.live().map(|p| p.PlayerId());
    let (lawyer, pursuer, thief) = (id(d::Lawyer::lawyer.get()), d::Pursuer::pursuer.get(), id(d::Thief::thief.get()));
    let (mut done, mut all) = (0, 0);
    for p in GameData::Instance().AllPlayers().iter() {
        let own = Some(p.PlayerId());
        if p.Object().alive() && roles::Lovers::hasAliveKillingLover(p.Object()) // Tasks do not count if a Crewmate has an alive killing Lover
            || own == lawyer // Tasks of the Lawyer do not count
            || own == id(pursuer) && pursuer.Data().IsDead() // Tasks of the Pursuer only count, if he's alive
            || own == thief { continue; } // Thief's tasks only count after joining crew team as sheriff (and then the thief is not the thief anymore)
        let (a, b) = tasks(p);
        done += a;
        all += b;
    }
    this.set_TotalTasks(all);
    this.set_CompletedTasks(done);
    Skip
} }

pub mod MapUtilities {
    use crate::prelude::*;
    pub use d::MapUtilities::*;
    own_fn! { pub fn MapDestroyed = call tor::MapUtilities::M_MapDestroyed; () { CachedShipStatus.set(ShipStatus::Instance()); _systems.get().clear(); } }
    own_fn! { pub fn Systems = call tor::MapUtilities::M_Systems; () -> Dict_SystemTypes_Obj {
        let all = _systems.get();
        if all.len() == 0 && CachedShipStatus.get().alive() { for (k, v) in CachedShipStatus.get().Systems().iter() { all.set(&k, &v.obj()); } }
        all
    } }
    /// One system of the map as what it is: `system::<SwitchSystem>(SystemTypes::Electrical)`. Null when the map has none or another one there.
    pub fn system<T: il2::obj::Typed>(t: SystemTypes) -> T {
        let ship = CachedShipStatus.get();
        let s = if ship.alive() { ship.Systems().get(t) } else { None };
        Obj(s.map_or(core::ptr::null_mut(), |s| s.0)).cast::<T>()
    }
}
patch! { MAP_THERE = ShipStatus::M_Awake, (this: ShipStatus); postfix @LAST {
    d::MapUtilities::CachedShipStatus.set(this);
    SubmergedCompatibility::SetupMap(this);
} }
patch! { MAP_GONE = ShipStatus::M_OnDestroy, (this: ShipStatus); postfix @LAST {
    MapUtilities::MapDestroyed();
    SubmergedCompatibility::SetupMap(ShipStatus::NULL);
} }

pub mod HandleGuesser {
    use super::GuesserGM as Mode;
    use crate::prelude::*;
    use roles::Guesser as Role;
    pub use d::HandleGuesser::*;
    use tor::HandleGuesser as Net;
    picture! { getTargetSprite = Net::M_getTargetSprite, targetSprite, "TargetIcon.png", 150.0 }
    own_fn! { pub fn isGuesser = call Net::M_isGuesser; (playerId: u8) -> bool { if isGuesserGm.get() { Mode::isGuesser(playerId) } else { Role::isGuesser(playerId) } } }
    own_fn! { pub fn clear = call Net::M_clear; (playerId: u8) { if isGuesserGm.get() { Mode::clear(playerId) } else { Role::clear(playerId) } } }
    own_fn! { pub fn remainingShots = call Net::M_remainingShots; (playerId: u8, shoot: bool) -> i32 { if isGuesserGm.get() { Mode::remainingShots(playerId, shoot) } else { Role::remainingShots(playerId, shoot) } } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        Role::clearAndReload();
        Mode::clearAndReload();
        isGuesserGm.set(d::TORMapOptions::gameMode.get() == CustomGamemodes::Guesser);
        let (snitch, many, shield, spy) = if isGuesserGm.get() { (&o::guesserGamemodeCantGuessSnitchIfTaksDone, &o::guesserGamemodeHasMultipleShotsPerMeeting, &o::guesserGamemodeKillsThroughShield, &o::guesserGamemodeEvilCanKillSpy) }
            else { (&o::guesserCantGuessSnitchIfTaksDone, &o::guesserHasMultipleShotsPerMeeting, &o::guesserKillsThroughShield, &o::guesserEvilCanKillSpy) };
        guesserCantGuessSnitch.set(snitch.on());
        hasMultipleShotsPerMeeting.set(many.on());
        killsThroughShield.set(shield.on());
        evilGuesserCanGuessSpy.set(spy.on());
        if isGuesserGm.get() { tasksToUnlock.set(round(o::guesserGamemodeCrewGuesserNumberOfTasks.float())); }
    } }
}
/// Guesser as a game mode: several of them
pub mod GuesserGM {
    use crate::prelude::*;
    pub use d::GuesserGM::*;
    use tor::GuesserGM as Net;
    fn find(id: u8) -> Option<Net> { guessers.get().own().find_last(|x| GuesserGMBody::of(x).guesser.get().PlayerId() == id) }
    own_fn! { pub fn new_guesser = new "TheOtherRoles.CustomGameModes.GuesserGM|PlayerControl"; (player: PlayerControl) -> Net {
        let b = GuesserGMBody::default();
        b.guesser.set(player);
        b.shots.set(round(o::guesserGamemodeNumberOfShots.float()));
        b.tasksToUnlock.set(round(o::guesserGamemodeCrewGuesserNumberOfTasks.float()));
        let g = b.make();
        guessers.get().own().push(g.clone());
        g
    } }
    own_fn! { pub fn remainingShots = call Net::M_remainingShots; (playerId: u8, shoot: bool) -> i32 {
        let Some(g) = find(playerId) else { return 0 };
        let shots = &GuesserGMBody::of(&g).shots;
        if shoot { shots.set(shots.get() - 1); }
        shots.get()
    } }
    own_fn! { pub fn clear = call Net::M_clear; (playerId: u8) {
        let Some(g) = find(playerId) else { return };
        let b = GuesserGMBody::of(&g);
        b.guesser.clear();
        b.shots.set(round(o::guesserGamemodeNumberOfShots.float()));
        b.tasksToUnlock.set(round(o::guesserGamemodeCrewGuesserNumberOfTasks.float()));
        guessers.get().own().remove(&g);
    } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () { guessers.set(new()); } }
    own_fn! { pub fn isGuesser = call Net::M_isGuesser; (playerId: u8) -> bool { find(playerId).is_some() } }
}
