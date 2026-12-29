//! RoleInfo.cs: name, colour and lines of every role, who has which, and how it is written over a player.
use crate::prelude::*;
use d::RoleInfo as r;
pub use tor::RoleInfo as Net;

own_fn! { pub fn new = new "TheOtherRoles.RoleInfo|string,UnityEngine.Color,string,string,TheOtherRoles.RoleId,bool,bool"; (name: Str, color: Color, introDescription: Str, shortDescription: Str, roleId: RoleId, isNeutral: bool, isModifier: bool) -> RoleInfo {
    let b = RoleInfoBody::default();
    b.name.set(name);
    b.color.set(color);
    b.introDescription.set(introDescription);
    b.shortDescription.set(shortDescription);
    b.roleId.set(roleId);
    b.isNeutral.set(isNeutral);
    b.isModifier.set(isModifier);
    let i = b.make();
    let all = r::roleInfoById.get();
    if !all.has(&roleId) { all.set(&roleId, &i); }
    i
} }
fn made(name: &str, color: Color, intro: &str, short: &str, id: RoleId, neutral: bool, modifier: bool) -> RoleInfo { new(Str::new(name), color, Str::new(intro), Str::new(short), id, neutral, modifier) }
// `isImpostor`
own_fn! { pub fn isImpostor = call Net::M_isImpostor; (this: RoleInfo) -> bool { let b = RoleInfoBody::of(&this); b.color.get() == Palette::ImpostorRed() && b.roleId.get() != RoleId::Spy } }

