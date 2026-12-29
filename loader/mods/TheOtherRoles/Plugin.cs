// Loader only: BepInEx needs a .NET plugin, the mod itself is native/tor.dll. The Other Roles is by
// TheOtherRolesAU, GPL-3.0; the Rust port is Copyright (C) 2026 DaUnknown-0, GPL-3.0-or-later. Name, id, version and flags as in the original.
using BepInEx;
using Reactor.Networking.Attributes;

namespace TheOtherRoles;

[BepInPlugin("me.eisbison.theotherroles", "The Other Roles", "4.8.0")]
[BepInDependency("Submerged", BepInDependency.DependencyFlags.SoftDependency)]
[BepInProcess("Among Us.exe")]
[ReactorModFlags(Reactor.Networking.ModFlags.RequireOnAllClients)]
public class TheOtherRolesPlugin : TorRust.RustPlugin
{
    protected override string Native => "tor";
}
