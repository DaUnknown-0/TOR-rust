//! The main class (Main.cs): the config file, the server from it, no bans, the chat of adults, the key that ends a round while testing.
use tor_rules::prelude::*;
use crate::config::{flag, port, port_of, saved_once, text as entry, text_of};
use d::TheOtherRolesPlugin as T;

il2::own_statics! { in tor_data::names; pub mod entries = "TheOtherRoles.TheOtherRolesPlugin" {
    DebugMode: Managed = Managed::NULL,
    GhostsSeeInformation: Managed = Managed::NULL,
    GhostsSeeRoles: Managed = Managed::NULL,
    GhostsSeeModifier: Managed = Managed::NULL,
    GhostsSeeVotes: Managed = Managed::NULL,
    ShowRoleSummary: Managed = Managed::NULL,
    ShowLighterDarker: Managed = Managed::NULL,
    EnableSoundEffects: Managed = Managed::NULL,
    EnableHorseMode: Managed = Managed::NULL,
    ShowVentsOnMap: Managed = Managed::NULL,
    ShowChatNotifications: Managed = Managed::NULL,
    Ip: Managed = Managed::NULL,
    Port: Managed = Managed::NULL,
    ShowPopUpVersion: Managed = Managed::NULL,
} }

pub fn start() {
    T::Instance.set(tor::TheOtherRolesPlugin(il2::thunk!("call|TorRust.Box|Plugin|int" => Managed, il2::host::plugin() as i32 => i32)));
    T::Version.set(own::Value::text(Str::new(tor::TheOtherRolesPlugin::VersionString)));
    d::HudManagerUpdate::OriginalY.set(2.9);
    d::HudManagerUpdate::settingsTMPs.set(Array_TextMeshPro::made([TextMeshPro::NULL; 4]));
    const IN: &str = "Custom";
    saved_once(|| {
        entries::DebugMode.set(entry(IN, "Enable Debug Mode", "false"));
        for (to, key, on) in [
            (&entries::GhostsSeeInformation, "Ghosts See Remaining Tasks", true), (&entries::GhostsSeeRoles, "Ghosts See Roles", true), (&entries::GhostsSeeModifier, "Ghosts See Modifier", true),
            (&entries::GhostsSeeVotes, "Ghosts See Votes", true), (&entries::ShowRoleSummary, "Show Role Summary", true), (&entries::ShowLighterDarker, "Show Lighter / Darker", true),
            (&entries::EnableSoundEffects, "Enable Sound Effects", true), (&entries::EnableHorseMode, "Enable Horse Mode", false),
        ] { to.set(flag(IN, key, on)); }
        entries::ShowPopUpVersion.set(entry(IN, "Show PopUp", "0"));
        entries::ShowVentsOnMap.set(flag(IN, "Show vent positions on minimap", false));
        entries::ShowChatNotifications.set(flag(IN, "Show Chat Notifications", true));
        entries::Ip.set(entry(IN, "Custom Server IP", "127.0.0.1"));
        entries::Port.set(port(IN, "Custom Server Port", 22023));
    });
    T::defaultRegions.set(Array_IRegionInfo::made(ServerManager::DefaultRegions().iter()));
    // Removes vanilla Servers
    ServerManager::set_DefaultRegions(Arr::refs(&[]));
    UpdateRegions();
}
// This is part of the Mini.RegionInstaller, Licensed under GPLv3
// file="RegionInstallPlugin.cs" company="miniduikboot"
own_fn! { pub fn UpdateRegions = call tor::TheOtherRolesPlugin::M_UpdateRegions; () {
    let all = ServerManager::Instance();
    let mut now = all.CurrentRegion();
    let ip = text_of(&entries::Ip.get());
    let servers = Arr::refs(&[ServerInfo::new("Custom", ip, port_of(&entries::Port.get()), false)]);
    let ours: IRegionInfo = StaticHttpRegionInfo::new("Custom", StringNames::NoTranslation, ip, servers, Str::NULL).cast();
    if !now.0.is_null() && now.Name().to_string().eq_ignore_ascii_case("Custom") { now = ours; }
    all.AddOrUpdateRegion(ours);
    // the game remembers the region that was set before
    if !now.0.is_null() { all.SetRegion(now); }
} }

// leaving the own test game counts as a ban
patch! { BANNED = StatsManager::M_AmBanned, (this: StatsManager) -> (banned: bool); postfix { banned = false; } }
patch! { CHAT = ChatController::M_Awake, (this: ChatController); prefix {
    if !EOSManager::Instance().isKWSMinor() { DataManager::Settings().Multiplayer().set_ChatMode(QuickChatModes::FreeChatOrQuickChat); }
    Run
} }

// L ends the round for whoever knows the word for the config file.
own_fn! { pub fn debug_keys = call tor::DebugManager::M_Postfix; (keyboard: KeyboardJoystick) {
    if !Input::GetKeyDown(KeyCode::L) { return; }
    let word = text_of(&entries::DebugMode.get()).to_string();
    use sha2::Digest;
    let hash: String = sha2::Sha256::digest(word.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    if hash != d::DebugManager::passwordHash.get().to_string() { return; }
    send(CustomRPC::ForceEnd, |_| {});
    RPCProcedure::forceEnd();
} }
patch! { DEBUG = KeyboardJoystick::M_Update, (this: KeyboardJoystick); postfix { debug_keys(this); } }
