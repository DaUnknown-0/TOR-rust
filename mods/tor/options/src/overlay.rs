//! What a player reads during the round: the settings (F1) and the summary of the last round (F2), with their buttons, and the button that
//! zooms out for ghosts (GameOptionsDataPatch and HudManagerUpdate in CustomOptions.cs).
use tor_rules::prelude::*;
use crate::menu;
use crate::option::{all, same, text};
use tor::{CustomOption as Net, CustomOption_CustomOptionType as Kind};
use d::HudManagerUpdate::*;
use d::TheOtherRolesPlugin::optionsPage;
use CustomOptionBody as Body;

const TAN: Color = Color::new(204.0 / 255.0, 204.0 / 255.0, 0.0, 1.0);
fn pick(o: &Net) -> i32 { Body::of(o).selection.get() }

// ---------------------------------------------------------------------------------------------- the texts

// Behind the rate of a modifier how often it comes, for the Lovers how often one of them is evil.
own_fn! { pub fn buildModifierExtras = call tor::GameOptionsDataPatch::M_buildModifierExtras; (customOption: Net) -> Str {
    let amount: Vec<Net> = all().into_iter().filter(|x| Body::of(x).parent.get().same(&customOption) && Body::of(x).name.get().to_string().contains("Quantity")).collect();
    if pick(&customOption) == 0 { Str::new("") }
    else if let [one] = &amount[..] { Str::new(&format!(" ({})", pick(one) + 1)) }
    else if same(&customOption, &o::modifierLover) { Str::new(&format!(" (1 Evil: {}%)", o::modifierLoverImpLoverRate.pick() * 10)) }
    else { Str::new("") }
} }
/// The options of a page. The numbers of the roles and the role Guesser mean nothing when guessing is the game mode.
fn listed(kind: Kind) -> Vec<Net> {
    let of = |x: &Net| Body::of(x).r#type.get();
    let mode = d::TORMapOptions::gameMode.get();
    all().into_iter().filter(|x| match mode {
        CustomGamemodes::Guesser => (of(x) == kind || kind == Kind::General && of(x) == Kind::Guesser) && !matches!(Body::of(x).id.get(), 308 | 310..=318),
        CustomGamemodes::Classic => of(x) == kind && kind != Kind::Guesser && !same(x, &o::crewmateRolesFill),
        CustomGamemodes::HideNSeek => of(x) == kind && matches!(kind, Kind::HideNSeekMain | Kind::HideNSeekRoles),
        CustomGamemodes::PropHunt => of(x) == kind && kind == Kind::PropHunt,
        _ => of(x) == kind,
    }).collect()
}
/// One line per role
fn rates(kind: Kind) -> String {
    let mut s = String::from("\n");
    for x in listed(kind) {
        let b = Body::of(&x);
        let parent = b.parent.get();
        if parent.is_null() {
            s += &format!("{}: {}", b.name.get(), text(&x));
            if kind == Kind::Modifier { s += &buildModifierExtras(x.clone()).to_string(); }
            s.push('\n');
        } else if pick(&parent) > 0 || b.invertedParent.get() {
            let (c, name) = match b.id.get() { 103 => (d::Deputy::color.get(), "Deputy"), 224 => (d::Sidekick::color.get(), "Sidekick"), 358 => (d::Lawyer::color.get(), "Prosecutor"), _ => continue };
            s += &format!("- {}: {}\n", cs(c, name), text(&x));
        }
    }
    s
}
fn settings(kind: Kind) -> String {
    let mut s = String::new();
    for x in listed(kind) {
        let b = Body::of(&x);
        let parent = b.parent.get();
        if !parent.is_null() {
            let p = Body::of(&parent);
            let above = p.parent.get();
            if pick(&parent) == 0 && !b.invertedParent.get() || !above.is_null() && pick(&above) == 0 && !p.invertedParent.get() { continue; }
            s += &cs(WHITE, format_args!("{}: {}", b.name.get(), text(&x)));
            s.push('\n');
        } else if let Some((name, value)) = menu::counts(&x) { s += &format!("{}: {value}\n", cs(TAN, name)); }
        else if ![&o::crewmateRolesCountMax, &o::neutralRolesCountMax, &o::impostorRolesCountMax, &o::modifiersCountMax].iter().any(|y| same(&x, y)) { s += &format!("\n{}: {}\n", b.name.get(), text(&x)); }
    }
    s
}
own_fn! { pub fn buildAllOptions = call tor::GameOptionsDataPatch::M_buildAllOptions; (vanillaSettings: Str, hideExtras: bool) -> Str {
    let at = optionsPage.get();
    let odd = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).is_ok_and(|t| t.as_secs() % 2 == 1);
    let mut s = if at != 0 && !hideExtras { cs(if odd { Color::new(1.0, 0.0, 0.0, 1.0) } else { WHITE }, "(Use scroll wheel if necessary)\n\n") } else { String::new() };
    let pages = match d::TORMapOptions::gameMode.get() {
        CustomGamemodes::HideNSeek => {
            if at > 1 { optionsPage.set(0); }
            match at { 0 => s += &format!("Page 1: Hide N Seek Settings \n\n{}", settings(Kind::HideNSeekMain)), 1 => s += &format!("Page 2: Hide N Seek Role Settings \n\n{}", settings(Kind::HideNSeekRoles)), _ => {} }
            2
        }
        CustomGamemodes::PropHunt => { if at == 0 { s += &format!("Page 1: Prop Hunt Settings \n\n{}", settings(Kind::PropHunt)); } 1 }
        _ => {
            match at {
                0 => {
                    if hideExtras { s += "Page 1: Vanilla Settings \n\n"; }
                    let vanilla = if vanillaSettings.is("") { IGameOptionsExtensions::ToHudString(GameOptionsManager::Instance().CurrentGameOptions(), PlayerControl::AllPlayerControls().len() as i32) } else { vanillaSettings };
                    s += &vanilla.to_string();
                }
                1 => s += &format!("Page 2: The Other Roles Settings \n{}", settings(Kind::General)),
                2 => s += &format!("Page 3: Role and Modifier Rates \n{}\n{}\n{}\n{}", rates(Kind::Impostor), rates(Kind::Neutral), rates(Kind::Crewmate), rates(Kind::Modifier)),
                3 => s += &format!("Page 4: Impostor Role Settings \n{}", settings(Kind::Impostor)),
                4 => s += &format!("Page 5: Neutral Role Settings \n{}", settings(Kind::Neutral)),
                5 => s += &format!("Page 6: Crewmate Role Settings \n{}", settings(Kind::Crewmate)),
                6 => s += &format!("Page 7: Modifier Settings \n{}", settings(Kind::Modifier)),
                _ => {}
            }
            7
        }
    };
    d::GameOptionsDataPatch::maxPage.set(pages);
    if !hideExtras || at != 0 { s += &format!("\n Press TAB or Page Number for more... ({}/{pages})", at + 1); }
    Str::new(&s)
} }
patch! { HUD_TEXT = IGameOptionsExtensions::M_ToHudString, (options: IGameOptions, players: i32) -> (text: Str); postfix {
    if GameOptionsManager::Instance().currentGameOptions().GameMode() != GameModes::HideNSeek { text = buildAllOptions(text, false); }
} }

