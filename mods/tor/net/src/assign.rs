//! RoleAssignmentPatch.cs: the host gives out roles and modifiers.
use tor_rules::prelude::*;
use tor::{RoleManagerSelectRolesPatch as Net, RoleManagerSelectRolesPatch_RoleAssignmentData as Data};
use d::RoleManagerSelectRolesPatch::{crewValues, impValues, isEvilGuesser, playerRoleMap};
use RoleManagerSelectRolesPatch_RoleAssignmentDataBody as DataBody;
use history::GuesserGM;

type Rates = Dict_u8_i32;
fn normal() -> bool { GameOptionsManager::Instance().CurrentGameOptions().GameMode() == GameModes::Normal }
fn mode() -> CustomGamemodes { d::TORMapOptions::gameMode.get() }
fn hunted() -> bool { matches!(mode(), CustomGamemodes::HideNSeek | CustomGamemodes::PropHunt) }
/// rnd.Next(1, 101) <= setting * 10
fn lucky(o: &Var<CustomOption>) -> bool { random_from(1, 101) <= o.pick() * 10 }
fn impostor(p: &PlayerControl) -> bool { p.Data().Role().IsImpostor() }
/// Everybody for whom `f` says yes, in a new order.
fn drawn(f: impl Fn(&PlayerControl) -> bool) -> List_PlayerControl { List_PlayerControl::made(shuffled(players().filter(|p| f(p)).collect())) }
fn without(list: &List_PlayerControl, id: u8) { crate::rpc::drop_player(list, id) }

// no roles of the game itself while ours are in it
patch! { NO_VANILLA = RoleOptionsCollectionV08::M_GetNumPerGame, (this: RoleOptionsCollectionV08, role: RoleTypes) -> (result: i32); postfix { if normal() { result = 0; } } }
patch! { IMPOSTORS = IGameOptionsExtensions::M_GetAdjustedNumImpostors, (options: IGameOptions, count: i32) -> (result: i32); postfix {
    if hunted() { result = if mode() == CustomGamemodes::HideNSeek { round(o::hideNSeekHunterCount.float()) } else { o::propHuntNumberOfHunters.count() }; }
    else if normal() { result = GameOptionsManager::Instance().CurrentGameOptions().NumImpostors().clamp(1, 3); } // the limits of the game do not count here
} }
patch! { VALID = GameOptionsData::M_Validate, (this: GameOptionsData, players: i32) -> (ok: bool); postfix {
    if mode() == CustomGamemodes::HideNSeek || !normal() { return; }
    if mode() == CustomGamemodes::PropHunt { this.set_NumImpostors(o::propHuntNumberOfHunters.count()); }
    this.set_NumImpostors(GameOptionsManager::Instance().CurrentGameOptions().NumImpostors());
} }

own_fn! { pub fn isGuesserGamemode = call Net::M_isGuesserGamemode; () -> bool { mode() == CustomGamemodes::Guesser } }
own_fn! { pub fn Postfix = call Net::M_Postfix; () {
    send(CustomRPC::ResetVaribles, |_| {});
    crate::rpc::resetVariables();
    if hunted() || GameOptionsManager::Instance().currentGameOptions().GameMode() == GameModes::HideNSeek || crate::draft::isEnabled() { return; }
    assignRoles();
} }
patch! { ROLES = RoleManager::M_SelectRoles, (this: RoleManager); postfix { Postfix(); } }

own_fn! { pub fn assignRoles = call Net::M_assignRoles; () {
    let data = getRoleAssignmentData();
    assignSpecialRoles(data.clone()); // the mafia first: one chance for several players, no tickets
    selectFactionForFactionIndependentRoles(data.clone());
    assignEnsuredRoles(data.clone()); // then what is always in the game
    assignDependentRoles(data.clone()); // roles that can bring another one
    assignChanceRoles(data.clone()); // the rest by tickets
    assignRoleTargets(data); // Lawyer & Prosecutor
    if isGuesserGamemode() { assignGuesserGamemode(); }
    assignModifiers();
} }

