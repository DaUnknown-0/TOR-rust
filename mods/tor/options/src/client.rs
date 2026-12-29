//! "Mod Options..." in the settings of the game: nine switches of the own computer (ClientOptionsPatch.cs).
use tor_rules::prelude::*;
use crate::{config, plugin::entries as saved};
use d::{TORMapOptions as now, ClientOptionsPatch::{buttonPrefab, popUp, titleText}};
use tor::ClientOptionsPatch as Net;

struct Switch(&'static str, &'static Var<Managed>, &'static Var<bool>);
unsafe impl Sync for Switch {}
static SWITCHES: [Switch; 9] = [
    Switch("Ghosts See Tasks & Other Info", &saved::GhostsSeeInformation, &now::ghostsSeeInformation),
    Switch("Ghosts Can See Votes", &saved::GhostsSeeVotes, &now::ghostsSeeVotes),
    Switch("Ghosts Can See Roles", &saved::GhostsSeeRoles, &now::ghostsSeeRoles),
    Switch("Ghosts Can Additionally See Modifier", &saved::GhostsSeeModifier, &now::ghostsSeeModifier),
    Switch("Show Role Summary", &saved::ShowRoleSummary, &now::showRoleSummary),
    Switch("Show Lighter / Darker", &saved::ShowLighterDarker, &now::showLighterDarker),
    Switch("Enable Sound Effects", &saved::EnableSoundEffects, &now::enableSoundEffects),
    Switch("Show Vents On Map", &saved::ShowVentsOnMap, &now::ShowVentsOnMap),
    Switch("Show Chat Notifications", &saved::ShowChatNotifications, &now::ShowChatNotifications),
];
own_fn! { pub fn reloadPluginOptions = call tor::TORMapOptions::M_reloadPluginOptions; () {
    for s in &SWITCHES { s.2.set(config::flag_of(&s.1.get())); }
    now::enableHorseMode.set(config::flag_of(&saved::EnableHorseMode.get()));
} }
fn flip(s: &Switch) -> bool {
    let on = !config::flag_of(&s.1.get());
    config::set_flag(&s.1.get(), on);
    s.2.set(on);
    if s.0 == "Enable Sound Effects" && !on { SoundEffectsManager::stopAll(); }
    on
}
const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);
/// The place of the button for the chat filter before we moved it.
static ORIGIN: MainCell<Cell<Option<Vector3>>> = MainCell::new(Cell::new(None));

