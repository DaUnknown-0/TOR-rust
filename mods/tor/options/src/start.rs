//! The lobby before the start (GameStartManagerPatch.cs): who has which version, the button that stops the start, the map of the round.
use tor_rules::prelude::*;
use crate::{config, option};
use tor::{GameStartManagerPatch_GameStartManagerBeginGame as TorBegin, GameStartManagerPatch_GameStartManagerUpdatePatch as TorUpdate, GameStartManagerPatch_PlayerVersion as PlayerVersion};
use d::{GameStartManagerPatch as lobby, GameStartManagerUpdatePatch as start};
use GameStartManagerPatch_PlayerVersionBody as VersionBody;

own_fn! { pub fn new_version = new "TheOtherRoles.Patches.GameStartManagerPatch+PlayerVersion|System.Version,System.Guid"; (version: Managed, guid: Managed) -> PlayerVersion {
    let b = VersionBody::default();
    b.version.set(version);
    b.guid.set(guid);
    b.make()
} }
own_fn! { pub fn guid_matches = call PlayerVersion::M_GuidMatches; (this: PlayerVersion) -> bool { VersionBody::of(&this).guid.get().show() == Helpers::guid(&Helpers::BUILD_ID).show() } }

/// Own numbers against the ones of `v`: 1 = that one is older, -1 = newer.
fn compare(v: &PlayerVersion) -> i32 {
    let own = Helpers::VERSION.map(i32::from);
    let theirs = config::version(&VersionBody::of(v).version.get().show()).unwrap_or([0, 0, 0, -1]);
    [own[0], own[1], own[2], -1].cmp(&theirs) as i32
}
fn version_of(client: i32) -> Option<PlayerVersion> { lobby::playerVersions.get().own().get(&client) }

patch! { COMES = AmongUsClient::M_OnPlayerJoined, (this: AmongUsClient, client: ClientData);
    prefix { if crate::lobby::too_many(this, client) { Skip } else { Run } }
    postfix {
        if me().alive() { Helpers::shareGameVersion(); }
        start::sendGamemode.set(true);
    }
}
patch! { OPENS = GameStartManager::M_Start, (this: GameStartManager); postfix {
    lobby::versionSent.set(false);
    lobby::timer.set(600.0);
    lobby::kickingTimer.set(0.0);
    let code = GameCode::IntToGameName(AmongUsClient::Instance().GameId());
    GUIUtility::set_systemCopyBuffer(code);
    let title = TranslationController::Instance().GetString_StringNames_Array(StringNames::RoomCode, Arr::NULL);
    lobby::lobbyCodeText.set(Str::new(&format!("{title}\r\n{code}")));
} }

