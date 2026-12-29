//! EndGamePatch.cs: when a round is over, who has won, and what the last screen says.
use tor_rules::prelude::*;
use tor::{AdditionalTempData_PlayerRoleInfo as Player, CheckEndCriteriaPatch as Check, OnGameEndPatch as Ends};
use d::AdditionalTempData::{additionalWinConditions, playerRoles, timer, winCondition};
use d::OnGameEndPatch::gameOverReason;
use il2::own_class;
use CustomGameOverReason as Why;

own_class! { pub struct EntryBody: Player = "TheOtherRoles.Patches.AdditionalTempData+PlayerRoleInfo" {
    PlayerName: Str = Str::NULL, Roles: List_RoleInfo = List_RoleInfo::NULL, RoleNames: Str = Str::NULL,
    TasksCompleted: i32 = 0, TasksTotal: i32 = 0, IsGuesser: bool = false, Kills: Option<i32> = None, IsAlive: bool = false,
} }
own_fn! { pub fn new_entry = new "TheOtherRoles.Patches.AdditionalTempData+PlayerRoleInfo|"; () -> Player { EntryBody::default().make() } }
own_fn! { pub fn clear = call tor::AdditionalTempData::M_clear; () {
    playerRoles.get().clear();
    additionalWinConditions.get().clear();
    winCondition.set(WinCondition::Default);
    timer.set(0.0);
} }
/// The own reasons of the mod, as the game counts them on.
fn reason(r: Why) -> GameOverReason { GameOverReason(r.0) }

// ---------------------------------------------------------------------------------------------- the winners