own_fn! { pub fn getRoleAssignmentData = call Net::M_getRoleAssignmentData; () -> Data {
    // Crewmate and neutral roles go to the crew of the game, impostor roles to its impostors
    let (crewmates, impostors) = (drawn(|p| !impostor(p)), drawn(impostor));
    let crew = crewmates.len() as i32;
    let range = |min: &Var<CustomOption>, max: &Var<CustomOption>| { let max = max.pick(); (min.pick().min(max), max) };
    let mut c = range(&o::crewmateRolesCountMin, &o::crewmateRolesCountMax);
    let n = range(&o::neutralRolesCountMin, &o::neutralRolesCountMax);
    let i = range(&o::impostorRolesCountMin, &o::impostorRolesCountMax);
    // Everybody gets a role: the crew has what the neutrals leave
    let fill = o::crewmateRolesFill.on();
    if fill { c = (crew - n.1, crew - n.0); }
    let [mut crewCount, neutralCount, impCount] = [c, n, i].map(|(min, max)| random_from(min, max + 1));
    if fill { crewCount = crewCount.max(crew - neutralCount); }

    let rates = |list: &[(RoleId, &Var<CustomOption>)]| { let r = Rates::new(); for (id, o) in list { r.own().set(id.0 as u8, o.pick()); } r };
    let impSettings = rates(&[
        (RoleId::Morphling, &o::morphlingSpawnRate), (RoleId::Camouflager, &o::camouflagerSpawnRate), (RoleId::Vampire, &o::vampireSpawnRate), (RoleId::Eraser, &o::eraserSpawnRate),
        (RoleId::Trickster, &o::tricksterSpawnRate), (RoleId::Cleaner, &o::cleanerSpawnRate), (RoleId::Warlock, &o::warlockSpawnRate), (RoleId::BountyHunter, &o::bountyHunterSpawnRate),
        (RoleId::Witch, &o::witchSpawnRate), (RoleId::Ninja, &o::ninjaSpawnRate), (RoleId::Bomber, &o::bomberSpawnRate), (RoleId::Yoyo, &o::yoyoSpawnRate),
    ]);
    let neutralSettings = rates(&[
        (RoleId::Jester, &o::jesterSpawnRate), (RoleId::Arsonist, &o::arsonistSpawnRate), (RoleId::Jackal, &o::jackalSpawnRate), (RoleId::Vulture, &o::vultureSpawnRate), (RoleId::Thief, &o::thiefSpawnRate),
        (if lucky(&o::lawyerIsProsecutorChance) { RoleId::Prosecutor } else { RoleId::Lawyer }, &o::lawyerSpawnRate),
    ]);
    let crewSettings = rates(&[
        (RoleId::Mayor, &o::mayorSpawnRate), (RoleId::Portalmaker, &o::portalmakerSpawnRate), (RoleId::Engineer, &o::engineerSpawnRate), (RoleId::Lighter, &o::lighterSpawnRate), (RoleId::Detective, &o::detectiveSpawnRate),
        (RoleId::TimeMaster, &o::timeMasterSpawnRate), (RoleId::Medic, &o::medicSpawnRate), (RoleId::Swapper, &o::swapperSpawnRate), (RoleId::Seer, &o::seerSpawnRate), (RoleId::Hacker, &o::hackerSpawnRate),
        (RoleId::Tracker, &o::trackerSpawnRate), (RoleId::Snitch, &o::snitchSpawnRate), (RoleId::Medium, &o::mediumSpawnRate), (RoleId::Trapper, &o::trapperSpawnRate),
    ]);
    // no use for a Spy beside a single impostor
    if impostors.len() > 1 { crewSettings.own().set(RoleId::Spy.0 as u8, o::spySpawnRate.pick()); }
    crewSettings.own().set(RoleId::SecurityGuard.0 as u8, o::securityGuardSpawnRate.pick());
    DataBody {
        maxCrewmateRoles: Var::new(crew.min(crewCount)), maxNeutralRoles: Var::new(crew.min(neutralCount)), maxImpostorRoles: Var::new((impostors.len() as i32).min(impCount)),
        crewmates: Var::holding(crewmates), impostors: Var::holding(impostors), impSettings: Var::holding(impSettings), neutralSettings: Var::holding(neutralSettings), crewSettings: Var::holding(crewSettings),
    }.make()
} }

/// One role from the lists to a player of the list. `max` counts down.
fn give(role: RoleId, to: &Var<List_PlayerControl>, max: &Var<i32>) { setRoleToRandomPlayer(role.0 as u8, to.get(), true); max.set(max.get() - 1); }
fn room(players: &Var<List_PlayerControl>, max: &Var<i32>) -> bool { players.get().len() > 0 && max.get() > 0 }