/// The static constructor.
pub fn start() {
    r::roleInfoById.set(new_dict());
    r::jester.set(made("Jester", d::Jester::color.get(), "Get voted out", "Get voted out", RoleId::Jester, true, false));
    r::mayor.set(made("Mayor", d::Mayor::color.get(), "Your vote counts twice", "Your vote counts twice", RoleId::Mayor, false, false));
    r::portalmaker.set(made("Portalmaker", d::Portalmaker::color.get(), "You can create portals", "You can create portals", RoleId::Portalmaker, false, false));
    r::engineer.set(made("Engineer", d::Engineer::color.get(), "Maintain important systems on the ship", "Repair the ship", RoleId::Engineer, false, false));
    r::sheriff.set(made("Sheriff", d::Sheriff::color.get(), "Shoot the <color=#FF1919FF>Impostors</color>", "Shoot the Impostors", RoleId::Sheriff, false, false));
    r::deputy.set(made("Deputy", d::Sheriff::color.get(), "Handcuff the <color=#FF1919FF>Impostors</color>", "Handcuff the Impostors", RoleId::Deputy, false, false));
    r::lighter.set(made("Lighter", d::Lighter::color.get(), "Your light never goes out", "Your light never goes out", RoleId::Lighter, false, false));
    r::godfather.set(made("Godfather", d::Godfather::color.get(), "Kill all Crewmates", "Kill all Crewmates", RoleId::Godfather, false, false));
    r::mafioso.set(made("Mafioso", d::Mafioso::color.get(), "Work with the <color=#FF1919FF>Mafia</color> to kill the Crewmates", "Kill all Crewmates", RoleId::Mafioso, false, false));
    r::janitor.set(made("Janitor", d::Janitor::color.get(), "Work with the <color=#FF1919FF>Mafia</color> by hiding dead bodies", "Hide dead bodies", RoleId::Janitor, false, false));
    r::morphling.set(made("Morphling", d::Morphling::color.get(), "Change your look to not get caught", "Change your look", RoleId::Morphling, false, false));
    r::camouflager.set(made("Camouflager", d::Camouflager::color.get(), "Camouflage and kill the Crewmates", "Hide among others", RoleId::Camouflager, false, false));
    r::vampire.set(made("Vampire", d::Vampire::color.get(), "Kill the Crewmates with your bites", "Bite your enemies", RoleId::Vampire, false, false));
    r::eraser.set(made("Eraser", d::Eraser::color.get(), "Kill the Crewmates and erase their roles", "Erase the roles of your enemies", RoleId::Eraser, false, false));
    r::trickster.set(made("Trickster", d::Trickster::color.get(), "Use your jack-in-the-boxes to surprise others", "Surprise your enemies", RoleId::Trickster, false, false));
    r::cleaner.set(made("Cleaner", d::Cleaner::color.get(), "Kill everyone and leave no traces", "Clean up dead bodies", RoleId::Cleaner, false, false));
    r::warlock.set(made("Warlock", d::Warlock::color.get(), "Curse other players and kill everyone", "Curse and kill everyone", RoleId::Warlock, false, false));
    r::bountyHunter.set(made("Bounty Hunter", d::BountyHunter::color.get(), "Hunt your bounty down", "Hunt your bounty down", RoleId::BountyHunter, false, false));
    r::detective.set(made("Detective", d::Detective::color.get(), "Find the <color=#FF1919FF>Impostors</color> by examining footprints", "Examine footprints", RoleId::Detective, false, false));
    r::timeMaster.set(made("Time Master", d::TimeMaster::color.get(), "Save yourself with your time shield", "Use your time shield", RoleId::TimeMaster, false, false));
    r::medic.set(made("Medic", d::Medic::color.get(), "Protect someone with your shield", "Protect other players", RoleId::Medic, false, false));
    r::swapper.set(made("Swapper", d::Swapper::color.get(), "Swap votes to exile the <color=#FF1919FF>Impostors</color>", "Swap votes", RoleId::Swapper, false, false));
    r::seer.set(made("Seer", d::Seer::color.get(), "You will see players die", "You will see players die", RoleId::Seer, false, false));
    r::hacker.set(made("Hacker", d::Hacker::color.get(), "Hack systems to find the <color=#FF1919FF>Impostors</color>", "Hack to find the Impostors", RoleId::Hacker, false, false));
    r::tracker.set(made("Tracker", d::Tracker::color.get(), "Track the <color=#FF1919FF>Impostors</color> down", "Track the Impostors down", RoleId::Tracker, false, false));
    r::snitch.set(made("Snitch", d::Snitch::color.get(), "Finish your tasks to find the <color=#FF1919FF>Impostors</color>", "Finish your tasks", RoleId::Snitch, false, false));
    r::jackal.set(made("Jackal", d::Jackal::color.get(), "Kill all Crewmates and <color=#FF1919FF>Impostors</color> to win", "Kill everyone", RoleId::Jackal, true, false));
    r::sidekick.set(made("Sidekick", d::Sidekick::color.get(), "Help your Jackal to kill everyone", "Help your Jackal to kill everyone", RoleId::Sidekick, true, false));
    r::spy.set(made("Spy", d::Spy::color.get(), "Confuse the <color=#FF1919FF>Impostors</color>", "Confuse the Impostors", RoleId::Spy, false, false));
    r::securityGuard.set(made("Security Guard", d::SecurityGuard::color.get(), "Seal vents and place cameras", "Seal vents and place cameras", RoleId::SecurityGuard, false, false));
    r::arsonist.set(made("Arsonist", d::Arsonist::color.get(), "Let them burn", "Let them burn", RoleId::Arsonist, true, false));
    r::goodGuesser.set(made("Nice Guesser", d::Guesser::color.get(), "Guess and shoot", "Guess and shoot", RoleId::NiceGuesser, false, false));
    r::badGuesser.set(made("Evil Guesser", Palette::ImpostorRed(), "Guess and shoot", "Guess and shoot", RoleId::EvilGuesser, false, false));
    r::vulture.set(made("Vulture", d::Vulture::color.get(), "Eat corpses to win", "Eat dead bodies", RoleId::Vulture, true, false));
    r::medium.set(made("Medium", d::Medium::color.get(), "Question the souls of the dead to gain information", "Question the souls", RoleId::Medium, false, false));
    r::trapper.set(made("Trapper", d::Trapper::color.get(), "Place traps to find the Impostors", "Place traps", RoleId::Trapper, false, false));
    r::lawyer.set(made("Lawyer", d::Lawyer::color.get(), "Defend your client", "Defend your client", RoleId::Lawyer, true, false));
    r::prosecutor.set(made("Prosecutor", d::Lawyer::color.get(), "Vote out your target", "Vote out your target", RoleId::Prosecutor, true, false));
    r::pursuer.set(made("Pursuer", d::Pursuer::color.get(), "Blank the Impostors", "Blank the Impostors", RoleId::Pursuer, false, false));
    r::impostor.set(made("Impostor", Palette::ImpostorRed(), &cs(Palette::ImpostorRed(), "Sabotage and kill everyone"), "Sabotage and kill everyone", RoleId::Impostor, false, false));
    r::crewmate.set(made("Crewmate", WHITE, "Find the Impostors", "Find the Impostors", RoleId::Crewmate, false, false));
    r::witch.set(made("Witch", d::Witch::color.get(), "Cast a spell upon your foes", "Cast a spell upon your foes", RoleId::Witch, false, false));
    r::ninja.set(made("Ninja", d::Ninja::color.get(), "Surprise and assassinate your foes", "Surprise and assassinate your foes", RoleId::Ninja, false, false));
    r::thief.set(made("Thief", d::Thief::color.get(), "Steal a killers role by killing them", "Steal a killers role", RoleId::Thief, true, false));
    r::bomber.set(made("Bomber", d::Bomber::color.get(), "Bomb all Crewmates", "Bomb all Crewmates", RoleId::Bomber, false, false));
    r::yoyo.set(made("Yo-Yo", d::Yoyo::color.get(), "Blink to a marked location and Back", "Blink to a location", RoleId::Yoyo, false, false));
    r::hunter.set(made("Hunter", Palette::ImpostorRed(), &cs(Palette::ImpostorRed(), "Seek and kill everyone"), "Seek and kill everyone", RoleId::Impostor, false, false));
    r::hunted.set(made("Hunted", WHITE, "Hide", "Hide", RoleId::Crewmate, false, false));
    r::prop.set(made("Prop", WHITE, "Disguise As An Object and Survive", "Disguise As An Object", RoleId::Crewmate, false, false));
    r::bloody.set(made("Bloody", YELLOW, "Your killer leaves a bloody trail", "Your killer leaves a bloody trail", RoleId::Bloody, false, true));
    r::antiTeleport.set(made("Anti tp", YELLOW, "You will not get teleported", "You will not get teleported", RoleId::AntiTeleport, false, true));
    r::tiebreaker.set(made("Tiebreaker", YELLOW, "Your vote breaks the tie", "Break the tie", RoleId::Tiebreaker, false, true));
    r::bait.set(made("Bait", YELLOW, "Bait your enemies", "Bait your enemies", RoleId::Bait, false, true));
    r::sunglasses.set(made("Sunglasses", YELLOW, "You got the sunglasses", "Your vision is reduced", RoleId::Sunglasses, false, true));
    r::lover.set(made("Lover", d::Lovers::color.get(), "You are in love", "You are in love", RoleId::Lover, false, true));
    r::mini.set(made("Mini", YELLOW, "No one will harm you until you grow up", "No one will harm you", RoleId::Mini, false, true));
    r::vip.set(made("VIP", YELLOW, "You are the VIP", "Everyone is notified when you die", RoleId::Vip, false, true));
    r::invert.set(made("Invert", YELLOW, "Your movement is inverted", "Your movement is inverted", RoleId::Invert, false, true));
    r::chameleon.set(made("Chameleon", YELLOW, "You're hard to see when not moving", "You're hard to see when not moving", RoleId::Chameleon, false, true));
    r::armored.set(made("Armored", YELLOW, "You are protected from one murder attempt", "You are protected from one murder attempt", RoleId::Armored, false, true));
    r::shifter.set(made("Shifter", YELLOW, "Shift your role", "Shift your role", RoleId::Shifter, false, true));
    r::allRoleInfos.set(List_RoleInfo::made([&r::impostor, &r::godfather, &r::mafioso, &r::janitor, &r::morphling, &r::camouflager, &r::vampire, &r::eraser, &r::trickster, &r::cleaner, &r::warlock, &r::bountyHunter, &r::witch, &r::ninja, &r::bomber, &r::yoyo, &r::goodGuesser, &r::badGuesser, &r::lover, &r::jester, &r::arsonist, &r::jackal, &r::sidekick, &r::vulture, &r::pursuer, &r::lawyer, &r::thief, &r::prosecutor, &r::crewmate, &r::mayor, &r::portalmaker, &r::engineer, &r::sheriff, &r::deputy, &r::lighter, &r::detective, &r::timeMaster, &r::medic, &r::swapper, &r::seer, &r::hacker, &r::tracker, &r::snitch, &r::spy, &r::securityGuard, &r::bait, &r::medium, &r::trapper, &r::bloody, &r::antiTeleport, &r::tiebreaker, &r::sunglasses, &r::mini, &r::vip, &r::invert, &r::chameleon, &r::armored, &r::shifter].map(|x| x.get())));
}
fn new_dict() -> Dict_RoleId_RoleInfo { Dict_RoleId_RoleInfo::new() }

