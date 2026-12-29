//! CustomOption (CustomOptions.cs): one setting of the lobby, the presets, the way to the others and through the clipboard.
use tor_rules::prelude::*;
use crate::{config, menu};
use own::Value;
use tor::{CustomOption as Net, CustomOption_CustomOptionType as Kind};
use d::CustomOption::{options, preset, vanillaSettings};
use CustomOptionBody as Body;

/// Every option, in the order they were made.
pub fn all() -> Vec<Net> { options.get().own().to_vec() }
pub fn by_id(id: i32) -> Option<Net> { options.get().own().find(|x| Body::of(x).id.get() == id) }
/// The option whose row in the menu this is.
pub fn of_row(row: impl Is<OptionBehaviour>) -> Option<Net> { let row = row.up(); options.get().own().find(|x| Body::of(x).optionBehaviour.get() == row) }
pub fn same(a: &Net, b: &Var<Net>) -> bool { a.same(&b.get()) }

// ---------------------------------------------------------------------------------------------- the values

/// Between the digits of a number as .NET writes it for the language of the computer.
fn point() -> char {
    static POINT: MainCell<Cell<char>> = MainCell::new(Cell::new('\0'));
    if POINT.get() == '\0' {
        let f = il2::thunk!("sget|System.Globalization.NumberFormatInfo|CurrentInfo" => Managed);
        POINT.set(il2::thunk!("get|System.Globalization.NumberFormatInfo|NumberDecimalSeparator" => Str, &f => &Managed).to_string().chars().next().unwrap_or('.'));
    }
    POINT.get()
}
fn number(f: f32) -> String { let s = f.to_string(); if point() == '.' { s } else { s.replace('.', &point().to_string()) } }
/// selections[i].ToString()
pub fn text_at(o: &Net, i: i32) -> Str {
    let list = Body::of(o).selections.get();
    let v = list.own().get(i as usize);
    match own::value(&v) { Some(Value::Text(s)) => s.get(), Some(Value::Float(f)) => Str::new(&number(*f)), _ => Str::new(&v.show()) }
}
/// What is chosen now, as a text.
pub fn text(o: &Net) -> Str { text_at(o, Body::of(o).selection.get()) }
/// The choices as they are kept: a list of .NET becomes one of ours.
fn ours(list: &Array_Managed) -> Array_Managed {
    if own::is(&list.0) { return list.clone(); }
    Array_Managed::made(list.to_vec().iter().map(|v| if let Some(s) = v.as_text() { Value::text(Str::new(&s)) } else if let Some(f) = v.as_float() { Value::Float(f).object() } else if let Some(i) = v.as_int() { Value::Int(i).object() } else { v.clone() }))
}
/// object.Equals for texts and numbers
fn equal(a: &Managed, b: &Managed) -> bool { match (a.as_text(), b.as_text()) { (Some(x), Some(y)) => x == y, (None, None) => a.as_float().map_or(a.same(b), |x| b.as_float() == Some(x)), _ => false } }

// ---------------------------------------------------------------------------------------------- making one