own_fn! { pub fn assignSpecialRoles = call Net::M_assignSpecialRoles; (data: Data) {
    let b = DataBody::of(&data);
    if b.impostors.get().len() >= 3 && b.maxImpostorRoles.get() >= 3 && lucky(&o::mafiaSpawnRate) {
        for r in [RoleId::Godfather, RoleId::Janitor, RoleId::Mafioso] { give(r, &b.impostors, &b.maxImpostorRoles); }
    }
} }
/// `d.Add(role, rate)`
fn enter(to: &Var<Rates>, role: RoleId, rate: i32) {
    let (to, role) = (to.get(), role.0 as u8);
    assert!(!to.own().has(&role), "An item with the same key has already been added. Key: {role}");
    to.own().set(role, rate);
}
own_fn! { pub fn selectFactionForFactionIndependentRoles = call Net::M_selectFactionForFactionIndependentRoles; (data: Data) {
    let b = DataBody::of(&data);
    /// Alone in the draw: when it always comes, or when nobody depends on it.
    fn alone(role: &Var<CustomOption>, other: &Var<CustomOption>) -> bool { other.pick() == 0 || other.pick() > 0 && role.pick() == 10 }
    if !isGuesserGamemode() {
        isEvilGuesser.set(lucky(&o::guesserIsImpGuesserRate));
        if alone(&o::guesserSpawnRate, &o::guesserSpawnBothRate) {
            if isEvilGuesser.get() { enter(&b.impSettings, RoleId::EvilGuesser, o::guesserSpawnRate.pick()); } else { enter(&b.crewSettings, RoleId::NiceGuesser, o::guesserSpawnRate.pick()); }
        }
    }
    if alone(&o::sheriffSpawnRate, &o::deputySpawnRate) { enter(&b.crewSettings, RoleId::Sheriff, o::sheriffSpawnRate.pick()); }
    let sum = |r: &Var<Rates>| r.get().to_vec().iter().map(|r| r.1).sum::<i32>();
    crewValues.set(sum(&b.crewSettings));
    impValues.set(sum(&b.impSettings));
} }

/// The two draws over all roles: `tickets` says how many tickets a rate gives, `last` that a role leaves with one of them.
/// Which pool is next, which ticket in it and who gets the role is left to chance each time.
fn draw(data: &Data, tickets: fn(i32) -> i32, ensured: bool) {
    let b = DataBody::of(data);
    let pool = |r: &Var<Rates>| -> Vec<u8> { r.get().to_vec().into_iter().flat_map(|(id, rate)| core::iter::repeat_n(id, tickets(rate) as usize)).collect() };
    let settings = [&b.crewSettings, &b.neutralSettings, &b.impSettings];
    let mut pools = settings.map(pool);
    let seats = [(&b.crewmates, &b.maxCrewmateRoles), (&b.crewmates, &b.maxNeutralRoles), (&b.impostors, &b.maxImpostorRoles)];
    loop {
        let open: Vec<usize> = (0..3).filter(|&i| room(seats[i].0, seats[i].1) && !pools[i].is_empty()).collect();
        if open.is_empty() { return; }
        let kind = open[random(open.len() as i32) as usize];
        let at = random(pools[kind].len() as i32) as usize;
        let role = pools[kind][at];
        give(RoleId(role as i32), seats[kind].0, seats[kind].1);
        if ensured { pools[kind].remove(at); } else { pools[kind].retain(|r| *r != role); }
        if let Some(blocked) = o::blockedRolePairings.get().own().get(&role) { for id in blocked.to_vec() {
            // a role that can not come beside this one: no chance later, and out of the draw even at 100%
            if ensured { for s in settings { let s = s.get(); if s.own().has(&id) { s.own().set(id, 0); } } }
            // only the pools that were open are cleaned here; a full one is never drawn from again
            for p in &mut pools { p.retain(|r| *r != id); }
        } }
        if ensured { match kind { 0 => crewValues.set(crewValues.get() - 10), 2 => impValues.set(impValues.get() - 10), _ => {} } }
    }
}
own_fn! { pub fn assignEnsuredRoles = call Net::M_assignEnsuredRoles; (data: Data) { draw(&data, |rate| (rate == 10) as i32, true) } }
own_fn! { pub fn assignChanceRoles = call Net::M_assignChanceRoles; (data: Data) { draw(&data, |rate| if rate > 0 && rate < 10 { rate } else { 0 }, false) } }