own_fn! { pub fn getRoleInfoForPlayer = call Net::M_getRoleInfoForPlayer; (p: PlayerControl, showModifier: bool) -> List_RoleInfo {
    let infos = List_RoleInfo::new();
    if !p.alive() { return infos; }
    let id = p.PlayerId();
    let add = |i: &Var<RoleInfo>| infos.own().push(i.get());
    let among = |l: &Var<List_PlayerControl>| l.get().own().any(|x| x.PlayerId() == id);
    if showModifier {
        // after dead modifier
        if !o::modifiersAreHidden.on() || me().Data().IsDead() || AmongUsClient::Instance().GameState() == InnerNetClient_GameStates::Ended {
            if among(&d::Bait::bait) { add(&r::bait); }
            if among(&d::Bloody::bloody) { add(&r::bloody); }
            if among(&d::Vip::vip) { add(&r::vip); }
        }
        if p == d::Lovers::lover1.get() || p == d::Lovers::lover2.get() { add(&r::lover); }
        if p == d::Tiebreaker::tiebreaker.get() { add(&r::tiebreaker); }
        if among(&d::AntiTeleport::antiTeleport) { add(&r::antiTeleport); }
        if among(&d::Sunglasses::sunglasses) { add(&r::sunglasses); }
        if p == d::Mini::mini.get() { add(&r::mini); }
        if among(&d::Invert::invert) { add(&r::invert); }
        if among(&d::Chameleon::chameleon) { add(&r::chameleon); }
        if p == d::Armored::armored.get() { add(&r::armored); }
        if p == d::Shifter::shifter.get() { add(&r::shifter); }
    }
    let count = infos.len(); // the modifiers do not count as a role
    if p == d::Jester::jester.get() { add(&r::jester); }
    if p == d::Mayor::mayor.get() { add(&r::mayor); }
    if p == d::Portalmaker::portalmaker.get() { add(&r::portalmaker); }
    if p == d::Engineer::engineer.get() { add(&r::engineer); }
    if p == d::Sheriff::sheriff.get() || p == d::Sheriff::formerSheriff.get() { add(&r::sheriff); }
    if p == d::Deputy::deputy.get() { add(&r::deputy); }
    if p == d::Lighter::lighter.get() { add(&r::lighter); }
    if p == d::Godfather::godfather.get() { add(&r::godfather); }
    if p == d::Mafioso::mafioso.get() { add(&r::mafioso); }
    if p == d::Janitor::janitor.get() { add(&r::janitor); }
    if p == d::Morphling::morphling.get() { add(&r::morphling); }
    if p == d::Camouflager::camouflager.get() { add(&r::camouflager); }
    if p == d::Vampire::vampire.get() { add(&r::vampire); }
    if p == d::Eraser::eraser.get() { add(&r::eraser); }
    if p == d::Trickster::trickster.get() { add(&r::trickster); }
    if p == d::Cleaner::cleaner.get() { add(&r::cleaner); }
    if p == d::Warlock::warlock.get() { add(&r::warlock); }
    if p == d::Witch::witch.get() { add(&r::witch); }
    if p == d::Ninja::ninja.get() { add(&r::ninja); }
    if p == d::Bomber::bomber.get() { add(&r::bomber); }
    if p == d::Yoyo::yoyo.get() { add(&r::yoyo); }
    if p == d::Detective::detective.get() { add(&r::detective); }
    if p == d::TimeMaster::timeMaster.get() { add(&r::timeMaster); }
    if p == d::Medic::medic.get() { add(&r::medic); }
    if p == d::Swapper::swapper.get() { add(&r::swapper); }
    if p == d::Seer::seer.get() { add(&r::seer); }
    if p == d::Hacker::hacker.get() { add(&r::hacker); }
    if p == d::Tracker::tracker.get() { add(&r::tracker); }
    if p == d::Snitch::snitch.get() { add(&r::snitch); }
    if p == d::Jackal::jackal.get() || !d::Jackal::formerJackals.get().is_null() && among(&d::Jackal::formerJackals) { add(&r::jackal); }
    if p == d::Sidekick::sidekick.get() { add(&r::sidekick); }
    if p == d::Spy::spy.get() { add(&r::spy); }
    if p == d::SecurityGuard::securityGuard.get() { add(&r::securityGuard); }
    if p == d::Arsonist::arsonist.get() { add(&r::arsonist); }
    if p == d::Guesser::niceGuesser.get() { add(&r::goodGuesser); }
    if p == d::Guesser::evilGuesser.get() { add(&r::badGuesser); }
    if p == d::BountyHunter::bountyHunter.get() { add(&r::bountyHunter); }
    if p == d::Vulture::vulture.get() { add(&r::vulture); }
    if p == d::Medium::medium.get() { add(&r::medium); }
    if p == d::Lawyer::lawyer.get() && !d::Lawyer::isProsecutor.get() { add(&r::lawyer); }
    if p == d::Lawyer::lawyer.get() && d::Lawyer::isProsecutor.get() { add(&r::prosecutor); }
    if p == d::Trapper::trapper.get() { add(&r::trapper); }
    if p == d::Pursuer::pursuer.get() { add(&r::pursuer); }
    if p == d::Thief::thief.get() { add(&r::thief); }
    // Default roles (just impostor, just crewmate, or hunter / hunted for hide n seek, prop hunt prop ...
    if infos.len() == count {
        let mode = d::TORMapOptions::gameMode.get();
        let (seek, props) = (mode == CustomGamemodes::HideNSeek, mode == CustomGamemodes::PropHunt);
        add(if p.Data().Role().IsImpostor() { if seek || props { &r::hunter } else { &r::impostor } } else if seek { &r::hunted } else if props { &r::prop } else { &r::crewmate });
    }
    infos
} }
/// getRoleInfoForPlayer(p, false).FirstOrDefault()
pub fn main_role(p: PlayerControl) -> Option<RoleInfo> { let l = getRoleInfoForPlayer(p, false); if l.len() == 0 { None } else { Some(l.own().get(0)) } }