fn make(id: i32, kind: Kind, name: Str, choices: Array_Managed, default: i32, parent: Net, header: bool, change: Managed, heading: Str, inverted: bool) -> Net {
    let b = Body::default();
    b.id.set(id);
    b.name.set(if parent.is_null() { name } else { Str::new(&format!("- {name}")) });
    b.parent.set(parent);
    b.isHeader.set(header);
    b.r#type.set(kind);
    b.onChange.set(change);
    b.heading.set(heading);
    b.invertedParent.set(inverted);
    b.defaultSelection.set(default);
    if id != 0 {
        let e = config::option(id, default);
        b.selection.set(config::int_of(&e).min(choices.own().len() as i32 - 1).max(0));
        b.entry.set(e);
    }
    b.selections.set(choices);
    let o = b.make();
    options.get().own().push(o.clone());
    o
}
own_fn! { pub fn new_option = new "TheOtherRoles.CustomOption|int,TheOtherRoles.CustomOption+CustomOptionType,string,System.Object[],System.Object,TheOtherRoles.CustomOption,bool,System.Action,string,bool";
    (id: i32, kind: Kind, name: Str, selections: Array_Managed, default: Managed, parent: Net, isHeader: bool, onChange: Managed, heading: Str, invertedParent: bool) -> Net {
    let list = ours(&selections);
    let at = list.own().to_vec().iter().position(|v| equal(v, &default)).unwrap_or(0) as i32;
    make(id, kind, name, list, at, parent, isHeader, onChange, heading, invertedParent)
} }
/// The texts of a list as the choices of an option. The same list gives the same choices again: about 60 options have the ten rates.
fn choices(list: &Array_Str) -> Array_Managed {
    static LAST: MainCell<RefCell<Vec<(Array_Str, Array_Managed)>>> = MainCell::new(RefCell::new(Vec::new()));
    if let Some(x) = LAST.borrow().iter().find(|x| x.0.same(list)) { return x.1.clone(); }
    let made = Array_Managed::made(list.to_vec().into_iter().map(Value::text));
    let shared = list.same(&o::rates.get()) || list.same(&o::ratesModifier.get());
    if shared { LAST.borrow_mut().push((list.clone(), made.clone())); }
    made
}
own_fn! { pub fn create_choice = call Net::M_Create; (id: i32, kind: Kind, name: Str, selections: Array_Str, parent: Net, isHeader: bool, onChange: Managed, heading: Str, invertedParent: bool) -> Net {
    let at = selections.to_vec().iter().position(|s| s.is("")).unwrap_or(0) as i32;
    make(id, kind, name, choices(&selections), at, parent, isHeader, onChange, heading, invertedParent)
} }
own_fn! { pub fn create_number = call Net::M_Create_Int32_CustomOptionType_String_Single_Single_Single_Single_CustomOption_Boolean_Action_String_Boolean;
    (id: i32, kind: Kind, name: Str, default: f32, min: f32, max: f32, step: f32, parent: Net, isHeader: bool, onChange: Managed, heading: Str, invertedParent: bool) -> Net {
    // added up like this in the original: the values are the same to the last bit
    let mut all = Vec::new();
    let mut s = min;
    while s <= max { all.push(s); s += step; }
    let at = all.iter().position(|v| *v == default).unwrap_or(0) as i32;
    make(id, kind, name, Array_Managed::made(all.into_iter().map(|v| Value::Float(v).object())), at, parent, isHeader, onChange, heading, invertedParent)
} }
own_fn! { pub fn create_switch = call Net::M_Create_Int32_CustomOptionType_String_Boolean_CustomOption_Boolean_Action_String_Boolean;
    (id: i32, kind: Kind, name: Str, default: bool, parent: Net, isHeader: bool, onChange: Managed, heading: Str, invertedParent: bool) -> Net {
    static BOTH: MainCell<RefCell<Vec<Managed>>> = MainCell::new(RefCell::new(Vec::new()));
    if BOTH.borrow().is_empty() { *BOTH.borrow_mut() = vec![Value::text(Str::new("Off")), Value::text(Str::new("On"))]; }
    make(id, kind, name, Array_Managed::made(BOTH.borrow().iter().cloned()), default as i32, parent, isHeader, onChange, heading, invertedParent)
} }

// ---------------------------------------------------------------------------------------------- reading and choosing

own_fn! { pub fn getSelection = call Net::M_getSelection; (this: Net) -> i32 { Body::of(&this).selection.get() } }
own_fn! { pub fn getBool = call Net::M_getBool; (this: Net) -> bool { Body::of(&this).selection.get() > 0 } }
own_fn! { pub fn getFloat = call Net::M_getFloat; (this: Net) -> f32 { float_of(&this) } }
own_fn! { pub fn getQuantity = call Net::M_getQuantity; (this: Net) -> i32 { Body::of(&this).selection.get() + 1 } }

/// The row in the menu shows what is chosen now.
fn show(b: &Body, o: &Net) -> bool {
    let row = b.optionBehaviour.get();
    let Some(row) = row.live().map(|r| r.cast::<StringOption>()).filter(|r| r.alive()) else { return false };
    let at = b.selection.get();
    row.set_Value(at);
    row.set_oldValue(at);
    row.ValueText().set_text(text(o));
    true
}
own_fn! { pub fn updateSelection = call Net::M_updateSelection; (this: Net, newSelection: i32, notifyUsers: bool) {
    let b = Body::of(&this);
    let n = b.selections.get().own().len() as i32;
    let to = ((newSelection + n) % n).min(n - 1).max(0);
    let client = AmongUsClient::Instance();
    if client.alive() && client.AmClient() && notifyUsers && b.selection.get() != to {
        HudManager::Instance().Notifier().AddSettingsChangeMessage(StringNames(b.id.get() + 6000), text_at(&this, to), false, RoleTypes::Crewmate);
        b.selection.set(to);
        let _ = guard(|| if GameStartManager::InstanceExists() && GameStartManager::InstanceRaw().alive() && GameStartManager::InstanceRaw().LobbyInfoPane().alive() {
            let pane = GameStartManager::InstanceRaw().LobbyInfoPane().LobbyViewSettingsPane();
            if pane.alive() && pane.gameObject().activeSelf() { menu::change_view(pane, pane.currentTab()); }
        });
    }
    b.selection.set(to);
    let _ = guard(|| own::call(&b.onChange.get()));

    let host = client.alive() && client.AmHost();
    let shares = host && me().alive();
    let id = b.id.get();
    if show(b, &this) {
        if shares {
            if id == 0 && to != preset.get() { switchPreset(to); ShareOptionSelections(); }
            else if !b.entry.get().is_null() { config::set_int(&b.entry.get(), to); ShareOptionChange(id as u32); }
        }
    } else if id == 0 && shares { switchPreset(to); ShareOptionSelections(); } // the preset of a random map, without the menu
    if host { menu::redraw_open(); }
} }