own_fn! { pub fn assignDependentRoles = call Net::M_assignDependentRoles; (data: Data) {
    let b = DataBody::of(&data);
    let guessers = !isGuesserGamemode();
    let guesserFlag = guessers && o::guesserSpawnBothRate.pick() > 0 && o::guesserSpawnRate.pick() > 0;
    let sheriffFlag = o::deputySpawnRate.pick() > 0 && o::sheriffSpawnRate.pick() > 0;
    if !guesserFlag && !sheriffFlag { return; }

    // The ticket system, played through: does the Sheriff or the Guesser come at all?
    let mut crew = b.maxCrewmateRoles.get().min(b.crewmates.get().len() as i32);
    let mut imp = b.maxImpostorRoles.get().min(b.impostors.get().len() as i32);
    let crewSteps = crew / b.crewSettings.get().len() as i32;
    let impSteps = imp / b.impSettings.get().len() as i32;
    let (mut isSheriff, mut isGuesser) = (!sheriffFlag, !guesserFlag);
    let evil = isEvilGuesser.get();
    while crew > 0 && (!isSheriff || !evil && !isGuesser) {
        if !isSheriff && random(crewValues.get()) < o::sheriffSpawnRate.pick() { isSheriff = true; }
        if !evil && !isGuesser && random(crewValues.get()) < o::guesserSpawnRate.pick() { isGuesser = true; }
        crew -= 1;
        crewValues.set(crewValues.get() - crewSteps);
    }
    while imp > 0 && evil && !isGuesser {
        if random(impValues.get()) < o::guesserSpawnRate.pick() { isGuesser = true; }
        imp -= 1;
        impValues.set(impValues.get() - impSteps);
    }

    // who won the lottery
    let crew = || room(&b.crewmates, &b.maxCrewmateRoles);
    let imps = || room(&b.impostors, &b.maxImpostorRoles);
    if isSheriff && !Sheriff::sheriff.get().alive() && crew() && sheriffFlag { give(RoleId::Sheriff, &b.crewmates, &b.maxCrewmateRoles); }
    if guesserFlag && isGuesser {
        if !evil && !Guesser::niceGuesser.get().alive() && crew() { give(RoleId::NiceGuesser, &b.crewmates, &b.maxCrewmateRoles); }
        else if evil && !Guesser::evilGuesser.get().alive() && imps() { give(RoleId::EvilGuesser, &b.impostors, &b.maxImpostorRoles); }
    }

    // and whom they bring: at 100% at once, otherwise by tickets
    if Sheriff::sheriff.get().alive() {
        if o::deputySpawnRate.pick() == 10 && crew() { give(RoleId::Deputy, &b.crewmates, &b.maxCrewmateRoles); }
        else if o::deputySpawnRate.pick() < 10 { enter(&b.crewSettings, RoleId::Deputy, o::deputySpawnRate.pick()); }
    }
    if !b.crewSettings.get().own().has(&(RoleId::Sheriff.0 as u8)) { enter(&b.crewSettings, RoleId::Sheriff, 0); }
    if guessers {
        let both = o::guesserSpawnBothRate.pick();
        if !evil && Guesser::niceGuesser.get().alive() {
            if both == 10 && imps() { give(RoleId::EvilGuesser, &b.impostors, &b.maxImpostorRoles); } else if both < 10 { enter(&b.impSettings, RoleId::EvilGuesser, both); }
        } else if evil && Guesser::evilGuesser.get().alive() {
            if both == 10 && crew() { give(RoleId::NiceGuesser, &b.crewmates, &b.maxCrewmateRoles); } else if both < 10 { enter(&b.crewSettings, RoleId::NiceGuesser, both); }
        }
    }
} }

own_fn! { pub fn assignRoleTargets = call Net::M_assignRoleTargets; (data: Data) {
    if !Lawyer::lawyer.get().alive() { return; }
    let possible: Vec<PlayerControl> = players().filter(|&p| {
        !p.Data().IsDead() && !p.Data().Disconnected() && p != Lovers::lover1.get() && p != Lovers::lover2.get()
            && if !Lawyer::isProsecutor.get() { impostor(&p) || p == Jackal::jackal.get() || Lawyer::targetCanBeJester.get() && p == Jester::jester.get() }
            else { p != Mini::mini.get() && !impostor(&p) && !Helpers::isNeutral(p) && p != Swapper::swapper.get() }
    }).collect();
    if possible.is_empty() {
        send(CustomRPC::LawyerPromotesToPursuer, |_| {});
        crate::rpc::lawyerPromotesToPursuer();
    } else {
        let id = possible[random(possible.len() as i32) as usize].PlayerId();
        send(CustomRPC::LawyerSetTarget, |w| w.Write_Byte(id));
        crate::rpc::lawyerSetTarget(id);
    }
} }

