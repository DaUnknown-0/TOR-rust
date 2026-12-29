//! RoleInfo.cs: the page of The Other Roles with the description of every role, for `/role`.
use tor_rules::prelude::*;
use d::RoleInfo::ReadmePage;

const PAGE: &str = "https://raw.githubusercontent.com/TheOtherRolesAU/TheOtherRoles/main/README.md";
/// loadReadme(): once, in the background.
pub fn load() {
    il2::task::spawn(async {
        match kit::work(|| kit::http::get(PAGE, "TheOtherRoles")).await {
            Ok(Ok(r)) if r.ok() => ReadmePage.set(Str::new(&r.text())),
            Ok(Ok(r)) => il2::warning!("readme: status {}", r.status),
            Ok(Err(e)) | Err(e) => il2::warning!("readme: {e}"),
        }
    });
}
// The part of the page about one role. The original waits in a loop until the page is there: without internet the game stood still.
own_fn! { pub fn GetRoleDescription = call info::Net::M_GetRoleDescription; (roleInfo: RoleInfo) -> Str {
    let (page, role) = (ReadmePage.get().to_string(), RoleInfoBody::of(&roleInfo));
    let part = page.find(&format!("## {}", role.name.get())).map(|i| &page[i..]);
    match part { Some(p) => Str::new(&p[..p.find("### Game Options").unwrap_or(p.len())]), None => role.introDescription.get() }
} }