// ---------------------------------------------------------------------------------------------- presets

own_fn! { pub fn switchPreset = call Net::M_switchPreset; (newPreset: i32) {
    saveVanillaOptions();
    preset.set(newPreset);
    vanillaSettings.set(config::text(&format!("Preset{newPreset}"), "GameOptions", ""));
    loadVanillaOptions();
    config::saved_once(|| for o in all() {
        let b = Body::of(&o);
        if b.id.get() == 0 { continue; }
        let e = config::option(b.id.get(), b.defaultSelection.get());
        b.selection.set(config::int_of(&e).min(b.selections.get().own().len() as i32 - 1).max(0));
        b.entry.set(e);
        show(b, &o);
    });
    // also the tabs in the background
    let client = AmongUsClient::Instance();
    if client.alive() && client.AmHost() { for (kind, tab) in d::GameOptionsMenuStartPatch::currentGOMs.get().to_vec() { if tab.alive() { menu::updateGameOptionsMenu(Kind(kind as i32), tab); } } }
} }
own_fn! { pub fn saveVanillaOptions = call Net::M_saveVanillaOptions; () {
    let data = GameOptionsManager::Instance().gameOptionsFactory().ToBytes(GameManager::Instance().LogicOptions().currentGameOptions(), false);
    config::set_text(&vanillaSettings.get(), &config::base64(data.slice()));
} }
own_fn! { pub fn loadVanillaOptions = call Net::M_loadVanillaOptions; () -> bool {
    let s = config::text_of(&vanillaSettings.get()).to_string();
    if s.is_empty() { return false; }
    let all = GameOptionsManager::Instance();
    let made = all.gameOptionsFactory().FromBytes(bytes(&config::from_base64(&s).expect("the options of the game are no Base64")));
    if made.Version() < 8 { il2::log::info("tried to paste old settings, not doing this!"); return false; }
    all.set_GameHostOptions(made);
    all.set_CurrentGameOptions(all.GameHostOptions());
    let logic = GameManager::Instance().LogicOptions();
    logic.SetGameOptions(all.CurrentGameOptions());
    logic.SyncOptions();
    true
} }

// ---------------------------------------------------------------------------------------------- to the others

own_fn! { pub fn ShareOptionChange = call Net::M_ShareOptionChange; (optionId: u32) {
    let Some(o) = by_id(optionId as i32) else { return };
    send(CustomRPC::ShareOptions, |w| { w.Write_Byte(1); w.WritePacked_UInt32(optionId); w.WritePacked_UInt32(Body::of(&o).selection.get() as u32); });
} }
own_fn! { pub fn ShareOptionSelections = call Net::M_ShareOptionSelections; () {
    if PlayerControl::AllPlayerControls().len() <= 1 || !AmongUsClient::Instance().AmHost() && !me().alive() { return; }
    for part in all().chunks(200) { // takes less than 3 bytes per option on average
        send(CustomRPC::ShareOptions, |w| {
            w.Write_Byte(part.len() as u8);
            for o in part { let b = Body::of(o); w.WritePacked_UInt32(b.id.get() as u32); w.WritePacked_UInt32(b.selection.get() as u32); }
        });
    }
} }
patch! { SYNCED = PlayerControl::M_RpcSyncSettings, (this: PlayerControl, data: Arr<u8>); postfix { saveVanillaOptions(); } }
patch! { SPAWNED = PlayerPhysics::M_CoSpawnPlayer, (this: PlayerPhysics, lobby: LobbyBehaviour) -> (steps: Obj); postfix {
    joined();
} }
own_fn! { fn joined = call "TheOtherRoles.AmongUsClientOnPlayerJoinedPatch|Postfix|"; () {
    if me().alive() && AmongUsClient::Instance().AmHost() { GameManager::Instance().LogicOptions().SyncOptions(); ShareOptionSelections(); }
} }