own_fn! { pub fn assignModifiers = call Net::M_assignModifiers; () {
    let max = o::modifiersCountMax.pick();
    let wanted = random_from(o::modifiersCountMin.pick().min(max), max + 1);
    let all = List_PlayerControl::made(players().filter(|p| !isGuesserGamemode() || o::guesserGamemodeHaveModifier.on() || !GuesserGM::isGuesser(p.PlayerId())));
    let mut count = wanted.min(all.len() as i32);
    if count == 0 { return; }
    const ALL: [RoleId; 11] = [RoleId::Tiebreaker, RoleId::Mini, RoleId::Bait, RoleId::Bloody, RoleId::AntiTeleport, RoleId::Sunglasses, RoleId::Vip, RoleId::Invert, RoleId::Chameleon, RoleId::Armored, RoleId::Shifter];

    if lucky(&o::modifierLover) {
        let evil = lucky(&o::modifierLoverImpLoverRate);
        let some = |f: &dyn Fn(&PlayerControl) -> bool| List_PlayerControl::made(all.to_vec().into_iter().filter(f));
        let imps = some(&impostor);
        let crew = some(&|p| !impostor(p) && *p != Lawyer::lawyer.get());
        let first = setModifierToRandomPlayer(RoleId::Lover.0 as u8, if evil { imps } else { crew.clone() }, 0);
        let second = setModifierToRandomPlayer(RoleId::Lover.0 as u8, crew, 1);
        without(&all, first);
        without(&all, second);
        count -= 1;
    }

    let (ensured, chances) = (List_RoleId::new(), List_RoleId::new());
    for m in ALL {
        let (list, n) = if getSelectionForRoleId(m, false) == 10 { (&ensured, getSelectionForRoleId(m, true) / 10) } else { (&chances, getSelectionForRoleId(m, true)) };
        for _ in 0..n { list.own().push(m); }
    }
    assignModifiersToPlayers(ensured.clone(), all.clone(), count);

    count -= ensured.len() as i32;
    if count <= 0 { return; }
    let lots = chances.own();
    let mut left = count.min(lots.len() as i32);
    let won = List_RoleId::new();
    while left > 0 && !lots.is_empty() {
        let m = lots.get(random(lots.len() as i32) as usize);
        won.own().push(m);
        for _ in 0..getSelectionForRoleId(m, false) { lots.remove(&m); }
        left -= 1;
    }
    assignModifiersToPlayers(won, all, count);
} }

own_fn! { pub fn assignGuesserGamemode = call Net::M_assignGuesserGamemode; () {
    let (imps, neutrals, crew) = (drawn(impostor), drawn(|p| Helpers::isNeutral(*p)), drawn(|p| !impostor(p) && !Helpers::isNeutral(*p)));
    assignGuesserGamemodeToPlayers(crew, round(o::guesserGamemodeCrewNumber.float()), false, false);
    assignGuesserGamemodeToPlayers(neutrals, round(o::guesserGamemodeNeutralNumber.float()), o::guesserForceJackalGuesser.on(), o::guesserForceThiefGuesser.on());
    assignGuesserGamemodeToPlayers(imps, round(o::guesserGamemodeImpNumber.float()), false, false);
} }
own_fn! { pub fn assignGuesserGamemodeToPlayers = call Net::M_assignGuesserGamemodeToPlayers; (playerList: List_PlayerControl, count: i32, forceJackal: bool, forceThief: bool) {
    let list = playerList.own();
    // The one who has to be a guesser. Not in the list (a Thief who became an impostor, say): chance decides, where the original ended with an error.
    let place = |p: PlayerControl| if p.alive() { list.to_vec().iter().position(|x| *x == p) } else { None };
    let mut forced = [forceJackal.then(|| Jackal::jackal.get()), forceThief.then(|| Thief::thief.get())].into_iter().flatten();
    for _ in 0..count {
        if list.is_empty() { return; }
        let any = random(list.len() as i32) as usize;
        let at = forced.next().and_then(place).unwrap_or(any);
        let id = list.get(at).PlayerId();
        list.remove_at(at);
        send(CustomRPC::SetGuesserGm, |w| w.Write_Byte(id));
        crate::rpc::setGuesserGm(id);
    }
} }