/// What is wrong with the versions, a line per player.
fn mismatches() -> String {
    let mut s = String::new();
    for c in AmongUsClient::Instance().allClients().iter().collect::<Vec<_>>() {
        let p = c.Character();
        if !p.alive() { continue; }
        let what = match version_of(c.Id()) {
            None => "has a different or no version of The Other Roles".into(),
            Some(v) => {
                let b = VersionBody::of(&v);
                let number = b.version.get().show();
                match compare(&v) {
                    1 => format!("has an older version of The Other Roles (v{number})"),
                    -1 => format!("has a newer version of The Other Roles (v{number})"),
                    _ if !v.GuidMatches() => format!("has a modified version of TOR v{number} <size=30%>({})</size>", b.guid.get().show()),
                    _ => continue,
                }
            }
        };
        s += &format!("<color=#FF0000FF>{} {what}\n</color>", p.Data().PlayerName());
    }
    s
}
fn tell(l: GameStartManager, s: &str) {
    let t = l.GameStartText();
    t.set_text(s);
    stay_at(t.transform(), l.StartButton().transform().localPosition() + Vector3::new(0.0, 5.0, 0.0));
    t.transform().set_localScale(Vector3::new(2.0, 2.0, 1.0));
    stay_shown(l.GameStartTextParent(), true);
}
fn starting(l: GameStartManager) -> bool { l.GameStartText().text().units().iter().copied().take(8).eq("Starting".encode_utf16()) }
fn tell_nothing(l: GameStartManager) {
    let t = l.GameStartText();
    stay_at(t.transform(), Vector3::ZERO);
    t.transform().set_localScale(Vector3::new(1.2, 1.2, 1.0));
    if !starting(l) {
        if !t.text().is("") { t.set_text(""); }
        stay_shown(l.GameStartTextParent(), false);
    }
}
/// A second start button over the first one: it stops the start.
fn stop_button(l: GameStartManager, host: bool) {
    let from = l.StartButton().gameObject();
    let b = instantiate(from, from.transform().parent());
    start::copiedStartButton.set(b);
    b.transform().set_localPosition(from.transform().localPosition());
    b.SetActive(true);
    let t = b.get_in_children::<TextMeshPro>(false);
    let size = t.fontSize() * 0.8;
    t.set_text("");
    t.set_fontSize(size);
    t.set_fontSizeMax(size);
    t.transform().set_localPosition(Vector3::ZERO);
    b.get::<PassiveButton>().OnClick().AddListener(unity_action(move || {
        if host { l.ResetStartState(); }
        send(CustomRPC::StopStart, |w| w.Write_Byte(me().PlayerId()));
        destroy(b);
        if !host { l.GameStartText().set_text(""); }
        start::startingTimer.set(0.0);
        SoundManager::Instance().StopSound(GameStartManager::Instance().gameStartSound());
    }));
    lerp(l, 0.1, move |_| if t.alive() { t.set_text("") }); // the translation writes it once more
}
own_fn! { pub fn before = call TorUpdate::M_Prefix; (l: GameStartManager) {
    let g = GameData::Instance();
    if !g.alive() { return; }
    l.set_MinPlayers(1);
    start::update.set(g.PlayerCount() != l.LastPlayerCount());
} }
own_fn! { pub fn update = call TorUpdate::M_Postfix; (l: GameStartManager) {
    let c = AmongUsClient::Instance();
    let me = me();
    // as soon as the own player is there
    if me.alive() && !lobby::versionSent.get() { lobby::versionSent.set(true); Helpers::shareGameVersion(); }
    let wrong = mismatches();
    if c.AmHost() {
        if wrong.is_empty() { tell_nothing(l) } else { tell(l, &wrong) }
        let counting = l.startState() == GameStartManager_StartingStates::Countdown;
        if !counting { destroy(start::copiedStartButton.get()); }
        if start::startingTimer.get() <= 0.0 && counting {
            send(CustomRPC::SetGameStarting, |_| {});
            RPCProcedure::setGameStarting();
            stop_button(l, true);
        }
    } else {
        if version_of(c.HostId()).is_none_or(|v| compare(&v) != 0) {
            let mut t = lobby::kickingTimer.get() + engine::delta_time();
            if t > 10.0 {
                t = 0.0;
                c.ExitGame(DisconnectReasons::ExitGame);
                SceneChanger::ChangeScene_String("MainMenu");
            }
            lobby::kickingTimer.set(t);
            tell(l, &format!("<color=#FF0000FF>The host has no or a different version of The Other Roles\nYou will be kicked in {}s</color>", round(10.0 - t)));
        } else if !wrong.is_empty() { tell(l, &format!("<color=#FF0000FF>Players With Different Versions:\n</color>{wrong}")); }
        else { tell_nothing(l); }
        let stops = starting(l) && o::anyPlayerCanStopStart.on();
        if !stops { destroy(start::copiedStartButton.get()); } else if !start::copiedStartButton.get().alive() { stop_button(l, false); }
    }
    let left = start::startingTimer.get();
    if left > 0.0 { start::startingTimer.set(left - engine::delta_time()); }
    if !GameData::Instance().alive() || !l.PlayerCounter().alive() { return; }
    lobby::timer.set((lobby::timer.get() - engine::delta_time()).max(0.0));
    if c.alive() && c.AmHost() && start::sendGamemode.get() && me.alive() {
        let mode = d::TORMapOptions::gameMode.get().0 as u8;
        send(CustomRPC::ShareGamemode, |w| w.Write_Byte(mode));
        RPCProcedure::shareGamemode(mode);
        start::sendGamemode.set(false);
    }
} }
patch! { FRAME = GameStartManager::M_Update, (this: GameStartManager); prefix { before(this); Run } postfix { update(this); } }