patch! { GAME_ENDS = AmongUsClient::M_OnGameEnd, (this: AmongUsClient, result: EndGameResult); prefix { Prefix(this, result); Run } postfix { Postfix(this, result); } }
own_fn! { pub fn Prefix = call Ends::M_Prefix; (client: AmongUsClient, result: EndGameResult) {
    gameOverReason.set(result.GameOverReason());
    if result.GameOverReason().0 >= 10 { result.set_GameOverReason(GameOverReason::ImpostorByKill); }
    Helpers::toggleZoom(true);
} }
own_fn! { pub fn Postfix = call Ends::M_Postfix; (client: AmongUsClient, result: EndGameResult) {
    clear();
    for p in players() { playerRoles.get().own().push(entry(p)); }

    // who only wins alone is taken out, and comes back below
    let single = [Jester::jester.get(), Sidekick::sidekick.get(), Jackal::jackal.get(), Arsonist::arsonist.get(), Vulture::vulture.get(), Lawyer::lawyer.get(), Pursuer::pursuer.get(), Thief::thief.get()];
    let former = Jackal::formerJackals.get().to_vec();
    let name = |p: PlayerControl| p.Data().PlayerName().to_string();
    let losers: Vec<String> = single.into_iter().filter(|p| p.alive()).chain(former.iter().copied()).map(name).collect();
    let mut won: Vec<CachedPlayerData> = EndGameResult::CachedWinners().iter().filter(|w| !losers.contains(&w.PlayerName().to_string())).collect();

    let why = gameOverReason.get();
    let alone = |p: PlayerControl, r: Why| p.alive() && why == reason(r);
    let (jesterWin, arsonistWin, miniLose, vultureWin) = (alone(Jester::jester.get(), Why::JesterWin), alone(Arsonist::arsonist.get(), Why::ArsonistWin), alone(Mini::mini.get(), Why::MiniLose), alone(Vulture::vulture.get(), Why::VultureWin));
    // The Lovers win among the last 3 players, or with the crew when neither of them is a killer
    let loversWin = Lovers::existingAndAlive() && (why == reason(Why::LoversWin) || GameManager::Instance().DidHumansWin(why) && !Lovers::existingWithKiller());
    let lives = |p: PlayerControl| p.alive() && !p.Data().IsDead();
    let teamJackalWin = why == reason(Why::TeamJackalWin) && (lives(Jackal::jackal.get()) || lives(Sidekick::sidekick.get()));

    let win = |p: PlayerControl| CachedPlayerData::new(p.Data());
    let as_neutral = |p: PlayerControl| { let w = win(p); w.set_IsImpostor(false); w };
    if miniLose {
        // it shows the Mini, and defeat to everybody
        let w = win(Mini::mini.get());
        w.set_IsYou(false);
        won = vec![w];
        winCondition.set(WinCondition::MiniLose);
    } else if let Some((p, c)) = [(jesterWin, &Jester::jester, WinCondition::JesterWin), (arsonistWin, &Arsonist::arsonist, WinCondition::ArsonistWin), (vultureWin, &Vulture::vulture, WinCondition::VultureWin),
        (alone(Lawyer::lawyer.get(), Why::ProsecutorWin), &Lawyer::lawyer, WinCondition::ProsecutorWin)].into_iter().find(|w| w.0).map(|w| (w.1.get(), w.2)) {
        won = vec![win(p)];
        winCondition.set(c);
    } else if loversWin {
        let (a, b) = (Lovers::lover1.get(), Lovers::lover2.get());
        if !Lovers::existingWithKiller() {
            winCondition.set(WinCondition::LoversTeamWin);
            won = players().filter(|&p| p == a || p == b || p == Pursuer::pursuer.get() && !p.Data().IsDead()
                || ![Jester::jester.get(), Jackal::jackal.get(), Sidekick::sidekick.get(), Arsonist::arsonist.get(), Vulture::vulture.get()].contains(&p) && !former.contains(&p) && !p.Data().Role().IsImpostor()).map(win).collect();
        } else {
            winCondition.set(WinCondition::LoversSoloWin);
            won = vec![win(a), win(b)];
        }
    } else if teamJackalWin {
        winCondition.set(WinCondition::JackalWin);
        won = [Jackal::jackal.get(), Sidekick::sidekick.get()].into_iter().filter(|p| p.alive()).chain(former).map(as_neutral).collect();
    }

    let among = |won: &[CachedPlayerData], p: PlayerControl| { let n = name(p); won.iter().any(|w| w.PlayerName().to_string() == n) };
    // The Lawyer wins with the client
    let (lawyer, client, pursuer) = (Lawyer::lawyer.get(), Lawyer::target.get(), Pursuer::pursuer.get());
    if lawyer.alive() && client.alive() && (!client.Data().IsDead() || client == Jester::jester.get()) && !Pursuer::notAckedExiled.get() && !Lawyer::isProsecutor.get() && among(&won, client) {
        if !among(&won, lawyer) { won.push(win(lawyer)); }
        additionalWinConditions.get().add(&WinCondition::AdditionalLawyerBonusWin);
    }
    // The Pursuer wins with everybody but the evil and the single ones
    if lives(pursuer) && !Pursuer::notAckedExiled.get() && !(jesterWin || arsonistWin || miniLose || vultureWin || teamJackalWin) && !won.iter().any(|w| w.IsImpostor()) {
        if !among(&won, pursuer) { won.push(win(pursuer)); }
        additionalWinConditions.get().add(&WinCondition::AdditionalAlivePursuerWin);
    }
    let list = EndGameResult::CachedWinners().another();
    for w in won { list.add(w); }
    EndGameResult::set_CachedWinners(list);

    // only the hunting modes show how long it took
    for (on, start) in [(&d::HideNSeek::isHideNSeekGM, &d::HideNSeek::startTime), (&d::PropHunt::isPropHuntGM, &d::PropHunt::startTime)] { if on.get() { timer.set(ms_between(&utc_now(), &start.get()) / 1000.0); break; } }
    if d::TORMapOptions::gameMode.get() == CustomGamemodes::HideNSeek { ShipStatusPatch::resetVanillaSettings(); }
    crate::rpc::resetVariables();
    EventUtility::gameEndsUpdate();
} }
/// One line of the summary.
fn entry(p: PlayerControl) -> Player {
    let id = p.PlayerId();
    let (done, all) = history::tasks(p.Data());
    let kills = d::GameHistory::deadPlayers.get().to_vec().iter().filter(|x| { let k = DeadPlayerBody::of(x).killerIfExisting.get(); k.alive() && k.PlayerId() == id }).count() as i32;
    let killer = || p.Data().Role().IsImpostor() || info::main_role(p).is_some_and(|r| matches!(RoleInfoBody::of(&r).roleId.get(), RoleId::Sheriff | RoleId::Jackal | RoleId::Sidekick | RoleId::Thief));
    let e = EntryBody::default();
    e.PlayerName.set(p.Data().PlayerName());
    e.Roles.set(info::getRoleInfoForPlayer(p, true));
    e.RoleNames.set(info::GetRolesString(p, true, true, false));
    e.TasksCompleted.set(done);
    e.TasksTotal.set(all);
    e.IsGuesser.set(d::HandleGuesser::isGuesserGm.get() && HandleGuesser::isGuesser(id));
    e.Kills.set((kills > 0 || killer()).then_some(kills));
    e.IsAlive.set(!p.Data().IsDead());
    e.make()
}

