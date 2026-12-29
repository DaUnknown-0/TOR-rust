//! SubmergedCompatibility.cs: the map of the mod Submerged, when it is installed. The original gets at it by reflection, we by the names of its members.
use tor::SubmergedCompatibility as Net;
use tor_rules::prelude::*;

il2::own_statics! { in tor_data::names; pub mod state = "TheOtherRoles.SubmergedCompatibility" {
    Loaded: bool = false,
    LoadedExternally: bool = false,
    IsSubmerged: bool = false,
    SubmarineStatus: MonoBehaviour = MonoBehaviour::NULL,
} }
use self::state::{IsSubmerged, Loaded, LoadedExternally, SubmarineStatus};
/// Submerged gives the oxygen system the number 130.
const OXYGEN: SystemTypes = SystemTypes(130);
const REPAIR: u8 = 64;

own_fn! { pub fn Initialize = call Net::M_Initialize; () {
    let loader = il2::thunk!("sget|BepInEx.Unity.IL2CPP.IL2CPPChainloader|Instance" => Managed);
    let plugins = il2::thunk!("get|BepInEx.Bootstrap.BaseChainloader{BepInEx.Unity.IL2CPP.BasePlugin}|Plugins" => Managed, &loader => &Managed);
    if !il2::thunk!("call|System.Collections.Generic.Dictionary{string,BepInEx.PluginInfo}|ContainsKey|string" => bool, &plugins => &Managed, Str::new(Net::SUBMERGED_GUID) => Str) { return; }
    let task = il2::thunk!("sget|Submerged.Enums.CustomTaskTypes|RetrieveOxygenMask" => Managed);
    d::SubmergedCompatibility::RetrieveOxygenMask.set(il2::thunk!("get|Submerged.Enums.CustomTaskTypes|taskType" => TaskTypes, &task => &Managed));
    Loaded.set(true);
    LoadedExternally.set(true);
} }
own_fn! { pub fn TryLoadSubmerged = call Net::M_TryLoadSubmerged; () -> bool { false } } // the released DLL has no Submerged inside
own_fn! { pub fn SetupMap = call Net::M_SetupMap; (map: ShipStatus) {
    let there = map.alive() && map.Type() == Net::SUBMERGED_MAP_TYPE;
    IsSubmerged.set(there);
    SubmarineStatus.set(if there { MonoBehaviour(map.gameObject().GetComponent_String("SubmarineStatus").0) } else { MonoBehaviour::NULL });
} }
own_fn! { pub fn AddSubmergedComponent = call Net::M_AddSubmergedComponent; (obj: GameObject, typeName: Str) -> MonoBehaviour {
    if !Loaded.get() { return MonoBehaviour::NULL; }
    il2::thunk!("call|Submerged.Extensions.ComponentExtensions|AddInjectedComponentByName" => MonoBehaviour, obj => GameObject, typeName => Str)
} }
own_fn! { pub fn GetSubmergedNeutralLightRadius = call Net::M_GetSubmergedNeutralLightRadius; (isImpostor: bool) -> f32 {
    if !Loaded.get() { return 0.0; }
    il2::thunk!("call|Submerged.Map.SubmarineStatus|CalculateLightRadius" => f32, SubmarineStatus.get() => MonoBehaviour, NetworkedPlayerInfo::NULL => NetworkedPlayerInfo, true => bool, isImpostor => bool)
} }
own_fn! { pub fn ChangeFloor = call Net::M_ChangeFloor; (toUpper: bool) {
    if !Loaded.get() { return; }
    let floor = il2::thunk!("call|Submerged.Floors.FloorHandler|GetFloorHandler|PlayerControl" => MonoBehaviour, me() => PlayerControl);
    il2::thunk!("call|Submerged.Floors.FloorHandler|RpcRequestChangeFloor" => (), floor => MonoBehaviour, toUpper => bool);
} }
own_fn! { pub fn getInTransition = call Net::M_getInTransition; () -> bool { Loaded.get() && il2::thunk!("sget|Submerged.Vents.VentPatchData|InTransition" => bool) } }
// The original hands an int to a method that takes a byte, and the exception ends the repair of the Engineer on every client
own_fn! { pub fn RepairOxygen = call Net::M_RepairOxygen; () {
    if !Loaded.get() { return; }
    step!("oxygen of all", ShipStatus::Instance().RpcUpdateSystem(OXYGEN, REPAIR));
    step!("oxygen here", {
        let system = il2::thunk!("sget|Submerged.Systems.Oxygen.SubmarineOxygenSystem|Instance" => Obj);
        if !system.is_null() { il2::thunk!("call|Submerged.Systems.Oxygen.SubmarineOxygenSystem|RepairDamage" => (), system => Obj, me() => PlayerControl, REPAIR => u8); }
    });
} }