// ---------------------------------------------------------------------------------------------- as a text

// Per option its choice, +128 when its number follows on the one before, otherwise the number behind it.
own_fn! { pub fn serializeOptions = call Net::M_serializeOptions; () -> Array_u8 {
    let mut list: Vec<(i32, i32)> = all().iter().map(|o| { let b = Body::of(o); (b.id.get(), b.selection.get()) }).filter(|x| x.0 != 0).collect();
    list.sort_by_key(|x| x.0);
    let mut out = Vec::with_capacity(list.len() * 2);
    let mut last = -1;
    for (id, at) in list {
        let next = last + 1 == id;
        last = id;
        out.push((at + if next { 128 } else { 0 }) as u8);
        if !next { out.extend_from_slice(&(id as u16).to_le_bytes()); }
    }
    Array_u8::of(&out)
} }
own_fn! { pub fn deserializeOptions = call Net::M_deserializeOptions; (inputValues: Array_u8) -> i32 {
    let data = inputValues.to_vec();
    let (mut at, mut last, mut applied, mut errors) = (0, -1i32, false, 0);
    config::saved_once(|| while at < data.len() {
        let mut to = data[at] as i32;
        at += 1;
        let id = if to >= 128 { to -= 128; last + 1 } else if at + 2 <= data.len() { at += 2; u16::from_le_bytes([data[at - 2], data[at - 1]]) as i32 } else { errors += 1; break };
        if id == 0 { continue; }
        last = id;
        let Some(o) = by_id(id) else { il2::warning!("id:{id}: while deserializing - tried to paste invalid settings!"); errors += 1; continue };
        let b = Body::of(&o);
        let e = config::option(id, b.defaultSelection.get());
        // the original keeps a choice that this version does not have, and forgets all of them at the next start
        let to = to.min(b.selections.get().own().len() as i32 - 1);
        config::set_int(&e, to);
        b.entry.set(e);
        b.selection.set(to);
        show(b, &o);
        applied = true;
    });
    applied as i32 + (errors == 0) as i32
} }
own_fn! { pub fn copyToClipboard = call Net::M_copyToClipboard; () {
    GUIUtility::set_systemCopyBuffer(format!("{}!{}!{}", TheOtherRolesPlugin::VersionString, config::base64(&serializeOptions().to_vec()), config::text_of(&vanillaSettings.get())));
} }
own_fn! { pub fn pasteFromClipboard = call Net::M_pasteFromClipboard; () -> i32 {
    let all = tor::text(GUIUtility::systemCopyBuffer());
    let (mut ours, mut game) = (0, false);
    let chat = |s: String| HudManager::Instance().Chat().AddChat(me(), s, true);
    let done = guard(|| {
        let parts: Vec<&str> = all.split('!').collect();
        let [from, tor, vanilla, ..] = parts[..] else { panic!("three parts are expected") };
        let from = config::version(from).expect("no version in front");
        ours = deserializeOptions(Array_u8::of(&config::from_base64(tor).expect("no Base64")));
        ShareOptionSelections();
        if from < [4, 6, 0, -1] { chat("Host Info: Pasting vanilla settings failed, TOR Options applied!".into()); } else {
            config::set_text(&vanillaSettings.get(), vanilla);
            game = loadVanillaOptions();
        }
    });
    if let Err(e) = done {
        il2::warning!("{e}: tried to paste invalid settings!\n{all}");
        let start: String = if all.encode_utf16().count() > 2 { all.chars().take(3).collect() } else { "(empty clipboard) ".into() };
        chat(format!("Host Info: You tried to paste invalid settings: \"{start}...\""));
        SoundEffectsManager::Load();
        sound("fail");
    }
    game as i32 + ours
} }

il2::on_test! { "toropt" => |a| { // toropt <id> <choice>: any option, without a word to the others; toropt share: the host sends all of them
    if a.first() == Some(&"share") { ShareOptionSelections(); return "sent".into(); }
    let (Some(o), Some(to)) = (a.first().and_then(|i| i.parse().ok()).and_then(by_id), a.get(1).and_then(|n| n.parse().ok())) else { return "toropt <id> <choice>, no such option".into() };
    Body::of(&o).selection.set(to);
    format!("{} is {}", a[0], Body::of(&o).selection.get())
}; }
