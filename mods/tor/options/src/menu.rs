//! The pages of the settings (CustomOptions.cs): for the host in the menu, for everybody in the pane of the lobby.
use tor_rules::prelude::*;
use crate::option::{self, all, same, text};
use tor::{CustomOption as Net, CustomOption_CustomOptionType as Kind};
use d::GameOptionsMenuStartPatch::{currentButtons, currentGOMs, currentTabs};
use d::LobbyViewSettingsPatch::{self as View, currentButtonTypes, gameModeChangedFlag};
use CustomOptionBody as Body;

/// The page with one line per role
const OVERVIEW: Kind = Kind(99);
/// Options of the Guesser role that mean nothing when guessing is the game mode
const ROLE_GUESSER: std::ops::RangeInclusive<i32> = 310..=318;
fn mode() -> CustomGamemodes { d::TORMapOptions::gameMode.get() }
fn kind(o: &Net) -> Kind { Body::of(o).r#type.get() }
fn off(o: &Net) -> bool { Body::of(o).selection.get() == 0 }
fn is_role(k: Kind) -> bool { matches!(k, Kind::Neutral | Kind::Crewmate | Kind::Impostor | Kind::Modifier) }
fn outlined(t: TextMeshPro) { t.set_outlineColor(WHITE.into()); t.set_outlineWidth(0.2); }
/// GameObject.Find(name)?.Destroy()
fn remove(name: &str) { if let Some(g) = GameObject::Find(name).live() { destroy(g); } }
fn move_by(t: Transform, by: Vector3) { t.set_localPosition(t.localPosition() + by); }
/// The label of a copied button keeps its new text against the translation, which sets the old one again.
fn label(owner: impl Is<UObject>, button: GameObject, s: &'static str) {
    lerp(owner, 2.0, move |_| if let Some(b) = button.live() { b.transform().FindChild("FontPlacer").get_in_children::<TextMeshPro>(false).set_text(s); });
}
/// OnClick of a copy without what the original did.
fn press(b: PassiveButton, f: impl Fn() + 'static) { b.OnClick().RemoveAllListeners(); b.OnClick().AddListener(unity_action(f)); }

// ---------------------------------------------------------------------------------------------- the menu of the host

patch! { TAB = GameSettingMenu::M_ChangeTab, (this: GameSettingMenu, tab: i32, preview: bool); postfix { if !preview { change_tab(tab); } } }
fn change_tab(tab: i32) {
    for t in currentTabs.get().to_vec() { if t.alive() { t.SetActive(false); } }
    let buttons = currentButtons.get().to_vec();
    for b in &buttons { b.SelectButton(false); }
    if tab > 2 {
        let at = tab as usize - 3;
        currentTabs.get().get(at).SetActive(true);
        buttons[at].SelectButton(true);
    }
}
patch! { MENU = GameSettingMenu::M_Start, (this: GameSettingMenu); postfix {
    for t in currentTabs.get().to_vec() { destroy(t); }
    for b in currentButtons.get().to_vec() { destroy(b); }
    currentTabs.set(new());
    currentButtons.set(new());
    currentGOMs.get().clear();
    if GameOptionsManager::Instance().currentGameOptions().GameMode() == GameModes::HideNSeek { return; }
    for name in ["What Is This?", "GamePresetButton", "RoleSettingsButton"] { remove(name); }
    this.ChangeTab(1, false);
    let pages: &[(&str, &str, Kind)] = match mode() {
        CustomGamemodes::Guesser => &[("TORSettings", "TOR Settings", Kind::General), ("GuesserSettings", "Guesser Settings", Kind::Guesser), ("ImpostorSettings", "Impostor Roles", Kind::Impostor),
            ("NeutralSettings", "Neutral Roles", Kind::Neutral), ("CrewmateSettings", "Crewmate Roles", Kind::Crewmate), ("ModifierSettings", "Modifiers", Kind::Modifier)],
        CustomGamemodes::Classic => &[("TORSettings", "TOR Settings", Kind::General), ("ImpostorSettings", "Impostor Roles", Kind::Impostor),
            ("NeutralSettings", "Neutral Roles", Kind::Neutral), ("CrewmateSettings", "Crewmate Roles", Kind::Crewmate), ("ModifierSettings", "Modifiers", Kind::Modifier)],
        CustomGamemodes::HideNSeek => &[("HideNSeekMain", "Hide 'N' Seek", Kind::HideNSeekMain), ("HideNSeekRoles", "Hide 'N' Seek Roles", Kind::HideNSeekRoles)],
        CustomGamemodes::PropHunt => &[("PropHunt", "Prop Hunt", Kind::PropHunt)],
        _ => &[],
    };
    for (i, (name, title, kind)) in pages.iter().enumerate() {
        createCustomButton(this, i as i32 + 3, Str::new(name), Str::new(title));
        createGameOptionsMenu(this, *kind, Str::new(name));
    }
    copy_and_paste(this);
} }
// One more button on the left side.
own_fn! { pub fn createCustomButton = call tor::GameOptionsMenuStartPatch::M_createCustomButton; (menu: GameSettingMenu, target: i32, name: Str, title: Str) {
    let first = GameObject::Find("GameSettingsButton");
    if target == 3 {
        let t = first.transform();
        move_by(t, Vector3::new(0.0, -0.85, 0.0));
        let s = t.localScale();
        t.set_localScale(Vector3::new(s.x * 0.75, s.y * 0.75, 0.0)); // Vector2.one * 0.75f has no depth
    }
    if GameObject::Find(name).alive() { return; }
    let b = instantiate(first, GameObject::Find("LeftPanel").transform());
    move_by(b.transform(), Vector3::new(0.0, 0.5 * (target - 2) as f32, 0.0));
    b.set_name(name);
    label(menu, b, title.to_string().leak());
    currentButtons.get().add(&plain(b, move || menu.ChangeTab(target, false)));
} }
/// A copied button that only does `f`.
fn plain(b: GameObject, f: impl Fn() + 'static) -> PassiveButton {
    let p = b.get::<PassiveButton>();
    press(p, f);
    p.OnMouseOut().RemoveAllListeners();
    p.OnMouseOver().RemoveAllListeners();
    p.SelectButton(false);
    p
}
own_fn! { pub fn createGameOptionsMenu = call tor::GameOptionsMenuStartPatch::M_createGameOptionsMenu; (menu: GameSettingMenu, kind: Kind, name: Str) {
    let first = GameObject::Find("GAME SETTINGS TAB");
    let tabs = currentTabs.get();
    for i in (0..tabs.len()).rev() { if !tabs.get(i).alive() { tabs.remove_at(i); } }
    let tab = instantiate(first, first.transform().parent());
    tab.set_name(name);
    let rows = tab.get::<GameOptionsMenu>();
    updateGameOptionsMenu(kind, rows);
    tabs.add(&tab);
    tab.SetActive(false);
    currentGOMs.get().set(&(kind.0 as u8), &rows);
} }
own_fn! { pub fn updateGameOptionsMenu = call tor::GameOptionsMenuStartPatch::M_updateGameOptionsMenu; (kind: Kind, menu: GameOptionsMenu) {
    for row in menu.Children().iter() { destroy(row); }
    let inner = menu.scrollBar().transform().FindChild("SliderInner");
    for i in (0..inner.childCount()).rev() { destroy(inner.GetChild(i).gameObject()); }
    menu.Children().clear();
    let guesser = mode() == CustomGamemodes::Guesser;
    let list: Vec<Net> = all().into_iter().filter(|x| self::kind(x) == kind && !(guesser && ROLE_GUESSER.contains(&Body::of(x).id.get()))).collect();
    fill(menu, &list);
} }
/// The page that is open, after a change: which rows there are depends on the choices.
pub fn redraw_open() {
    let Some(tab) = currentTabs.get().to_vec().into_iter().find(|t| t.alive() && t.active()) else { return };
    let Some(menu) = tab.get::<GameOptionsMenu>().live() else { return };
    let first = menu.Children().iter().next();
    let Some(o) = first.and_then(option::of_row) else { return };
    updateGameOptionsMenu(kind(&o), menu);
}
fn header(menu_origin: CategoryHeaderMasked, into: Transform, layer: i32, title: Str) -> CategoryHeaderMasked {
    let h = UObject::Instantiate_Object_Vector3_Quaternion_Transform(menu_origin, Vector3::ZERO, Quaternion::IDENTITY, into).cast::<CategoryHeaderMasked>();
    h.SetHeader(StringNames::ImpostorsCategory, layer);
    h.Title().set_text(title);
    outlined(h.Title());
    h
}
fn heading(b: &Body) -> Str { let h = b.heading.get(); if h.is_null() || h.is("") { b.name.get() } else { h } }
fn fill(menu: GameOptionsMenu, list: &[Net]) {
    let mut y = 1.5;
    let (into, mask) = (menu.settingsContainer(), menu.ButtonClickMask());
    let nothing = il2::delegate::action1(&C_ROW_CHANGED, |_: Obj| {});
    let layer = PlayerMaterial::MaskLayer();
    for o in list {
        let b = Body::of(o);
        let parent = b.parent.get();
        let title = heading(b);
        if b.isHeader.get() {
            let h = header(menu.categoryHeaderOrigin(), into, 20, title);
            h.transform().set_localScale(Vector3::new(0.63, 0.63, 0.63));
            h.transform().set_localPosition(Vector3::new(-0.903, y, -2.0));
            y -= 0.63;
        } else if !parent.is_null() {
            // hides options whose parent is switched off
            let (p, inverted) = (Body::of(&parent), b.invertedParent.get());
            if off(&parent) && !inverted || !p.parent.get().is_null() && off(&p.parent.get()) && !p.invertedParent.get() { continue; }
            if !off(&parent) && inverted { continue; }
        }
        let row = UObject::Instantiate_Object_Vector3_Quaternion_Transform(menu.stringOptionOrigin(), Vector3::ZERO, Quaternion::IDENTITY, into).cast::<StringOption>();
        row.transform().set_localPosition(Vector3::new(0.952, y, -2.0));
        row.SetClickMask(mask);
        for r in row.all_in_children::<SpriteRenderer>(true).iter() { r.material().SetInt_Int32_Int32(layer, 20); }
        for t in row.all_in_children::<TextMeshPro>(true).iter() { let m = t.fontMaterial(); m.SetFloat("_StencilComp", 3.0); m.SetFloat("_Stencil", 20.0); }
        row.set_OnValueChanged(nothing);
        let title = if b.isHeader.get() && b.heading.get().is("") && is_role(kind(o)) { Str::new("Spawn Chance") } else { b.name.get() };
        let t = row.TitleText();
        t.set_text(title);
        let long = title.units().len();
        if long > 25 { t.set_fontSize(if long > 40 { 2.0 } else { 2.2 }); }
        let at = b.selection.get();
        row.set_Value(at);
        row.set_oldValue(at);
        row.ValueText().set_text(text(o));
        b.optionBehaviour.set(row.up());
        menu.Children().add(row.up());
        y -= 0.45;
    }
    if y != 1.5 { menu.scrollBar().SetYBoundsMax(-y - 1.65); }
    let client = AmongUsClient::Instance();
    if client.alive() && !client.AmHost() { for row in menu.Children().iter() { row.SetAsPlayer(); } }
}
/// Not `Action`1`: an open generic class has no size, the delegate would be written over whatever lies behind it. The class is not looked at when
/// the game calls the delegate, so the one of UnityAction does.
static C_ROW_CHANGED: il2::meta::ClassRef = il2::meta::ClassRef::new("UnityEngine.CoreModule.dll\0", "UnityEngine.Events\0", "UnityAction\0");

fn copy_and_paste(menu: GameSettingMenu) {
    let template = GameObject::Find("PlayerOptionsMenu(Clone)").transform().Find("CloseButton").gameObject();
    let holder = GameObject::named("copyPasteButtonParent");
    holder.add::<SpriteRenderer>().set_sprite(pictures::load("CopyPasteBG.png", 175.0));
    holder.transform().SetParent_Transform_Boolean(template.transform().parent(), false);
    holder.transform().set_localPosition(template.transform().localPosition() + Vector3::new(-8.3, 0.73, -2.0));
    holder.set_layer(template.layer());
    holder.SetActive(true);
    let button = |x: f32, still: &str, lit: &str, act: fn() -> [Color; 2]| {
        let b = instantiate(template, holder.transform());
        b.transform().set_localPosition(Vector3::new(x, 0.02, -2.0));
        let inner = b.transform().GetChild(1);
        let (one, two) = (b.get_in_children::<SpriteRenderer>(false), inner.get::<SpriteRenderer>());
        one.set_sprite(pictures::load(still, 100.0));
        if x < 0.0 { inner.set_localPosition(Vector3::ZERO); }
        two.set_sprite(pictures::load(lit, 100.0));
        let p = b.get::<PassiveButton>();
        p.OnClick().RemoveAllListeners();
        p.set_OnClick(Button_ButtonClickedEvent::new());
        p.OnClick().AddListener(unity_action(move || {
            let [a, z] = act();
            one.set_color(a);
            two.set_color(z);
            lerp(menu, 1.0, move |p| if p > 0.95 { for r in [one, two] { if r.alive() { r.set_color(WHITE); } } });
        }));
    };
    const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);
    const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
    button(-0.3, "Copy.png", "CopyActive.png", || { option::copyToClipboard(); [GREEN; 2] });
    button(0.3, "Paste.png", "PasteActive.png", || [match option::pasteFromClipboard() { 3 => GREEN, 0 => RED, _ => YELLOW }; 2]);
}

// More tasks than the game allows
patch! { ROWS = GameOptionsMenu::M_CreateSettings, (this: GameOptionsMenu); postfix {
    if !this.gameObject().name().is("GAME SETTINGS TAB") { return; }
    for row in this.Children().iter() {
        let n = row.cast::<NumberOption>();
        if n.0.is_null() { continue; }
        let max = match n.intOptionName() { Int32OptionNames::NumCommonTasks => 4.0, Int32OptionNames::NumShortTasks => 23.0, Int32OptionNames::NumLongTasks => 15.0, _ => continue };
        n.set_ValidRange(FloatRange::new(0.0, max));
    }
} }

// ---------------------------------------------------------------------------------------------- a row

patch! { ROW_STARTS = StringOption::M_Initialize, (this: StringOption);
    prefix {
        crate::distance::fix_choice(this);
        let Some(o) = option::of_row(this) else { return Run };
        this.set_OnValueChanged(il2::delegate::action1(&C_ROW_CHANGED, |_: Obj| {}));
        let at = Body::of(&o).selection.get();
        this.set_Value(at);
        this.set_oldValue(at);
        this.ValueText().set_text(text(&o));
        Skip
    }
    postfix { crate::distance::add_choice(this); }
}
fn step(row: StringOption, by: i32) -> bool {
    let Some(o) = option::of_row(row) else { return false };
    option::updateSelection(o.clone(), Body::of(&o).selection.get() + by, true);
    true
}
patch! { MORE = StringOption::M_Increase, (this: StringOption); prefix { if step(this, 1) { Skip } else { Run } } }
patch! { LESS = StringOption::M_Decrease, (this: StringOption); prefix { if step(this, -1) { Skip } else { Run } } }

// ---------------------------------------------------------------------------------------------- the pane of the lobby

patch! { SHOWN = LobbyViewSettingsPane::M_SetTab, (this: LobbyViewSettingsPane); prefix { if this.currentTab().0 < 15 { change_view(this, this.currentTab()); Skip } else { Run } } }
patch! { VIEW = LobbyViewSettingsPane::M_ChangeTab, (this: LobbyViewSettingsPane, category: StringNames); postfix { change_view(this, category); } }
patch! { PANE = LobbyViewSettingsPane::M_Update, (this: LobbyViewSettingsPane); while { View::currentButtons.get().own().is_empty() } postfix { gameModeChangedFlag.set(true); View_start(this); } }
patch! { PANE_STARTS = LobbyViewSettingsPane::M_Awake, (this: LobbyViewSettingsPane); postfix { View_start(this); } }

own_fn! { pub fn change_view = call tor::LobbyViewSettingsPaneChangeTabPatch::M_Postfix; (pane: LobbyViewSettingsPane, category: StringNames) {
    let buttons = View::currentButtons.get().to_vec();
    for b in &buttons { b.SelectButton(false); }
    if category.0 > 20 { return; } // the pages of the game are texts of 3000 and more
    pane.taskTabButton().SelectButton(false);
    if category.0 > 2 {
        let at = category.0 as usize - 3;
        buttons[at].SelectButton(true);
        drawTab(pane, currentButtonTypes.get().get(at));
    }
} }
own_fn! { pub fn View_start = call tor::LobbyViewSettingsPatch::M_Postfix; (pane: LobbyViewSettingsPane) {
    for b in View::currentButtons.get().to_vec() { destroy(b); }
    View::currentButtons.get().clear();
    currentButtonTypes.get().clear();
    remove("RolesTabs");
    let t = GameObject::Find("OverviewTab").transform();
    if !gameModeChangedFlag.get() {
        let s = t.localScale();
        t.set_localScale(Vector3::new(0.5 * s.x, s.y, s.z));
        move_by(t, Vector3::new(-1.2, 0.0, 0.0));
    }
    let f = t.Find("FontPlacer");
    f.set_localScale(Vector3::new(1.35, 1.0, 1.0));
    f.set_localPosition(Vector3::new(-0.6, -0.1, 0.0));
    gameModeChangedFlag.set(false);
    let pages: &[(&str, &str, Kind)] = match mode() {
        CustomGamemodes::Guesser | CustomGamemodes::Classic => &[("TORSettings", "TOR Settings", Kind::General), ("RoleOverview", "Role Overview", OVERVIEW), ("ImpostorSettings", "Impostor Roles", Kind::Impostor),
            ("NeutralSettings", "Neutral Roles", Kind::Neutral), ("CrewmateSettings", "Crewmate Roles", Kind::Crewmate), ("ModifierSettings", "Modifiers", Kind::Modifier)],
        CustomGamemodes::HideNSeek => &[("HideNSeekMain", "Hide 'N' Seek", Kind::HideNSeekMain), ("HideNSeekRoles", "Hide 'N' Seek Roles", Kind::HideNSeekRoles)],
        CustomGamemodes::PropHunt => &[("PropHunt", "Prop Hunt", Kind::PropHunt)],
        _ => &[],
    };
    for (i, (name, title, kind)) in pages.iter().enumerate() { view_button(pane, i as i32 + 3, Str::new(name), Str::new(title), *kind); }
} }
own_fn! { pub fn view_button = call tor::LobbyViewSettingsPatch::M_createCustomButton; (pane: LobbyViewSettingsPane, target: i32, name: Str, title: Str, kind: Kind) {
    let first = GameObject::Find("OverviewTab");
    let name = format!("View{name}");
    if GameObject::Find(&*name).alive() { return; }
    let b = instantiate(first, first.transform().parent());
    move_by(b.transform(), Vector3::new(1.75 * (target - 2) as f32, 0.0, 0.0));
    b.set_name(&*name);
    label(pane, b, title.to_string().leak());
    View::currentButtons.get().add(&plain(b, move || pane.ChangeTab(StringNames(target))));
    currentButtonTypes.get().add(&kind);
} }

/// Which options are on a page of the pane.
fn listed(page: Kind) -> Vec<Net> {
    let every = all();
    let mut list: Vec<Net>;
    if page == OVERVIEW {
        list = [Kind::Impostor, Kind::Neutral, Kind::Crewmate, Kind::Modifier].iter().flat_map(|k| every.iter().filter(|x| kind(x) == *k && Body::of(x).isHeader.get()).cloned().collect::<Vec<_>>()).collect();
        for x in &every {
            let b = Body::of(x);
            if b.parent.get().is_null() || off(&b.parent.get()) { continue; }
            let behind = match b.id.get() { 103 => &o::sheriffSpawnRate, 224 => &o::jackalSpawnRate, 358 => &o::lawyerSpawnRate, _ => continue }; // Deputy, Sidekick, Prosecutor
            let at = list.iter().position(|y| same(y, behind)).map_or(0, |i| i + 1);
            list.insert(at, x.clone());
        }
    } else { list = every.into_iter().filter(|x| kind(x) == page || kind(x) == Kind::Guesser && page == Kind::General).collect(); }
    if mode() == CustomGamemodes::Guesser { list.retain(|x| !ROLE_GUESSER.contains(&Body::of(x).id.get())); }
    list
}
own_fn! { pub fn drawTab = call tor::LobbyViewSettingsPatch::M_drawTab; (pane: LobbyViewSettingsPane, page: Kind) {
    let info = pane.settingsInfo();
    for g in info.iter() { destroy(g); }
    info.clear();
    let over = page == OVERVIEW;
    let into = pane.settingsContainer();
    let (mut y, mut i, mut singles, mut headers, mut lines) = (1.44f32, 0, 1, 0, 0);
    let mut last = Kind::Modifier;
    for x in listed(page) {
        let b = Body::of(&x);
        let (k, parent) = (kind(&x), b.parent.get());
        if b.isHeader.get() && !over || over && last != k {
            last = k;
            if i != 0 { y -= 0.85; }
            if i % 2 != 0 { singles += 1; }
            headers += 1;
            let h = instantiate_free(pane.categoryHeaderOrigin());
            h.SetHeader(StringNames::ImpostorsCategory, 61);
            h.Title().set_text(if over { Str::new(match k { Kind::Impostor => "Impostor Roles", Kind::Neutral => "Neutral Roles", Kind::Crewmate => "Crewmate Roles", _ => "Modifiers" }) } else { heading(b) });
            outlined(h.Title());
            h.transform().SetParent(into);
            h.transform().set_localScale(Vector3::new(1.0, 1.0, 1.0));
            h.transform().set_localPosition(Vector3::new(-9.77, y, -2.0));
            info.add(h.gameObject());
            y -= 1.05;
            i = 0;
        } else if !parent.is_null() && (off(&parent) || !Body::of(&parent).parent.get().is_null() && off(&Body::of(&parent).parent.get())) { continue; }
        if [&o::crewmateRolesCountMax, &o::neutralRolesCountMax, &o::impostorRolesCountMax, &o::modifiersCountMax, &o::crewmateRolesFill].iter().any(|y| same(&x, y)) { continue; }

        let p = instantiate_free(pane.infoPanelOrigin());
        p.transform().SetParent(into);
        p.transform().set_localScale(Vector3::new(1.0, 1.0, 1.0));
        let left = i % 2 == 0;
        if left { lines += 1; if i > 0 { y -= 0.85; } }
        p.transform().set_localPosition(Vector3::new(if left { -8.95 } else { -3.0 }, y, -2.0));
        let (name, value) = match counts(&x) { Some((n, v)) => (Str::new(n), Str::new(&v)), None => (b.name.get(), text(&x)) };
        p.SetInfo(StringNames::ImpostorsCategory, value, 61);
        p.titleText().set_text(if b.isHeader.get() && !over && b.heading.get().is("") && is_role(k) { Str::new("Spawn Chance") } else { name });
        if over {
            outlined(p.titleText());
            if k == Kind::Modifier { let more = crate::overlay::buildModifierExtras(x.clone()); if !more.is("") { p.settingText().set_text(format!("{}{more}", p.settingText().text())); } }
        }
        info.add(p.gameObject());
        i += 1;
    }
    let (headers, lines) = (headers as f32, lines as f32);
    let spacing = (headers * 1.05 + lines * 0.85) / (headers + lines) * 1.01;
    pane.scrollBar().CalculateAndSetYBounds((info.len() as i32 + singles * 2) as f32 + headers, 2.0, 5.0, spacing);
} }
/// The four pairs of a smallest and a largest number are one line: what it is called and what it says.
pub fn counts(x: &Net) -> Option<(&'static str, String)> {
    let show = |min: i32, max: i32| { let min = min.min(max); if min == max { max.to_string() } else { format!("{min} - {max}") } };
    let imps = || GameOptionsManager::Instance().currentGameOptions().NumImpostors();
    Some(if same(x, &o::crewmateRolesCountMin) {
        ("Crewmate Roles", if o::crewmateRolesFill.on() {
            let crew = PlayerControl::AllPlayerControls().len() as i32 - imps();
            let most = o::neutralRolesCountMax.pick();
            let least = o::neutralRolesCountMin.pick().min(most);
            format!("Fill: {}", show((crew - most).max(0), (crew - least).max(0)))
        } else { show(o::crewmateRolesCountMin.pick(), o::crewmateRolesCountMax.pick()) })
    } else if same(x, &o::neutralRolesCountMin) { ("Neutral Roles", show(o::neutralRolesCountMin.pick(), o::neutralRolesCountMax.pick())) }
    else if same(x, &o::impostorRolesCountMin) { ("Impostor Roles", show(o::impostorRolesCountMin.pick(), o::impostorRolesCountMax.pick().min(imps()))) }
    else if same(x, &o::modifiersCountMin) { ("Modifiers", show(o::modifiersCountMin.pick(), o::modifiersCountMax.pick())) }
    else { return None })
}