patch! { KEYS = KeyboardJoystick::M_Update, (this: KeyboardJoystick); postfix {
    if Input::anyKeyDown() {
        let down = |k: KeyCode| Input::GetKeyDown(k);
        if down(KeyCode::Tab) { optionsPage.set((optionsPage.get() + 1) % 7); }
        for i in 0..7 { if down(KeyCode(KeyCode::Alpha1.0 + i)) || down(KeyCode(KeyCode::Keypad1.0 + i)) { optionsPage.set(i); } }
        if down(KeyCode::F1) { toggle_settings(HudManager::Instance()); }
        if down(KeyCode::F2) && LobbyBehaviour::Instance().alive() { toggle_summary(HudManager::Instance()); }
    }
    if optionsPage.get() >= d::GameOptionsDataPatch::maxPage.get() { optionsPage.set(0); }
} }

// ---------------------------------------------------------------------------------------------- the two sheets

/// Fills columns of 43 lines, never across a block.
fn columns(s: &str) -> Vec<String> {
    let lines = |s: &str| s.matches('\n').count();
    let (mut out, mut now) = (Vec::new(), String::new());
    for b in s.split("\n\n").filter(|b| !b.is_empty()) {
        if lines(b) + lines(&now) < 43 { now.push_str(b); } else {
            out.push(core::mem::take(&mut now));
            now.push_str(if b.starts_with('\n') { "\n" } else { "\n\n" });
            now.push_str(b);
        }
        now.push_str("\n\n");
    }
    out.push(now);
    out
}
/// What the columns show now: the texts, the page, when they were made.
struct Shown { texts: Array_TextMeshPro, first: TextMeshPro, page: i32, at: f32, written: Vec<String> }
static SHOWN: MainCell<RefCell<Option<Shown>>> = MainCell::new(RefCell::new(None));
const AGAIN: f32 = 0.25;
fn draw_settings() {
    let texts = settingsTMPs.get();
    let first = texts.own().get(0);
    if !first.alive() { SHOWN.borrow_mut().take(); return; }
    let (page, now) = (optionsPage.get(), engine::unscaled_time());
    // a mod may have taken the texts away for some frames: then it wants them drawn now
    let mut old = SHOWN.borrow_mut().take().filter(|s| s.first == first && s.texts.same(&texts));
    if let Some(s) = &old { if s.page == page && now - s.at < AGAIN { SHOWN.replace(old); return; } }
    let made = columns(&buildAllOptions(Str::new(""), true).to_string());
    let all = texts.to_vec();
    let used = made.iter().take(all.len()).filter(|s| !s.is_empty()).count();
    for (i, t) in all.iter().enumerate() {
        let s = made.get(i).map_or("", |s| s.as_str());
        if old.as_mut().is_none_or(|o| o.written.get(i).map(|x| x.as_str()) != Some(s)) { t.set_text(s); }
        if i < used { stay_at(t.transform(), Vector3::new(-(used as f32) * 1.2 + 2.7 * i as f32, 2.2, -500.0)); }
    }
    SHOWN.replace(Some(Shown { texts, first, page, at: now, written: made }));
}
fn sheet(hud: HudManager) -> GameObject {
    let g = instantiate(hud.FullScreen().gameObject(), hud.transform());
    g.SetActive(true);
    let r = g.get::<SpriteRenderer>();
    r.set_color(Color::new(0.2, 0.2, 0.2, 0.9));
    r.set_enabled(true);
    g
}
fn column(hud: HudManager, size: f32) -> TextMeshPro {
    let t = instantiate(hud.KillButton().cooldownTimerText(), hud.transform());
    t.set_alignment(TextAlignmentOptions::TopLeft);
    t.set_enableWordWrapping(false);
    t.transform().set_localScale(Vector3::new(size, size, size));
    t.gameObject().SetActive(true);
    t
}
/// Nothing in front of the map.
fn free(hud: HudManager) -> bool { hud.FullScreen().alive() && !MapBehaviour::Instance().live().is_some_and(|m| m.IsOpen()) }
own_fn! { pub fn close_settings = call tor::HudManagerUpdate::M_CloseSettings; () {
    for t in settingsTMPs.get().to_vec() { if t.alive() { destroy(t.gameObject()); } }
    destroy(settingsBackground.get());
} }
own_fn! { pub fn close_summary = call tor::HudManagerUpdate::M_CloseSummary; () {
    if let Some(t) = summaryTMP.get().live() { destroy(t.gameObject()); }
    summaryTMP.set(TextMeshPro::NULL);
    destroy(summaryBackground.get());
} }
fn toggle_settings(hud: HudManager) {
    if settingsTMPs.get().own().get(0).alive() { return close_settings(); }
    if !free(hud) { return; }
    if summaryTMP.get().alive() { close_summary(); }
    settingsBackground.set(sheet(hud));
    settingsTMPs.set(Array_TextMeshPro::made((0..4).map(|_| column(hud, 0.25))));
}
fn toggle_summary(hud: HudManager) {
    if summaryTMP.get().alive() { return close_summary(); }
    let s = d::Helpers::previousEndGameSummary.get();
    if !free(hud) || s.is_null() || s.to_string().trim().is_empty() { return; }
    if settingsTMPs.get().own().get(0).alive() { close_settings(); }
    summaryBackground.set(sheet(hud));
    let t = column(hud, 0.3);
    t.set_text(s);
    t.transform().set_localPosition(Vector3::new(-3.0 * 1.2, 2.2, -500.0));
    summaryTMP.set(t);
}