own_fn! { pub fn GetRolesString = call Net::M_GetRolesString; (p: PlayerControl, useColors: bool, showModifier: bool, suppressGhostInfo: bool) -> Str {
    use tor::DeadPlayer_CustomDeathReason as Why;
    let mut s = getRoleInfoForPlayer(p, showModifier).to_vec().iter().map(|x| { let b = RoleInfoBody::of(x); let n = b.name.get().to_string(); if useColors { cs(b.color.get(), n) } else { n } }).collect::<Vec<_>>().join(" ");
    let (me, id) = (me(), p.PlayerId());
    let client = d::Lawyer::target.get();
    if client.alive() && id == client.PlayerId() && me != client { s += &if useColors { cs(d::Pursuer::color.get(), " §") } else { " §".into() }; }
    if d::HandleGuesser::isGuesserGm.get() && history::HandleGuesser::isGuesser(id) {
        let shots = history::HandleGuesser::remainingShots(id, false);
        let (done, _) = history::tasks(p.Data());
        let locked = !Helpers::isEvil(p) && done < d::HandleGuesser::tasksToUnlock.get() || shots == 0;
        s += &cs(if locked { GRAY } else { WHITE }, " (Guesser)");
    }
    if suppressGhostInfo || !p.alive() { return Str::new(&s); }
    let ghost = Helpers::shouldShowGhostInfo();
    let before = |s: &mut String, c: Color, t: &str| *s = cs(c, t) + s;
    if p == d::Shifter::shifter.get() && (me == d::Shifter::shifter.get() || ghost) && d::Shifter::futureShift.get().alive() { s += &cs(YELLOW, format!(" ← {}", d::Shifter::futureShift.get().Data().PlayerName())); }
    if p == d::Vulture::vulture.get() && (me == d::Vulture::vulture.get() || ghost) { s += &cs(d::Vulture::color.get(), format!(" ({} left)", d::Vulture::vultureNumberToWin.get() - d::Vulture::eatenBodies.get())); }
    if !ghost { return Str::new(&s); }
    let dead = p.Data().IsDead();
    if d::Eraser::futureErased.get().contains(&p) { before(&mut s, GRAY, "(erased) "); }
    let vampire = d::Vampire::vampire.get();
    if vampire.alive() && !vampire.Data().IsDead() && d::Vampire::bitten.get() == p && !dead { before(&mut s, d::Vampire::color.get(), &format!("(bitten {}) ", CustomButtonBody::of(&d::HudManagerStartPatch::vampireKillButton.get()).Timer.get() as i32 + 1)); }
    if d::Deputy::handcuffedPlayers.get().contains(&id) { before(&mut s, GRAY, "(cuffed) "); }
    if d::Deputy::handcuffedKnows.get().has(&id) { before(&mut s, d::Deputy::color.get(), "(cuffed) "); } // active cuff
    if p == d::Warlock::curseVictim.get() { before(&mut s, d::Warlock::color.get(), "(cursed) "); }
    if p == d::Ninja::ninjaMarked.get() { before(&mut s, d::Ninja::color.get(), "(marked) "); }
    if d::Pursuer::blankedList.get().contains(&p) && !dead { before(&mut s, d::Pursuer::color.get(), "(blanked) "); }
    if d::Witch::futureSpelled.get().contains(&p) && !MeetingHud::Instance().alive() { before(&mut s, d::Witch::color.get(), "☆ "); } // this is already displayed in meetings
    if d::BountyHunter::bounty.get() == p { before(&mut s, d::BountyHunter::color.get(), "(bounty) "); }
    let doused = d::Arsonist::dousedPlayers.get();
    if doused.contains(&p) { before(&mut s, d::Arsonist::color.get(), "♨ "); }
    if p == d::Arsonist::arsonist.get() {
        let left = players().filter(|x| *x != p && !x.Data().IsDead() && !x.Data().Disconnected() && !doused.own().any(|y| y.PlayerId() == x.PlayerId())).count();
        s += &cs(d::Arsonist::color.get(), format!(" ({left} left)"));
    }
    if p == d::Jackal::fakeSidekick.get() { before(&mut s, d::Sidekick::color.get(), " (fake SK)"); }
    // Death Reason on Ghosts
    if !dead { return Str::new(&s); }
    if let Some(x) = history::dead(id) {
        let x = DeadPlayerBody::of(&x);
        let killer = x.killerIfExisting.get();
        let color = if killer.alive() { main_role(killer).map_or(Color::default(), |i| RoleInfoBody::of(&i).color.get()) } else { Color::default() };
        let name = || killer.Data().PlayerName().to_string();
        let by = || cs(color, name());
        s += &match x.deathReason.get() {
            Why::Disconnect => " - disconnected".to_string(),
            Why::Exile => " - voted out".into(),
            Why::Kill => format!(" - killed by {}", by()),
            Why::Guess if name() == p.Data().PlayerName().to_string() => " - failed guess".into(),
            Why::Guess => format!(" - guessed by {}", by()),
            Why::Shift => format!(" - {} {}", cs(YELLOW, "shifted"), by()),
            Why::WitchExile => format!(" - {} by {}", cs(d::Witch::color.get(), "witched"), by()),
            Why::LoverSuicide => format!(" - {}", cs(d::Lovers::color.get(), "lover died")),
            Why::LawyerSuicide => format!(" - {}", cs(d::Lawyer::color.get(), "bad Lawyer")),
            Why::Bomb => format!(" - bombed by {}", by()),
            Why::Arson => format!(" - burnt by {}", by()),
            _ => String::new(),
        };
    }
    Str::new(&s)
} }
