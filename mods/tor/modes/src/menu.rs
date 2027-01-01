//! MainMenuPatch.cs, CredentialsPatch.cs and RegionMenuPatch.cs: the main menu, the line at the top of the screen, the page with the servers.
//! ModUpdater.cs and BepInExUpdater.cs have no counterpart: this port comes and is updated together with our other mods.
use il2::meta::{field_offset, ClassRef};
use tor_rules::prelude::*;
use tor::TheOtherRolesPlugin as T;

const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
/// Of this port; the presets and the clipboard carry the one of the original.
fn version() -> String { format!("v{}", include_str!("../../version.txt").trim_ascii_end()) }

// ---------------------------------------------------------------------------------------------- main menu

/// Another copy of a button of the menu, without what the original did.
fn copy(template: GameObject, x: f32, text: &'static str, menu: MainMenuManager, f: impl Fn() + 'static) {
    let g = instantiate(template, template.transform().parent());
    g.transform().set_localScale(Vector3::new(0.42, 0.84, 0.84));
    g.get::<AspectPosition>().set_anchorPoint(Vector2::new(x, 0.5));
    let label = g.get_in_children::<TMP_Text>(false);
    // the translation comes in the next frame
    lerp(menu, 0.5, move |_| if label.alive() { say(label, text) });
    let b = g.get::<PassiveButton>();
    b.set_OnClick(Button_ButtonClickedEvent::new());
    b.OnClick().AddListener(unity_action(f));
}
own_fn! { pub fn Prefix = call MainMenuPatch::M_Prefix; (menu: MainMenuManager) {
    // Force Reload of SoundEffectHolder
    SoundEffectsManager::Load();
    let (exit, credits) = (GameObject::Find("ExitGameButton"), GameObject::Find("CreditsButton"));
    if !exit.alive() || !credits.alive() { return; }
    for (g, x) in [(exit, 0.625), (credits, 0.378)] {
        g.transform().set_localScale(Vector3::new(0.42, 0.84, 0.84));
        g.get::<AspectPosition>().set_anchorPoint(Vector2::new(x, 0.5));
        let t = g.transform().FindChild("FontPlacer");
        t.set_localScale(Vector3::new(1.8, 0.9, 0.9));
        t.set_localPosition(Vector3::new(-1.1, 0.0, 0.0));
    }
    copy(exit, 0.542, "TOR Discord", menu, || Application::OpenURL("https://discord.gg/77RkMJHWsM"));
    copy(exit, 0.462, "TOR Credits", menu, move || show_credits(menu));
} }
patch! { MENU = MainMenuManager::M_Start, (this: MainMenuManager); prefix { Prefix(this); Run } postfix { logo(); } }