own_fn! { pub fn setRoleToRandomPlayer = call Net::M_setRoleToRandomPlayer; (roleId: u8, playerList: List_PlayerControl, removePlayer: bool) -> u8 {
    let list = playerList.own();
    let at = random(list.len() as i32) as usize;
    let id = list.get(at).PlayerId();
    if removePlayer { list.remove_at(at); }
    List_Tuple_u8_u8(playerRoleMap.get()).own().push(PlayerRoleBody::pair(id, roleId));
    send(CustomRPC::SetRole, |w| { w.Write_Byte(roleId); w.Write_Byte(id); });
    crate::rpc::setRole(roleId, id);
    id
} }
own_fn! { pub fn setModifierToRandomPlayer = call Net::M_setModifierToRandomPlayer; (modifierId: u8, playerList: List_PlayerControl, flag: u8) -> u8 {
    let list = playerList.own();
    if list.is_empty() { return u8::MAX; }
    let at = random(list.len() as i32) as usize;
    let id = list.get(at).PlayerId();
    list.remove_at(at);
    send(CustomRPC::SetModifier, |w| { w.Write_Byte(modifierId); w.Write_Byte(id); w.Write_Byte(flag); });
    crate::rpc::setModifier(modifierId, id, flag);
    id
} }
own_fn! { pub fn assignModifiersToPlayers = call Net::M_assignModifiersToPlayers; (modifiers: List_RoleId, playerList: List_PlayerControl, modifierCount: i32) {
    let mut left = shuffled(modifiers.to_vec());
    while modifierCount < left.len() as i32 { left.remove(random(left.len() as i32) as usize); }

    let crew = List_PlayerControl::made(playerList.to_vec().into_iter().filter(|p| !impostor(p) && !info::getRoleInfoForPlayer(*p, true).own().any(|r| RoleInfoBody::of(r).isNeutral.get())));
    if left.contains(&RoleId::Shifter) {
        let some = List_PlayerControl::made(crew.to_vec().into_iter().filter(|p| *p != Spy::spy.get()));
        let id = setModifierToRandomPlayer(RoleId::Shifter.0 as u8, some, 0);
        without(&crew, id);
        without(&playerList, id);
        left.retain(|m| *m != RoleId::Shifter);
    }
    for _ in 0..left.iter().filter(|m| **m == RoleId::Sunglasses).count() {
        let id = setModifierToRandomPlayer(RoleId::Sunglasses.0 as u8, crew.clone(), 0);
        without(&crew, id);
        without(&playerList, id);
    }
    left.retain(|m| *m != RoleId::Sunglasses);
    for m in left {
        if playerList.len() == 0 { break; }
        let id = setModifierToRandomPlayer(m.0 as u8, playerList.clone(), 0);
        without(&playerList, id);
    }
} }

own_fn! { pub fn getSelectionForRoleId = call Net::M_getSelectionForRoleId; (roleId: RoleId, multiplyQuantity: bool) -> i32 {
    // the chance, and how many of them there can be
    let (rate, quantity) = match roleId {
        RoleId::Lover => (&o::modifierLover, None),
        RoleId::Tiebreaker => (&o::modifierTieBreaker, None),
        RoleId::Mini => return if !EventUtility::isEnabled() { o::modifierMini.pick() } else if o::modifierMini.pick() == 0 && o::eventReallyNoMini.on() { 0 } else { 10 },
        RoleId::Bait => (&o::modifierBait, Some(&o::modifierBaitQuantity)),
        RoleId::Bloody => (&o::modifierBloody, Some(&o::modifierBloodyQuantity)),
        RoleId::AntiTeleport => (&o::modifierAntiTeleport, Some(&o::modifierAntiTeleportQuantity)),
        RoleId::Sunglasses => (&o::modifierSunglasses, Some(&o::modifierSunglassesQuantity)),
        RoleId::Vip => (&o::modifierVip, Some(&o::modifierVipQuantity)),
        RoleId::Invert => (&o::modifierInvert, Some(&o::modifierInvertQuantity)),
        RoleId::Chameleon => (&o::modifierChameleon, Some(&o::modifierChameleonQuantity)),
        RoleId::Armored => (&o::modifierArmored, None),
        RoleId::Shifter => (&o::modifierShifter, None),
        _ => return 0,
    };
    rate.pick() * quantity.filter(|_| multiplyQuantity).map_or(1, |q| q.count())
} }