// ---------------------------------------------------------------------------------------------- the buttons beside the map

/// A copy of the button for the map.
fn button(hud: HudManager, name: &str, still: &str, lit: &str, act: fn(HudManager)) -> (GameObject, PassiveButton) {
    let map = hud.MapButton();
    let g = instantiate(map.gameObject(), map.transform().parent());
    let t = g.transform();
    g.set_name(name);
    t.Find("Background").set_localPosition(Vector3::ZERO);
    t.Find("Inactive").get::<SpriteRenderer>().set_sprite(pictures::load(still, 100.0));
    t.Find("Active").get::<SpriteRenderer>().set_sprite(pictures::load(lit, 100.0));
    let p = g.get::<PassiveButton>();
    p.OnClick().RemoveAllListeners();
    p.OnClick().AddListener(unity_action(move || act(hud)));
    (g, p)
}
fn round_buttons(hud: HudManager) {
    let map = hud.MapButton();
    let at = map.transform().localPosition();
    if !toggleSettingsButton.get().alive() || !toggleSettingsButtonObject.get().alive() {
        let (g, p) = button(hud, "TOGGLESETTINGSBUTTON", "Settings_Button.png", "Settings_ButtonActive.png", toggle_settings);
        toggleSettingsButtonObject.set(g);
        toggleSettingsButton.set(p);
    }
    let g = toggleSettingsButtonObject.get();
    stay_shown(g, engine::active_self(map.gameObject()) && !MapBehaviour::Instance().live().is_some_and(|m| m.IsOpen()) && GameOptionsManager::Instance().currentGameOptions().GameMode() != GameModes::HideNSeek);
    stay_at(g.transform(), at + Vector3::new(0.0, -0.8, -500.0));

    if !toggleZoomButton.get().alive() || !toggleZoomButtonObject.get().alive() {
        let (g, p) = button(hud, "TOGGLEZOOMBUTTON", "Minus_Button.png", "Minus_ButtonActive.png", |_| Helpers::toggleZoom(false));
        toggleZoomButtonObject.set(g);
        toggleZoomButton.set(p);
    }
    let g = toggleZoomButtonObject.get();
    stay_shown(g, may_zoom());
    stay_at(g.transform(), at + if d::Helpers::zoomOutStatus.get() { Vector3::new(-1.27, -7.92, -52.0) } else { Vector3::new(0.0, -1.6, -52.0) });
}
/// Ghosts, when they have done their work.
fn may_zoom() -> bool {
    let me = me();
    if !me.alive() || MeetingHud::Instance().alive() { return false; }
    let data = me.Data();
    if !data.IsDead() || data.Role().IsImpostor() && !o::deadImpsBlockSabotage.on() { return false; }
    !o::finishTasksBeforeHauntingOrZoomingOut.on() || { let (done, all) = history::tasks(data); all - done <= 0 }
}
fn lobby_button(hud: HudManager) {
    if !toggleSummaryButton.get().alive() || !toggleSummaryButtonObject.get().alive() {
        let (g, p) = button(hud, "TOGGLESUMMARYSBUTTON", "Endscreen.png", "EndscreenActive.png", toggle_summary);
        toggleSummaryButtonObject.set(g);
        toggleSummaryButton.set(p);
    }
    let (g, settings) = (toggleSummaryButtonObject.get(), hud.SettingsButton());
    let s = d::Helpers::previousEndGameSummary.get();
    stay_shown(g, engine::active_self(settings.gameObject()) && LobbyBehaviour::Instance().alive() && !s.is_null() && !s.is("") && GameOptionsManager::Instance().currentGameOptions().GameMode() != GameModes::HideNSeek);
    stay_at(g.transform(), settings.transform().localPosition() + Vector3::new(-1.45, 0.03, -500.0));
}
patch! { HUD = HudManager::M_Update, (this: HudManager);
    prefix { draw_settings(); Run }
    postfix {
        if AmongUsClient::Instance().GameState() == InnerNetClient_GameStates::Started {
            round_buttons(this);
            destroy(toggleSummaryButtonObject.get());
        } else { lobby_button(this); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_block_stays_together() {
        let block = |n: usize| vec!["x"; n].join("\n");
        let c = columns(&[block(30), block(20), block(5)].join("\n\n"));
        assert_eq!(c.len(), 2);
        assert_eq!(c[0], format!("{}\n\n", block(30)));
        assert_eq!(c[1], format!("\n\n{}\n\n{}\n\n", block(20), block(5)));
        assert_eq!(columns(""), [""]);
    }
}