// ---------------------------------------------------------------------------------------------- the last screen

patch! { SCREEN = EndGameManager::M_SetEverythingUp, (this: EndGameManager); postfix { set_up(this); } }
own_fn! { pub fn set_up = call tor::EndGameManagerSetUpPatch::M_Postfix; (screen: EndGameManager) {
    // the figures again, with name and roles
    for p in screen.transform().all_in_children::<PoolablePlayer>(false).iter() { destroy(p.gameObject()); }
    let mut won: Vec<CachedPlayerData> = EndGameResult::CachedWinners().iter().collect();
    won.sort_by_key(|w| !w.IsYou());
    let entries = playerRoles.get().to_vec();
    for (i, w) in won.iter().enumerate() {
        let (side, row) = (if i % 2 == 0 { -1.0 } else { 1.0 }, ((i + 1) / 2) as i32);
        let far = row as f32 / 8.0;
        let p = instantiate(screen.PlayerPrefab(), screen.transform());
        let mix = |to: f32| 1.0 + (to - 1.0) * far.clamp(0.0, 1.0);
        let at = Vector3::new(side * row as f32 * mix(0.75), FloatRange::SpreadToEdges_Single_Single_Int32_Int32(-1.125, 0.0, row, 8), if i == 0 { -8.0 } else { -1.0 } + row as f32 * 0.01);
        p.transform().set_localPosition(Vector3::new(at.x * 0.9, at.y * 0.9, at.z * 0.9));
        let size = mix(0.65) * 0.9;
        p.transform().set_localScale(Vector3::new(size, size, 1.0));
        if w.IsDead() { p.SetBodyAsGhost(); p.SetDeadFlipX(i % 2 == 0); } else { p.SetFlipX(i % 2 == 0); }
        p.UpdateFromPlayerOutfit(w.Outfit(), PlayerMaterial_MaskType::None, w.IsDead(), true, Delegate::NULL, false);
        let text = p.cosmetics().nameText();
        text.set_color(WHITE);
        text.transform().set_localScale(Vector3::new(1.0 / size, 1.0 / size, 1.0));
        let at = text.transform().localPosition();
        text.transform().set_localPosition(Vector3::new(at.x, at.y, -15.0));
        let name = w.PlayerName().to_string();
        let mut shown = name.clone();
        for e in entries.iter().map(EntryBody::of).filter(|e| e.PlayerName.get().to_string() == name) {
            let roles: Vec<String> = e.Roles.get().to_vec().iter().map(|r| { let r = RoleInfoBody::of(r); cs(r.color.get(), r.name.get()) }).collect();
            shown += &format!("\n{}", roles.join("\n"));
        }
        text.set_text(&shown);
    }

    let title = screen.WinText();
    let bonus = instantiate_free(title.gameObject());
    let at = title.transform().position();
    bonus.transform().set_position(Vector3::new(at.x, at.y - 0.5, at.z));
    bonus.transform().set_localScale(Vector3::new(0.7, 0.7, 1.0));
    let text = bonus.get::<TMP_Text>();
    let red = Color::new(1.0, 0.0, 0.0, 1.0);
    let said = match winCondition.get() {
        WinCondition::JesterWin => Some(("Jester Wins", Jester::color.get())),
        WinCondition::ArsonistWin => Some(("Arsonist Wins", Arsonist::color.get())),
        WinCondition::VultureWin => Some(("Vulture Wins", Vulture::color.get())),
        WinCondition::ProsecutorWin => Some(("Prosecutor Wins", Lawyer::color.get())),
        WinCondition::LoversTeamWin => Some(("Lovers And Crewmates Win", Lovers::color.get())),
        WinCondition::LoversSoloWin => Some(("Lovers Win", Lovers::color.get())),
        WinCondition::JackalWin => Some(("Team Jackal Wins", Jackal::color.get())),
        WinCondition::MiniLose => Some(("Mini died", Mini::color.get())),
        WinCondition::Default => match gameOverReason.get() {
            GameOverReason::ImpostorDisconnect => Some(("Last Crewmate Disconnected", red)),
            GameOverReason::ImpostorByKill => Some(("Impostors Win - By Kill", red)),
            GameOverReason::ImpostorBySabotage => Some(("Impostors Win - By Sabotage", red)),
            GameOverReason::ImpostorByVote => Some(("Impostors Win - By Vote, Guess or DC", red)),
            GameOverReason::HumansByTask => Some(("Crew Wins - Taskwin", WHITE)),
            GameOverReason::HumansDisconnect | GameOverReason::HumansByVote => Some(("Crew Wins - No Evil Killers Left", WHITE)),
            _ => None,
        },
        _ => None,
    };
    let mut line = String::new();
    if let Some((what, color)) = said {
        line += what;
        text.set_color(color);
        if matches!(winCondition.get(), WinCondition::LoversTeamWin | WinCondition::LoversSoloWin) { screen.BackgroundBar().material().SetColor("_Color", color); }
    }
    for c in additionalWinConditions.get().to_vec() {
        match c {
            WinCondition::AdditionalLawyerBonusWin => line += &format!("\n{}", cs(Lawyer::color.get(), "The Lawyer wins with the client")),
            WinCondition::AdditionalAlivePursuerWin => line += &format!("\n{}", cs(Pursuer::color.get(), "The Pursuer survived")),
            _ => {}
        }
    }
    text.set_text(&line);

    let hunt = d::HideNSeek::isHideNSeekGM.get() || d::PropHunt::isPropHuntGM.get();
    if d::TORMapOptions::showRoleSummary.get() || hunt {
        let camera = Camera::main();
        let corner = camera.ViewportToWorldPoint(Vector3::new(0.0, 1.0, camera.nearClipPlane()));
        let summary = instantiate_free(title.gameObject());
        summary.transform().set_position(Vector3::new(screen.Navigation().ExitButton().transform().position().x + 0.1, corner.y - 0.1, -214.0));
        summary.transform().set_localScale(Vector3::new(1.0, 1.0, 1.0));
        let mut lines = String::new();
        if hunt { let t = timer.get() as i32; lines += &format!("<color=#FAD934FF>Time: {:02}:{:02}</color> \n\r\n", t / 60, t % 60); }
        lines += "Players and roles at the end of the game:\r\n";
        for e in entries.iter().map(EntryBody::of) {
            let tasks = if e.TasksTotal.get() > 0 { format!(" - <color=#FAD934FF>({}/{})</color>", e.TasksCompleted.get(), e.TasksTotal.get()) } else { String::new() };
            let kills = e.Kills.get().map_or(String::new(), |k| format!(" - <color=#FF0000FF>(Kills: {k})</color>"));
            lines += &format!("{} - {}{tasks}{kills}\r\n", cs(if e.IsAlive.get() { WHITE } else { Color::new(0.7, 0.7, 0.7, 1.0) }, e.PlayerName.get()), e.RoleNames.get());
        }
        let mesh = summary.get::<TMP_Text>();
        mesh.set_alignment(TextAlignmentOptions::TopLeft);
        mesh.set_color(WHITE);
        mesh.set_fontSizeMin(1.5);
        mesh.set_fontSizeMax(1.5);
        mesh.set_fontSize(1.5);
        mesh.gameObject().get::<RectTransform>().set_anchoredPosition(Vector2::new(corner.x + 3.5, corner.y - 0.1));
        mesh.set_text(&lines);
        d::Helpers::previousEndGameSummary.set(Str::new(&format!("<size=110%>{lines}</size>")));
    }
    clear();
} }

