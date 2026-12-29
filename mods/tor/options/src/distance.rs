//! A fourth kill distance, "Very Short" (AddToKillDistanceSetting in CustomOptions.cs), and the names of our options for the game (GetStringPatch.cs).
use tor_rules::prelude::*;
use tor::AddToKillDistanceSetting as Net;

const VERY_SHORT: StringNames = StringNames(49999);
/// From here on the texts of the game are ours: 6000 and the number of the option.
const OURS: i32 = 6000;
static C_STRING_NAMES: il2::meta::ClassRef = il2::meta::ClassRef::new("Assembly-CSharp.dll\0", "\0", "StringNames\0");

own_fn! { pub fn add = call Net::M_addKillDistance; () {
    GameOptionsData::set_KillDistances(floats(&[0.5, 1.0, 1.8, 2.5]));
    GameOptionsData::set_KillDistanceStrings(Arr::refs(&["Very Short", "Short", "Medium", "Long"].map(Str::new)));
} }
/// The game knows three distances and takes the fourth for broken options.
fn valid(max_players: i32, impostors: i32, distance: i32, speed: f32, expected: i32) -> bool {
    max_players <= expected && (1..=3).contains(&impostors) && distance >= 0 && (distance as usize) < GameOptionsData::KillDistances().len() && speed > 0.0 && speed <= 3.0
}
patch! { OLD_OPTIONS = GameOptionsData::M_AreInvalid, (this: GameOptionsData, expected: i32) -> (broken: bool); prefix {
    if valid(this.MaxPlayers(), this.NumImpostors(), this.KillDistance(), this.PlayerSpeedMod(), expected) { broken = false; Skip } else { Run }
} }
patch! { OPTIONS_7 = NormalGameOptionsV07::M_AreInvalid, (this: NormalGameOptionsV07, expected: i32) -> (broken: bool); prefix {
    if valid(this.MaxPlayers(), this.NumImpostors(), this.KillDistance(), this.PlayerSpeedMod(), expected) { broken = false; Skip } else { Run }
} }
// Before the row in the menu is filled: "Long" would be behind the end of the three.
own_fn! { pub fn fix_choice = call Net::M_Prefix; (row: StringOption) {
    if row.Title() == StringNames::GameKillDistance && row.Value() == 3 {
        row.set_Value(1);
        GameOptionsManager::Instance().currentNormalGameOptions().set_KillDistance(1);
        GameManager::Instance().LogicOptions().SyncOptions();
    }
} }
own_fn! { pub fn add_choice = call Net::M_Postfix; (row: StringOption) {
    if row.Title() == StringNames::GameKillDistance && row.Values().len() == 3 {
        row.set_Values(Arr::values(C_STRING_NAMES.get(), &[VERY_SHORT, StringNames::SettingShort, StringNames::SettingMedium, StringNames::SettingLong]));
    }
} }
patch! { IN_THE_LIST = IGameOptionsExtensions::M_AppendItem_StringBuilder_StringNames_String, (list: Obj, name: StringNames, value: Str); prefix {
    if name == StringNames::GameKillDistance {
        let all = GameOptionsManager::Instance();
        let at = if all.currentGameMode() == GameModes::Normal { all.currentNormalGameOptions().KillDistance() } else { all.currentHideNSeekGameOptions().KillDistance() };
        value = GameOptionsData::KillDistanceStrings().get(at as usize);
    }
    Run
} }
patch! { IN_THE_PANE = StringGameSetting::M_GetValueString, (this: StringGameSetting, value: f32) -> (text: Str); prefix {
    if this.OptionName() != Int32OptionNames::KillDistance { return Run; }
    text = GameOptionsData::KillDistanceStrings().get(value as usize);
    Skip
} }

// False: the text is one of ours. The mods ask here as well.
own_fn! { pub fn not_ours = call "TheOtherRoles.Patches.GetStringPatch|Prefix|TranslationController,StringNames,string&"; (controller: TranslationController, id: StringNames, text: Str) -> bool { id.0 < OURS } }
patch! { NAMES = TranslationController::M_GetString_StringNames_Array, (this: TranslationController, id: StringNames, parts: Arr<Obj>) -> (result: Str); prefix {
    if id.0 < OURS { return Run; }
    if id == VERY_SHORT { result = Str::new("Very Short"); return Skip; }
    if not_ours(this, id, Str::NULL) { return Run; }
    let Some(o) = crate::option::by_id(id.0 - OURS) else { return Run }; // the colours have numbers up here as well
    result = CustomOptionBody::of(&o).name.get();
    Skip
} }
