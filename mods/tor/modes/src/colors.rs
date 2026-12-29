//! CustomColors.cs: 24 more colours, their names and their order in the wardrobe.
use il2::meta::ClassRef;
use tor_rules::prelude::*;
use d::CustomColors::*;

/// The number of the first name in the texts of the game.
const NAMES: i32 = 50000;
const fn rgb(c: u32) -> Color32 { Color32 { r: (c >> 16) as u8, g: (c >> 8) as u8, b: c as u8, a: 255 } }
/// Name, colour, shadow, is it a light one. The first has the number 18.
const MORE: [(&str, u32, u32, bool); 24] = [
    ("Tamarind", 0x301C22, 0x1E0B10, true),
    ("Army", 0x272D1F, 0x0B1E18, false),
    ("Olive", 0x9A8C3D, 0x685F28, true),
    ("Turquoise", 0x1684B0, 0x0F5975, false),
    ("Mint", 0x6FC09C, 0x41946F, true),
    ("Lavender", 0xAD7EC9, 0x833ACB, true),
    ("Nougat", 0xA06538, 0x730F4E, false),
    ("Peach", 0xFFA477, 0xEE8064, true),
    ("Wasabi", 0x708F2E, 0x485C1D, false),
    ("Hot Pink", 0xFF3366, 0xE8003A, true),
    ("Petrol", 0x006369, 0x003D36, false),
    ("Lemon", 0xDBFD2F, 0x74E510, true),
    ("Signal\nOrange", 0xF74417, 0x9B2E0F, true),
    ("Teal", 0x25B8BF, 0x128986, true),
    ("Blurple", 0x3D2C8E, 0x190E5A, false),
    ("Sunrise", 0xFFCA19, 0xDB4442, true),
    ("Ice", 0xA8DFFF, 0x599FC8, true),
    ("Fuchsia", 0xA41181, 0x68034F, false), // Color Credit: LaikosVK
    ("Royal\nGreen", 0x095221, 0x002E08, false),
    ("Slime", 0xF4FFBC, 0xA7EF70, false),
    ("Navy", 0x092B77, 0x000D38, false),
    ("Darkness", 0x242728, 0x0A0A0A, false),
    ("Ocean", 0x379FDA, 0x3E5C9E, false),
    ("Sundown", 0xFCC264, 0xC56236, false),
];
static COLOR32: ClassRef = ClassRef::new("UnityEngine.CoreModule.dll\0", "UnityEngine\0", "Color32\0");
static STRING_NAMES: ClassRef = ClassRef::new("Assembly-CSharp.dll\0", "\0", "StringNames\0");

own_fn! { pub fn Load = call tor::CustomColors::M_Load; () {
    let (names, front, back) = (Palette::ColorNames(), Palette::PlayerColors(), Palette::ShadowColors());
    let first = front.len();
    for (i, (name, _, _, light)) in MORE.iter().enumerate() {
        ColorStrings.get().set(&(NAMES + i as i32), &Str::new(name));
        if *light { lighterColors.get().add(&((first + i) as i32)); }
    }
    let more = |old: Arr<Color32>, new: fn(&(&str, u32, u32, bool)) -> u32| Arr::values(COLOR32.get(), &[old.slice(), &MORE.iter().map(|m| rgb(new(m))).collect::<Vec<_>>()].concat());
    pickableColors.set((names.len() + MORE.len()) as u32); // Colors to show in Tab
    Palette::set_ColorNames(Arr::values(STRING_NAMES.get(), &[names.slice(), &(0..MORE.len() as i32).map(|i| StringNames(NAMES + i)).collect::<Vec<_>>()].concat()));
    Palette::set_PlayerColors(more(front, |m| m.1));
    Palette::set_ShadowColors(more(back, |m| m.2));
} }
patch! { NAME = TranslationController::M_GetString_StringNames_Array, (this: TranslationController, id: StringNames, parts: Arr<Obj>) -> (r: Str); prefix @LAST {
    if id.0 < NAMES { return Run; }
    match ColorStrings.get().get(&id.0) { Some(s) if !s.0.is_null() => { r = s; Skip } _ => Run }
} }
patch! { NOTE = ChatNotification::M_SetUp, (this: ChatNotification, sender: PlayerControl, text: Str); prefix {
    if ShipStatus::Instance().alive() && !d::TORMapOptions::ShowChatNotifications.get() { return Skip; }
    this.set_timeOnScreen(5.0);
    this.gameObject().SetActive(true);
    this.SetCosmetics(sender.Data());
    let id = this.player().ColorId() as usize;
    let (color, outline): (Color, Color) = if id < Palette::TextColors().len() && id < Palette::TextOutlineColors().len() { (Palette::TextColors().get(id).into(), Palette::TextOutlineColors().get(id).into()) } else {
        let c = Palette::PlayerColors().get(id);
        (c.into(), if c.r as u32 + c.g as u32 + c.b as u32 > 180 { Color::new(0.0, 0.0, 0.0, 1.0) } else { WHITE })
    };
    this.playerColorText().set_text(this.player().ColorBlindName());
    let name = sender.Data().PlayerName().to_string();
    this.playerNameText().set_text(format!("<color=#{}>{}", ColorUtility::ToHtmlStringRGB(color), if name.is_empty() { "..." } else { &name }).as_str());
    this.playerNameText().set_outlineColor(outline.into());
    this.chatText().set_text(text);
    Skip
} }
patch! { TAB = PlayerTab::M_OnEnable, (this: PlayerTab); postfix { // Replace instead
    const COLUMNS: usize = 7;
    let (chips, order) = (this.ColorChips().iter().collect::<Vec<_>>(), ORDER.get().to_vec());
    let size = |c: &ColorChip, by: f32| { let (t, s) = (c.transform(), c.transform().localScale()); t.set_localScale(Vector3::new(s.x * by, s.y * by, s.z * by)); };
    for (i, pos) in order.iter().enumerate() {
        let Some(chip) = usize::try_from(*pos).ok().and_then(|p| chips.get(p)) else { continue };
        let (row, column) = ((i / COLUMNS) as f32, (i % COLUMNS) as f32); // Dynamically do the positioning
        chip.transform().set_localPosition(Vector3::new(-0.975 + column * 0.5, 1.475 - row * 0.5, chip.transform().localPosition().z));
        size(chip, 0.76);
    }
    for chip in chips.iter().skip(order.len()) { // If number isn't in order, hide it
        size(chip, 0.0);
        chip.set_enabled(false);
        chip.Button().set_enabled(false);
        chip.Button().OnClick().RemoveAllListeners();
    }
} }
// Fix Potential issues with broken colors
patch! { PREFERENCES = LegacySaveManager::M_LoadPlayerPrefs, (again: bool); state (fresh: bool);
    prefix { fresh = !LegacySaveManager::loaded() || again; Run }
    postfix { if fresh && pickableColors.get() > 0 { LegacySaveManager::set_colorConfig(LegacySaveManager::colorConfig() % pickableColors.get()); } }
}
// Fix incorrect color assignment
patch! { CHECK = PlayerControl::M_CheckColor, (this: PlayerControl, color: u8); prefix {
    let taken = |c: u32| GameData::Instance().AllPlayers().iter().any(|p| !p.Disconnected() && p.PlayerId() != this.PlayerId() && p.DefaultOutfit().ColorId() == c as i32);
    let (mut c, pickable) = (color as u32, pickableColors.get());
    if taken(c) || c as usize >= Palette::PlayerColors().len() {
        for _ in 0..50 { if c < pickable && !taken(c) { break; } c = (c + 1) % pickable; }
    }
    this.RpcSetColor(c as u8);
    Skip
} }