// ---------------------------------------------------------------------------------------------- is it over

own_class! { pub struct StatisticsBody: PlayerStatistics = "TheOtherRoles.Patches.PlayerStatistics" {
    TeamImpostorsAlive: i32 = 0, TeamJackalAlive: i32 = 0, TeamLoversAlive: i32 = 0, TotalAlive: i32 = 0, TeamImpostorHasAliveLover: bool = false, TeamJackalHasAliveLover: bool = false,
} }
own_fn! { pub fn statistics = new "TheOtherRoles.Patches.PlayerStatistics|ShipStatus"; (ship: ShipStatus) -> PlayerStatistics {
    let id = |p: &Var<PlayerControl>| p.get().live().map(|p| p.PlayerId());
    let (a, b, jackal, sidekick) = (id(&Lovers::lover1), id(&Lovers::lover2), id(&Jackal::jackal), id(&Sidekick::sidekick));
    let (mut impostors, mut jackals, mut lovers, mut all, mut with_impostor, mut with_jackal) = (0, 0, 0, 0, false, false);
    for p in GameData::Instance().AllPlayers().iter().filter(|p| !p.Disconnected() && !p.IsDead()) {
        let id = Some(p.PlayerId());
        let lover = a == id || b == id;
        all += 1;
        lovers += lover as i32;
        if p.Role().IsImpostor() { impostors += 1; with_impostor |= lover; }
        for _ in [jackal, sidekick].into_iter().filter(|x| *x == id) { jackals += 1; with_jackal |= lover; }
    }
    let s = StatisticsBody::default();
    s.TeamImpostorsAlive.set(impostors);
    s.TeamJackalAlive.set(jackals);
    s.TeamLoversAlive.set(lovers);
    s.TotalAlive.set(all);
    s.TeamImpostorHasAliveLover.set(with_impostor);
    s.TeamJackalHasAliveLover.set(with_jackal);
    s.make()
} }