const CREDITS: &str = concat!(r#"<align="center"><b>Team:</b>
Mallöris    K3ndo    Bavari    Gendelo

<b>Former Team Members:</b>
Eisbison (GOAT)    Thunderstorm584    EndOfFile

<b>Additional Devs:</b>
EnoPM    twix    NesTT

<b>Github Contributors:</b>
Alex2911    amsyarasyiq    MaximeGillot
Psynomit    probablyadnf    JustASysAdmin

<b>[https://discord.gg/77RkMJHWsM]Discord[] Moderators:</b>
Draco Cordraconis    Streamblox (formerly)
Thanks to all our discord helpers!

Thanks to miniduikboot & GD for hosting modded servers (and so much more)

"#, r#"<size=60%> <b>Other Credits & Resources:</b>
OxygenFilter - For the versions v2.3.0 to v2.6.1, we were using the OxygenFilter for automatic deobfuscation
Reactor - The framework used for all versions before v2.0.0, and again since 4.2.0
BepInEx - Used to hook game functions
Essentials - Custom game options by DorCoMaNdO:
Before v1.6: We used the default Essentials release
v1.6-v1.8: We slightly changed the default Essentials.
v2.0.0 and later: As we were not using Reactor anymore, we are using our own implementation, inspired by the one from DorCoMaNdO
Jackal and Sidekick - Original idea for the Jackal and Sidekick came from Dhalucard
Among-Us-Love-Couple-Mod - Idea for the Lovers modifier comes from Woodi-dev
Jester - Idea for the Jester role came from Maartii
ExtraRolesAmongUs - Idea for the Engineer and Medic role came from NotHunter101. Also some code snippets from their implementation were used.
Among-Us-Sheriff-Mod - Idea for the Sheriff role came from Woodi-dev
TooManyRolesMods - Idea for the Detective and Time Master roles comes from Hardel-DW. Also some code snippets from their implementation were used.
TownOfUs - Idea for the Swapper, Shifter, Arsonist and a similar Mayor role came from Slushiegoose
Ottomated - Idea for the Morphling, Snitch and Camouflager role came from Ottomated
Crowded-Mod - Our implementation for 10+ player lobbies was inspired by the one from the Crowded Mod Team
Goose-Goose-Duck - Idea for the Vulture role came from Slushiegoose
TheEpicRoles - Idea for the first kill shield (partly) and the (old) tabbed option menu (fully + some code), by LaicosVK DasMonschta Nova
ugackMiner53 - Idea and core code for the Prop Hunt game mode
Role Draft Music: [https://www.youtube.com/watch?v=9STiQ8cCIo0]Unreal Superhero 3 by Kenët & Rez[]
License: TheOtherRoles is licensed under the [https://github.com/TheOtherRolesAU/TheOtherRoles?tab=GPL-3.0-1-ov-file#readme]GPLv3[]
</size></align>"#);
fn show_credits(menu: MainMenuManager) {
    use d::MainMenuPatch::popUp;
    if popUp.get().alive() { destroy(popUp.get()); }
    let Some(template) = UObject::find::<AnnouncementPopUp>(true).live() else { return il2::error!("couldnt show credits, popUp is null") };
    let window = instantiate_free(template);
    popUp.set(window);
    window.gameObject().SetActive(true);
    lerp(menu, 0.1, move |p| {
        if p < 1.0 || !window.alive() { return; }
        // the window draws the player's own list: ours for a moment, then theirs again, whatever happens
        let player = DataManager::Player().Announcements();
        let own = player.allAnnouncements();
        player.set_allAnnouncements(empty_like(own));
        let shown = guard(|| {
            window.Init(false);
            player.SetAnnouncements(announcement("torCredits", 500, "The Other Roles\nCredits & Resources", "TOR Credits", CREDITS, "01.07.2021"));
            window.CreateAnnouncementList();
            window.UpdateAnnouncementText(500, false);
            if let Some(first) = window.visibleAnnouncements().iter().next() { UnityEvent(first.PassiveButton().OnClick().0).RemoveAllListeners(); }
        });
        player.set_allAnnouncements(own);
        if let Err(e) = shown { il2::warning!("credits: {e}"); }
    });
}
fn empty_like(list: Obj) -> Obj { unsafe { let o = il2::api::object_new(il2::api::object_get_class(list.0)); il2::api::runtime_object_init(o); Obj(o) } }
/// Announcement[1]: a struct with references, which the bindings do not have.
fn announcement(id: &str, number: i32, title: &str, short: &str, text: &str, date: &str) -> Obj {
    static C: ClassRef = ClassRef::new("Assembly-CSharp.dll\0", "Assets.InnerNet\0", "Announcement\0");
    const HEAD: usize = 8; // of an object, field offsets count from there
    const DATA: usize = 16; // of an array
    let a = Obj(unsafe { il2::api::array_new(C.get(), 1) });
    let at = |field: &str| unsafe { (a.0 as *mut u8).add(DATA + field_offset(C.get(), field) - HEAD) };
    for (field, v) in [("Id\0", id), ("Title\0", title), ("SubTitle\0", ""), ("ShortTitle\0", short), ("Text\0", text), ("Date\0", date)] { unsafe { il2::api::gc_wbarrier_set_field(a.0, at(field) as _, Str::new(v).0) }; }
    unsafe { (at("Number\0") as *mut i32).write(number) };
    a
}

// The buttons beside "Create Game" on the page for local games. The scene is new every time, its name is asked once.
own_fn! { pub fn addSceneChangeCallbacks = call MainMenuPatch::M_addSceneChangeCallbacks; () {} }
il2::icall! { fn scene_name(scene: i32) -> Str = "UnityEngine.SceneManagement.Scene::GetNameInternal" }
patch! { LOCAL = HostLocalGameButton::M_Start, (this: HostLocalGameButton); postfix {
    if !scene_name(SceneManager::GetActiveScene().m_Handle).is("MatchMaking") { return; }
    let Some(button) = this.transform().FindChild("CreateGameButton").live() else { return };
    d::TORMapOptions::gameMode.set(CustomGamemodes::Classic);
    let labels: Vec<_> = [(0.0, "TOR Guesser", CustomGamemodes::Guesser), (1.7, "TOR Hide N Seek", CustomGamemodes::HideNSeek), (3.4, "TOR Prop Hunt", CustomGamemodes::PropHunt)].into_iter().map(|(x, text, mode)| {
        let t = instantiate(button, button.parent());
        t.set_localPosition(t.localPosition() + Vector3::new(x, -0.5, 0.0));
        let b = t.get_in_children::<PassiveButton>(false);
        b.set_OnClick(Button_ButtonClickedEvent::new());
        b.OnClick().AddListener(unity_action(move || { d::TORMapOptions::gameMode.set(mode); this.OnClick(); }));
        (t.get_in_children::<TextMeshPro>(false), text)
    }).collect();
    lerp(this, 0.1, move |_| for (l, text) in &labels { if l.alive() { say(*l, text); } });
} }

// ---------------------------------------------------------------------------------------------- logo, credits and message of the day

const BY: &str = "Modded by <color=#FCCE03FF>Eisbison</color>, <color=#FCCE03FF>Thunderstorm584</color>, <color=#FCCE03FF>EndOfFile</color>, <color=#FCCE03FF>Mallöris</color> & <color=#FCCE03FF>Gendelo</color>\nDesign by <color=#FCCE03FF>Bavari</color>";
const BY_SHORT: &str = "<size=60%>Modded by <color=#FCCE03FF>Eisbison</color>, <color=#FCCE03FF>EndOfFile</color>\n<color=#FCCE03FF>Thunderstorm584</color>, <color=#FCCE03FF>Mallöris</color> & <color=#FCCE03FF>Gendelo</color>\nDesign by <color=#FCCE03FF>Bavari</color></size>";
const THANKS: &str = "<size=60%> <color=#FCCE03FF>Special thanks to Smeggy</color></size>";
fn name() -> String { format!("<size=130%><color=#ff351f>TheOtherRoles</color></size> {}", version()) }

fn logo() {
    use d::LogoPatch::*;
    let g = GameObject::named("bannerLogo_TOR");
    g.transform().SetParent_Transform_Boolean(GameObject::Find("RightPanel").transform(), false);
    g.transform().set_localPosition(Vector3::new(-0.4, 1.0, 5.0));
    bannerSprite.set(pictures::load("Banner.png", 300.0));
    let april = EventUtility::isEnabled();
    if april { banner2Sprite.set(pictures::load("Banner2.png", 300.0)); }
    renderer.set(g.add::<SpriteRenderer>());
    renderer.get().set_sprite(if april { banner2Sprite.get() } else { bannerSprite.get() });

    let text = |name: &str, size: f32, y: f32| {
        let l = GameObject::named(name).add::<TextMeshPro>();
        l.set_alignment(TextAlignmentOptions::Center);
        l.set_fontSize(l.fontSize() * size);
        l.transform().SetParent(g.transform());
        l.transform().set_localPosition(Vector3::new(0.0, y, 0.0));
        l
    };
    text("credentialsTOR", 0.05, -1.25).set_text(format!("{}\n<size=30f%>\n</size>{BY}\n<size=30%>\n</size>{THANKS}", version()).as_str());
    let day = text("torMOTD", 0.04, -2.25);
    motdObject.set(day.gameObject());
    motdText.set(day);
    day.set_enableWordWrapping(true);
    day.get::<RectTransform>().set_sizeDelta(Vector2::new(5.2, 0.25));
    day.set_color(Color::new(1.0, 53.0 / 255.0, 31.0 / 255.0, 1.0));
    day.fontSharedMaterial().set_shaderKeywords(Arr::refs(&[Str::new("OUTLINE_ON")]));
    day.SetOutlineColor(WHITE.into());
    day.SetOutlineThickness(0.025);
}
/// loadMOTDs(): once, in the background.
pub fn load_messages() {
    il2::task::spawn(async {
        match kit::work(|| kit::http::get("https://raw.githubusercontent.com/TheOtherRolesAU/MOTD/main/motd.txt", "TheOtherRoles")).await {
            Ok(Ok(r)) if r.ok() => { let l = d::MOTD::motds.get(); for line in r.text().split('\n').filter(|l| !l.is_empty()) { l.add(&Str::new(line)); } }
            Ok(Ok(r)) => il2::warning!("message of the day: status {}", r.status),
            Ok(Err(e)) | Err(e) => il2::warning!("message of the day: {e}"),
        }
    });
}
patch! { MESSAGES = MainMenuManager::M_LateUpdate, (this: MainMenuManager); while { d::MOTD::motds.get().len() > 0 } postfix {
    use d::MOTD::*;
    let Some(label) = d::LogoPatch::motdText.get().live() else { return };
    let (all, at) = (motds.get(), currentIndex.get() as usize % motds.get().len());
    say(label, &all.get(at).to_string());
    // fade in and out:
    let left = timer.get();
    say_in(label, label.color().alpha(if all.len() == 1 { 1.0 } else { left.min(maxTimer.get() - left).clamp(0.0, 1.0) }));
    timer.set(left - engine::delta_time());
    if timer.get() <= 0.0 { timer.set(maxTimer.get()); currentIndex.set(((at + 1) % all.len()) as i32); }
} }

// ---------------------------------------------------------------------------------------------- the line at the top of the screen

/// The labels with the mode on the page of the lobby. Looked for twice a second until they are there, the search goes through the whole scene.
struct Labels { mode: Held<TextMeshPro>, title: Held<TextMeshPro>, next: Cell<f32> }
static LABELS: MainCell<Labels> = MainCell::new(Labels { mode: Held::new(TextMeshPro::NULL), title: Held::new(TextMeshPro::NULL), next: Cell::new(0.0) });
fn mode_of_lobby(text: &str) {
    if !LABELS.mode.get().alive() || !LABELS.mode.get().gameObject().activeInHierarchy() {
        let now = engine::real_time();
        if now < LABELS.next.get() { return; }
        LABELS.next.set(now + 0.5);
        let find = |name: &str| GameObject::Find(name).live();
        LABELS.mode.set(find("GameModeText").map_or(TextMeshPro::NULL, |g| g.get()));
        LABELS.title.set(find("ModeLabel").map_or(TextMeshPro::NULL, |g| g.get_in_children(false)));
    }
    if let Some(l) = LABELS.mode.get().live() {
        say(l, if !text.is_empty() { text } else if GameOptionsManager::Instance().currentGameOptions().GameMode() == GameModes::HideNSeek { "Van. HideNSeek" } else { "Classic" });
    }
    if let Some(l) = LABELS.title.get().live() { say(l, "Game Mode"); }
}
patch! { TOP = PingTracker::M_Update, (this: PingTracker); postfix {
    let (label, place) = (this.text(), this.get::<AspectPosition>());
    if label.alignment() != TextAlignmentOptions::Top { label.set_alignment(TextAlignmentOptions::Top); }
    if place.Alignment() != AspectPosition_EdgeAlignments::Top { place.set_Alignment(AspectPosition_EdgeAlignments::Top); }
    let ping = label.text().to_string();
    let (text, edge);
    if AmongUsClient::Instance().GameState() == InnerNetClient_GameStates::Started {
        let meeting = MeetingHud::Instance().alive();
        let mode = if d::HideNSeek::isHideNSeekGM.get() { "Hide 'N Seek" } else if HandleGuesser::isGuesserGm.get() { "Guesser" } else if d::PropHunt::isPropHuntGM.get() { "Prop Hunt" } else { "" };
        let mode = if mode.is_empty() { String::new() } else { cs(YELLOW, mode) + if meeting { " " } else { "\n" } };
        text = format!("{}\n{mode}{ping}", name());
        edge = Vector3::new(if meeting { 1.25 } else { 1.55 }, 0.15, 0.0);
    } else {
        let mode = match d::TORMapOptions::gameMode.get() { CustomGamemodes::HideNSeek => "Hide 'N Seek", CustomGamemodes::Guesser => "Guesser", CustomGamemodes::PropHunt => "Prop Hunt", _ => "" };
        text = format!("{}\n{BY_SHORT}\n {ping}", name());
        edge = Vector3::new(0.0, 0.1, 0.0);
        step!("mode of the lobby", mode_of_lobby(&if mode.is_empty() { String::new() } else { cs(YELLOW, mode) }));
    }
    label.set_text(text.as_str());
    if place.DistanceFromEdge() != edge { place.set_DistanceFromEdge(edge); }
    place.AdjustPosition();
} }

// ---------------------------------------------------------------------------------------------- servers
// The Other Roles took this part over from another project:
// Adapted from https://github.com/MoltenMods/Unify
// MIT License
// Copyright (c) 2021 Daemon
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

fn set_ip(v: &str) { il2::thunk!("set|BepInEx.Configuration.ConfigEntry{string}|Value" => (), &T::Ip() => &Managed, Str::new(v) => Str) }
fn set_port(v: u16) { il2::thunk!("set|BepInEx.Configuration.ConfigEntry{ushort}|Value" => (), &T::Port() => &Managed, v => u16) }
fn ip() -> String { il2::thunk!("get|BepInEx.Configuration.ConfigEntry{string}|Value" => Str, &T::Ip() => &Managed).to_string() }
fn port() -> String { il2::thunk!("get|BepInEx.Configuration.ConfigEntry{ushort}|Value" => u16, &T::Port() => &Managed).to_string() }

fn field(menu: RegionMenu, template: TextBoxTMP, name: &str, y: f32, limit: i32, text: fn() -> String, changed: fn(TextBoxTMP)) -> TextBoxTMP {
    let f = instantiate(template, menu.transform());
    f.gameObject().set_name(name);
    if let Some(a) = f.transform().FindChild("arrowEnter").live() { UObject::DestroyImmediate(a.gameObject()); }
    f.transform().set_localPosition(Vector3::new(3.225, y, -100.0));
    f.set_characterLimit(limit);
    f.set_ClearOnFocus(false);
    f.SetText(text().as_str(), "");
    // what the box writes itself at its start is gone after this
    lerp(menu, 0.1, move |_| if f.alive() { let t = text(); f.outputText().set_text(t.as_str()); f.SetText(t.as_str(), ""); });
    let change = Button_ButtonClickedEvent::new();
    f.set_OnEnter(change);
    f.set_OnChange(change);
    change.AddListener(unity_action(move || changed(f)));
    f.set_OnFocusLost(Button_ButtonClickedEvent::new());
    f.OnFocusLost().AddListener(unity_action(|| T::UpdateRegions()));
    f
}
own_fn! { pub fn opened = call RegionMenuOpenPatch::M_Postfix; (menu: RegionMenu) {
    use d::RegionMenuOpenPatch::*;
    let region = ServerManager::Instance().CurrentRegion();
    let custom = !region.0.is_null() && region.Name().is("Custom");
    for f in [&ipField, &portField] { if f.get().alive() { stay_shown(f.get().gameObject(), custom); } }
    // The correct button has a background, the other 2 dont
    let Some(template) = UObject::find_all::<JoinGameButton>(false).iter().map(|b| b.GameIdText()).find(|t| t.alive() && t.Background().alive()) else { return };
    if !ipField.get().alive() {
        let f = field(menu, template, "IpTextBox", -0.8, 30, ip, |f| set_ip(&f.text().to_string()));
        f.set_AllowSymbols(true);
        f.set_ForceUppercase(false);
        f.gameObject().SetActive(custom);
        ipField.set(f);
    }
    if !portField.get().alive() {
        let f = field(menu, template, "PortTextBox", -1.55, 5, port, |f| {
            let n = f.text().to_string().trim().parse::<u16>();
            if let Ok(n) = n { set_port(n); }
            f.outputText().set_color(if n.is_ok() { WHITE } else { RED });
        });
        f.gameObject().SetActive(custom);
        portField.set(f);
    }
    if !serverWarning.get().alive() {
        let g = GameObject::named("serverWarning");
        serverWarning.set(g);
        let l = g.add::<TextMeshPro>();
        l.set_fontSize(0.2);
        g.transform().set_position(Vector3::new(5.0, 1.0, -200.0));
        lerp(menu, 0.1, move |_| if l.alive() { say(l, &cs(RED, "Vanilla Servers Are Currently Not Compatible With TOR")); l.transform().set_position(Vector3::new(0.0, 1.0, -200.0)); });
    }
} }
patch! { REGIONS = RegionMenu::M_Open, (this: RegionMenu); postfix { opened(this); } }
patch! { CHOOSE = RegionMenu::M_ChooseOption, (this: RegionMenu, region: IRegionInfo); prefix {
    let all = ServerManager::Instance();
    if !region.Name().is("Custom") || all.CurrentRegion().Name().is("Custom") { return Run; }
    all.SetRegion(region);
    this.RegionText().set_text("Custom");
    for b in this.ButtonPool().activeChildren().iter() { let b = b.get::<ServerListButton>(); if b.alive() { b.SetSelected(b.Text().text().is("Custom")); } }
    this.Open();
    Skip
} }