own_fn! { pub fn main_menu = call Net::M_MainMenuManager_StartPostfix; (menu: MainMenuManager) {
    // the original leaves the first of the two behind in the scene
    let t = GameObject::named("TitleTextTOR").add::<TextMeshPro>();
    t.set_fontSize(4.0);
    t.set_alignment(TextAlignmentOptions::Center);
    let at = t.transform().localPosition();
    t.transform().set_localPosition(at + Vector3::new(-0.2, 0.0, 0.0));
    t.gameObject().SetActive(false);
    destroy(titleText.get());
    titleText.set(t);
    UObject::DontDestroyOnLoad(t.gameObject());
} }
patch! { MENU = MainMenuManager::M_Start, (this: MainMenuManager); postfix { main_menu(this); } }
own_fn! { pub fn options_menu = call Net::M_OptionsMenuBehaviour_StartPostfix; (menu: OptionsMenuBehaviour) {
    let censor = menu.CensorChatButton();
    if !censor.alive() { return; }
    if !popUp.get().alive() { popUp.set(page(menu)); }
    if !buttonPrefab.get().alive() {
        let b = instantiate_free(censor);
        UObject::DontDestroyOnLoad(b.gameObject());
        b.set_name("CensorChatPrefab");
        b.gameObject().SetActive(false);
        buttonPrefab.set(b);
    }
    fill();
    more_button(menu);
} }
patch! { OPTIONS = OptionsMenuBehaviour::M_Start, (this: OptionsMenuBehaviour); postfix { options_menu(this); } }
/// The menu of the game once more, empty.
fn page(menu: OptionsMenuBehaviour) -> GameObject {
    let g = instantiate_free(menu.gameObject());
    UObject::DontDestroyOnLoad(g);
    let t = g.transform();
    let at = t.localPosition();
    t.set_localPosition(Vector3::new(at.x, at.y, -810.0));
    destroy(g.get::<OptionsMenuBehaviour>());
    for i in 0..t.childCount() {
        let c = t.GetChild(i).gameObject();
        if !c.name().is("Background") && !c.name().is("CloseButton") { destroy(c); }
    }
    g.SetActive(false);
    g
}
fn more_button(menu: OptionsMenuBehaviour) {
    const SLIM: Vector3 = Vector3::new(0.66, 1.0, 1.0);
    const WIDE: Vector3 = Vector3::new(1.0 / 0.66, 1.0, 1.0);
    let (censor, friends) = (menu.CensorChatButton(), menu.EnableFriendInvitesButton());
    let more = instantiate(buttonPrefab.get(), censor.transform().parent());
    let t = censor.transform();
    censor.Text().transform().set_localScale(WIDE);
    let origin = ORIGIN.get().unwrap_or_else(|| t.localPosition());
    ORIGIN.set(Some(origin));
    t.set_localPosition(origin + Vector3::new(-0.45, 0.0, 0.0));
    t.set_localScale(SLIM);
    let f = friends.transform();
    f.set_localScale(SLIM);
    f.set_localPosition(f.localPosition() + Vector3::new(0.5, 0.0, 0.0));
    friends.Text().transform().set_localScale(Vector3::new(1.2, 1.0, 1.0));
    more.transform().set_localPosition(origin + Vector3::new(4.0 / 3.0, 0.0, 0.0));
    more.transform().set_localScale(SLIM);
    more.gameObject().SetActive(true);
    more.Text().set_text("Mod Options...");
    more.Text().transform().set_localScale(WIDE);
    let b = more.get::<PassiveButton>();
    b.set_OnClick(Button_ButtonClickedEvent::new());
    b.OnClick().AddListener(unity_action(move || {
        let Some(page) = popUp.get().live() else { return };
        let hud = if HudManager::InstanceExists() { HudManager::InstanceRaw().live() } else { None };
        let above = menu.transform().parent();
        let in_round = hud.filter(|h| above.alive() && above == h.transform());
        if let Some(h) = in_round {
            page.transform().SetParent(h.transform());
            page.transform().set_localPosition(Vector3::new(0.0, 0.0, -800.0));
        } else {
            page.transform().SetParent(Transform::NULL);
            UObject::DontDestroyOnLoad(page);
        }
        title(page);
        page.SetActive(false);
        page.SetActive(true);
        fill();
        if in_round.is_some() { menu.Close(); }
    }));
}
fn title(page: GameObject) {
    if page.get_in_children::<TextMeshPro>(false).alive() || !titleText.get().alive() { return; }
    let t = instantiate(titleText.get(), page.transform());
    t.transform().set_localPosition(Vector3::new(0.0, 2.3, 0.0));
    t.gameObject().SetActive(true);
    t.set_text("More Options...");
    t.set_name("TitleText");
}
own_fn! { pub fn fill = call Net::M_SetUpOptions; () {
    let page = popUp.get();
    if page.get_in_children::<ToggleButtonBehaviour>(false).alive() { return; }
    for (i, s) in SWITCHES.iter().enumerate() {
        let b = instantiate(buttonPrefab.get(), page.transform());
        b.transform().set_localPosition(Vector3::new(if i % 2 == 0 { -1.17 } else { 1.17 }, 1.3 - (i / 2) as f32 * 0.8, -0.5));
        let colour = move || b.Background().set_color(if b.onState() { GREEN } else { Palette::ImpostorRed() });
        b.set_onState(config::flag_of(&s.1.get())); // the original shows what it was at the start of the game
        colour();
        let t = b.Text();
        t.set_text(s.0);
        t.set_fontSizeMin(1.8);
        t.set_fontSizeMax(1.8);
        if let Some(from) = titleText.get().live() { t.set_font(from.font()); }
        t.get::<RectTransform>().set_sizeDelta(Vector2::new(2.0, 2.0));
        b.set_name(format!("{}Toggle", s.0.replace(' ', "")));
        b.gameObject().SetActive(true);
        b.get::<BoxCollider2D>().set_size(Vector2::new(2.2, 0.7));
        let p = b.get::<PassiveButton>();
        p.set_OnClick(Button_ButtonClickedEvent::new());
        p.set_OnMouseOut(UnityEvent::new());
        p.set_OnMouseOver(UnityEvent::new());
        p.OnClick().AddListener(unity_action(move || { b.set_onState(flip(&SWITCHES[i])); colour(); }));
        p.OnMouseOver().AddListener(unity_action(move || b.Background().set_color(if b.onState() { rgba(34, 139, 34, 255) } else { rgba(139, 34, 34, 255) })));
        p.OnMouseOut().AddListener(unity_action(colour));
        for r in b.gameObject().all_in_children::<SpriteRenderer>(false).iter() { r.set_size(Vector2::new(2.2, 0.7)); }
    }
} }