patch! { CRITERIA = LogicGameFlowNormal::M_CheckEndCriteria, (this: LogicGameFlowNormal); prefix { if over() { Skip } else { Run } } }
/// False: the game decides itself, in the tutorial.
fn over() -> bool {
    if !GameData::Instance().alive() { return true; }
    if TutorialManager::InstanceExists() { return false; }
    let ship = d::MapUtilities::CachedShipStatus.get();
    if mini_lose(ship) || jester_win(ship) || arsonist_win(ship) || vulture_win(ship) || sabotage_win(ship) || task_win(ship) || prosecutor_win(ship) { return true; }
    let s = statistics(ship);
    let _ = lover_win(ship, s.clone()) || jackal_win(ship, s.clone()) || impostor_win(ship, s.clone()) || crewmate_win(ship, s);
    true
}
fn end(if_so: bool, why: GameOverReason) -> bool { if if_so { GameManager::Instance().RpcEndGame(why, false); } if_so }
own_fn! { pub fn mini_lose = call Check::M_CheckAndEndGameForMiniLose; (ship: ShipStatus) -> bool { end(Mini::triggerMiniLose.get(), reason(Why::MiniLose)) } }
own_fn! { pub fn jester_win = call Check::M_CheckAndEndGameForJesterWin; (ship: ShipStatus) -> bool { end(Jester::triggerJesterWin.get(), reason(Why::JesterWin)) } }
own_fn! { pub fn arsonist_win = call Check::M_CheckAndEndGameForArsonistWin; (ship: ShipStatus) -> bool { end(Arsonist::triggerArsonistWin.get(), reason(Why::ArsonistWin)) } }
own_fn! { pub fn vulture_win = call Check::M_CheckAndEndGameForVultureWin; (ship: ShipStatus) -> bool { end(Vulture::triggerVultureWin.get(), reason(Why::VultureWin)) } }
own_fn! { pub fn prosecutor_win = call Check::M_CheckAndEndGameForProsecutorWin; (ship: ShipStatus) -> bool { end(Lawyer::triggerProsecutorWin.get(), reason(Why::ProsecutorWin)) } }
own_fn! { pub fn sabotage_win = call Check::M_CheckAndEndGameForSabotageWin; (ship: ShipStatus) -> bool {
    let air = MapUtilities::system::<LifeSuppSystemType>(SystemTypes::LifeSupp);
    if !air.is_null() && air.Countdown() < 0.0 {
        sabotaged(ship);
        air.set_Countdown(10000.0);
        return true;
    }
    let mut core = MapUtilities::system::<ICriticalSabotage>(SystemTypes::Reactor);
    if core.is_null() { core = MapUtilities::system::<ICriticalSabotage>(SystemTypes::Laboratory); }
    if core.is_null() || core.Countdown() >= 0.0 { return false; }
    sabotaged(ship);
    core.ClearSabotage();
    true
} }
own_fn! { pub fn sabotaged = call Check::M_EndGameForSabotage; (ship: ShipStatus) { end(true, GameOverReason::ImpostorBySabotage); } }
own_fn! { pub fn task_win = call Check::M_CheckAndEndGameForTaskWin; (ship: ShipStatus) -> bool {
    if d::HideNSeek::isHideNSeekGM.get() && !d::HideNSeek::taskWinPossible.get() || d::PropHunt::isPropHuntGM.get() { return false; }
    let (all, done) = (GameData::Instance().TotalTasks(), GameData::Instance().CompletedTasks());
    end(all > 0 && all <= done, GameOverReason::HumansByTask)
} }
own_fn! { pub fn lover_win = call Check::M_CheckAndEndGameForLoverWin; (ship: ShipStatus, statistics: PlayerStatistics) -> bool {
    let s = StatisticsBody::of(&statistics);
    end(s.TeamLoversAlive.get() == 2 && s.TotalAlive.get() <= 3, reason(Why::LoversWin))
} }
own_fn! { pub fn jackal_win = call Check::M_CheckAndEndGameForJackalWin; (ship: ShipStatus, statistics: PlayerStatistics) -> bool {
    let s = StatisticsBody::of(&statistics);
    end(s.TeamJackalAlive.get() >= s.TotalAlive.get() - s.TeamJackalAlive.get() && s.TeamImpostorsAlive.get() == 0 && !(s.TeamJackalHasAliveLover.get() && s.TeamLoversAlive.get() == 2), reason(Why::TeamJackalWin))
} }
own_fn! { pub fn impostor_win = call Check::M_CheckAndEndGameForImpostorWin; (ship: ShipStatus, statistics: PlayerStatistics) -> bool {
    let s = StatisticsBody::of(&statistics);
    let others = s.TotalAlive.get() - s.TeamImpostorsAlive.get();
    if (d::HideNSeek::isHideNSeekGM.get() || d::PropHunt::isPropHuntGM.get()) && others != 0 { return false; }
    end(s.TeamImpostorsAlive.get() >= others && s.TeamJackalAlive.get() == 0 && !(s.TeamImpostorHasAliveLover.get() && s.TeamLoversAlive.get() == 2),
        if GameData::LastDeathReason() == DeathReason::Kill { GameOverReason::ImpostorByKill } else { GameOverReason::ImpostorByVote })
} }
own_fn! { pub fn crewmate_win = call Check::M_CheckAndEndGameForCrewmateWin; (ship: ShipStatus, statistics: PlayerStatistics) -> bool {
    let s = StatisticsBody::of(&statistics);
    let hidden = d::HideNSeek::isHideNSeekGM.get() && d::HideNSeek::timer.get() <= 0.0 && !d::HideNSeek::isWaitingTimer.get();
    let not_found = d::PropHunt::isPropHuntGM.get() && d::PropHunt::timer.get() <= 0.0 && d::PropHunt::timerRunning.get();
    end(hidden || not_found || s.TeamImpostorsAlive.get() == 0 && s.TeamJackalAlive.get() == 0, GameOverReason::HumansByVote)
} }