fn play_on(map: u8) {
    send(CustomRPC::DynamicMapOption, |w| w.Write_Byte(map));
    RPCProcedure::dynamicMapOption(map);
}
/// A map by its rates: Skeld, Mira HQ, Polus, Airship, Fungle, Submerged. Any map at 100% keeps those below out. None when all are 0.
fn draw_map(mut rates: [f32; 6], at: f32) -> Option<u8> {
    if rates.contains(&1.0) { for r in &mut rates { if *r != 1.0 { *r = 0.0; } } }
    let sum: f32 = rates.iter().sum();
    if sum == 0.0 { return None; }
    let mut so_far = 0.0;
    Some(rates.iter().position(|r| { so_far += r / sum; so_far > at }).unwrap_or(0) as u8)
}
own_fn! { pub fn begin = call TorBegin::M_Prefix; (l: GameStartManager) -> bool {
    let c = AmongUsClient::Instance();
    if !c.AmHost() { return true; }
    // not before everyone has the same version
    for x in c.allClients().iter().collect::<Vec<_>>() {
        let p = x.Character();
        if !p.alive() || p.get::<DummyBehaviour>().live().is_some_and(|d| d.enabled()) { continue; }
        if version_of(x.Id()).is_none_or(|v| compare(&v) != 0 || !v.GuidMatches()) { return false; }
    }
    let skip_dleks = |m: u8| if m >= 3 { m + 1 } else { m };
    let own = match d::TORMapOptions::gameMode.get() { CustomGamemodes::HideNSeek => Some(&o::hideNSeekMap), CustomGamemodes::PropHunt => Some(&o::propHuntMap), _ => None };
    if let Some(map) = own.filter(|_| GameOptionsManager::Instance().CurrentGameOptions().MapId() != 6) { play_on(skip_dleks(map.pick() as u8)); }
    else if o::dynamicMap.on() {
        let rates = [&o::dynamicMapEnableSkeld, &o::dynamicMapEnableMira, &o::dynamicMapEnablePolus, &o::dynamicMapEnableAirShip, &o::dynamicMapEnableFungle, &o::dynamicMapEnableSubmerged].map(|r| r.pick() as f32 / 10.0);
        if rates.iter().sum::<f32>() == 0.0 { return true; }
        let Some(map) = draw_map(rates, random_unit() as f32) else { return true };
        // every map may have its own preset behind the first two
        if o::dynamicMapSeparateSettings.on() { option::updateSelection(o::presetSelection.get(), map as i32 + 2, true); }
        play_on(skip_dleks(map));
    }
    true
} }
patch! { BEGIN = GameStartManager::M_BeginGame, (this: GameStartManager); prefix { if begin(this) { Run } else { Skip } } }

#[cfg(test)]
mod tests {
    use super::draw_map;
    #[test]
    fn maps() {
        assert_eq!(draw_map([0.0; 6], 0.5), None);
        assert_eq!(draw_map([0.5, 0.0, 0.5, 0.0, 0.0, 0.0], 0.49), Some(0));
        assert_eq!(draw_map([0.5, 0.0, 0.5, 0.0, 0.0, 0.0], 0.51), Some(2));
        assert_eq!(draw_map([0.9, 1.0, 0.9, 0.0, 0.0, 1.0], 0.2), Some(1));
        assert_eq!(draw_map([0.9, 1.0, 0.9, 0.0, 0.0, 1.0], 0.7), Some(5));
    }
}
