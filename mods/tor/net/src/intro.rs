//! IntroPatch.cs: the faces in the corner, the team and the role on the first screen of a round.
use tor_rules::prelude::*;
use tor::{IntroPatch as Net, IntroPatch_SetUpRoleTextPatch as Texts};
use d::IntroCutsceneOnDestroyPatch::{bottomLeft, playerPrefab};

const NEUTRAL: Color = rgba(76, 84, 78, 255);
const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
fn wide(s: f32) -> Vector3 { Vector3::new(s, s, s) }

patch! { OVER = IntroCutscene::M_OnDestroy, (this: IntroCutscene); prefix { Prefix(this); Run } }
own_fn! { pub fn Prefix = call tor::IntroCutsceneOnDestroyPatch::M_Prefix; (intro: IntroCutscene) {
    let hud = HudManager::Instance();
    if me().alive() && hud.alive() { faces(intro, hud); }

    // the first bounty, now that the round begins
    if BountyHunter::bounty.get().alive() && me() == BountyHunter::bountyHunter.get() {
        BountyHunter::bountyUpdateTimer.set(0.0);
        if hud.alive() {
            let text = instantiate(hud.KillButton().cooldownTimerText(), hud.transform());
            text.set_alignment(TextAlignmentOptions::Center);
            text.transform().set_localPosition(bottomLeft.get() + Vector3::new(0.0, -0.35, -62.0));
            text.transform().set_localScale(wide(0.4));
            text.gameObject().SetActive(true);
            BountyHunter::cooldownText.set(text);
        }
    }

    // who died first in the round before is safe for a while
    let hide = d::HideNSeek::isHideNSeekGM.get();
    let first = d::TORMapOptions::firstKillName.get().to_string();
    if AmongUsClient::Instance().AmHost() && d::TORMapOptions::shieldFirstKill.get() && !first.is_empty() && !hide && !d::PropHunt::isPropHuntGM.get() {
        if let Some(p) = players().find(|p| p.Data().alive() && p.Data().PlayerName().to_string() == first) {
            let id = p.PlayerId();
            send(CustomRPC::SetFirstKill, |w| w.Write_Byte(id));
            crate::rpc::setFirstKill(id);
        }
    }
    d::TORMapOptions::firstKillName.set(Str::new(""));
    EventUtility::gameStartsUpdate();
    if hide { hide_n_seek(); }
} }

/// A small figure of every player at the bottom left, for the roles that need them.
fn faces(intro: IntroCutscene, hud: HudManager) {
    let camera = Camera::main();
    let size = CameraSafeArea::GetSafeOrthographicSize(camera);
    let corner = Vector3::new((1.75 - size * camera.aspect() * 1.7) / 2.0, (0.15 - size * 1.7) / 2.0, -61.0);
    bottomLeft.set(corner);
    playerPrefab.set(intro.PlayerPrefab());
    let (hide, hunt) = (d::HideNSeek::isHideNSeekGM.get(), d::PropHunt::isPropHuntGM.get());
    let (mut n, mut hidden) = (0.0, 0.0);
    for p in players() {
        let data = p.Data();
        if !data.alive() { continue; }   // somebody whose data have not arrived yet (the original gives up here, and the first bounty and the shield with it)
        let look = data.DefaultOutfit();
        let icon = instantiate(intro.PlayerPrefab(), hud.transform());
        let name = icon.cosmetics().nameText();
        p.SetPlayerMaterialColors(icon.cosmetics().currentBodySprite().BodySprite());
        icon.SetSkin(look.SkinId(), look.ColorId());
        icon.cosmetics().SetHat(look.HatId(), look.ColorId());
        name.set_text(data.PlayerName());
        icon.SetFlipX(true);
        d::TORMapOptions::playerIcons.get().set(&p.PlayerId(), &icon);
        let put = |x: f32, y: f32, scale: f32, shown: bool| {
            icon.transform().set_localPosition(corner + Vector3::new(x, y, 0.0));
            icon.transform().set_localScale(wide(scale));
            icon.gameObject().SetActive(shown);
        };
        icon.gameObject().SetActive(false);
        let impostor = data.Role().IsImpostor();
        if me() == Arsonist::arsonist.get() && p != Arsonist::arsonist.get() {
            Helpers::setSemiTransparent(icon, true, 0.25);
            put(-0.25 + n * 0.35, -0.25, 0.2, true);
            n += 1.0;
        } else if hide {
            if impostor && HideNSeek::isHunted() {
                name.set_text(&format!("{}{}", name.text(), cs(RED, " (Hunter)")));
                put(-0.25 + n * 0.6, 0.4, 0.3, true);
                n += 1.0;
            } else if !impostor {
                Helpers::setSemiTransparent(icon, true, 0.25);
                put(-0.35 + hidden * 0.35, -0.25, 0.2, true);
                hidden += 1.0;
            }
        } else if hunt {
            Helpers::setSemiTransparent(icon, false, 0.25);
            put(-1.25 + hidden * 0.4, -0.1, 0.24, true);
            hidden += 1.0;
            let at = name.transform().localPosition();
            name.transform().set_localPosition(Vector3 { y: at.y + if hidden % 2.0 == 0.0 { 0.2 } else { -0.2 }, ..at });
            icon.SetFlipX(false);
        } else {
            // for all players: a Thief can become the Bounty Hunter later
            put(0.0, 0.0, 0.4, false);
        }
    }
}

fn hide_n_seek() {
    let options = GameOptionsManager::Instance().currentNormalGameOptions();
    let wait = d::HideNSeek::hunterWaitingTime.get();
    for hunter in HideNSeek::getHunters().to_vec() {
        hunter.set_moveable(false);
        hunter.NetTransform().Halt();
        d::HideNSeek::timer.set(wait);
        lerp(HudManager::Instance(), wait, move |p| if p == 1.0 {
            hunter.set_moveable(true);
            d::HideNSeek::timer.set(o::hideNSeekTimer.float() * 60.0);
            d::HideNSeek::isWaitingTimer.set(false);
        });
        hunter.MyPhysics().SetBodyType(PlayerBodyTypes::Seeker);
    }
    // Polus gets a vent more, between the admin table and the bathroom
    if !d::HideNSeek::polusVent.get().alive() && options.MapId() == 2 {
        let vents = UObject::find_all::<Vent>(false);
        let named = |n: &str| vents.iter().find(|v| v.gameObject().name().to_string() == n).unwrap_or(Vent::NULL);
        let (admin, bathroom) = (named("AdminVent"), named("BathroomVent"));
        let ship = d::MapUtilities::CachedShipStatus.get();
        let mut all: Vec<Vent> = ship.AllVents().iter().collect();
        let vent = instantiate_free(admin);
        on_elevator(vent.gameObject());
        vent.transform().set_position(Vector3::new(36.55068, -21.5168, -0.0215168));
        vent.set_Left(admin);
        vent.set_Right(bathroom);
        vent.set_Center(Vent::NULL);
        vent.set_Id(all.iter().map(|v| v.Id()).max().unwrap_or(-1) + 1);
        all.push(vent);
        ship.set_AllVents(Arr::refs(&all));
        vent.gameObject().SetActive(true);
        vent.set_name(&format!("newVent_{}", vent.Id()));
        admin.set_Center(vent);
        bathroom.set_Center(vent);
        d::HideNSeek::polusVent.set(vent);
    }
    use d::ShipStatusPatch::*;
    originalNumCrewVisionOption.set(options.CrewLightMod());
    originalNumImpVisionOption.set(options.ImpostorLightMod());
    originalNumKillCooldownOption.set(options.KillCooldown());
    options.set_ImpostorLightMod(o::hideNSeekHunterVision.float());
    options.set_CrewLightMod(o::hideNSeekHuntedVision.float());
    options.set_KillCooldown(o::hideNSeekKillCooldown.float());
}

// ---------------------------------------------------------------------------------------------- the team

/// What stands on the team screen: `ref yourTeam` of the original.
static TEAM: MainCell<Cell<List<PlayerControl>>> = MainCell::new(Cell::new(List::NULL));
own_fn! { pub fn setupIntroTeamIcons = call Net::M_setupIntroTeamIcons; (intro: IntroCutscene, yourTeam: List<PlayerControl>) {
    // I come first: that is the place in the middle
    let show = |others: &[PlayerControl]| { let l = yourTeam.another(); l.add(me()); for p in others { l.add(*p); } TEAM.set(l); };
    if Helpers::isNeutral(me()) { show(&[]); }
    // the Impostors see the Spy among them
    if Spy::spy.get().alive() && me().Data().Role().IsImpostor() {
        show(&shuffled(players().filter(|p| *p != me() && (*p == Spy::spy.get() || p.Data().Role().IsImpostor())).collect()));
    }
    // in a draft it would give the Spy away
    if o::spySpawnRate.pick() > 0 && players().filter(|p| p.Data().Role().IsImpostor()).count() > 1 { show(&[]); }
} }
own_fn! { pub fn setupIntroTeam = call Net::M_setupIntroTeam; (intro: IntroCutscene, yourTeam: List<PlayerControl>) {
    let role = info::main_role(me());
    let title = intro.TeamTitle();
    match role.as_ref().map(RoleInfoBody::of) {
        Some(r) if r.isNeutral.get() => {
            intro.BackgroundBar().material().set_color(NEUTRAL);
            title.set_text("Neutral");
            title.set_color(NEUTRAL);
        }
        Some(r) if r.roleId.get() != RoleId::Crewmate => {}
        _ => if crate::draft::isEnabled() && o::neutralRolesCountMax.pick() > 0 { title.set_text(&format!("<size=60%>Crewmate{}{}</size>", cs(WHITE, " / "), cs(NEUTRAL, "Neutral"))); }
    }
} }
fn icons(intro: IntroCutscene, team: List<PlayerControl>) -> List<PlayerControl> { TEAM.set(team); setupIntroTeamIcons(intro, team); TEAM.replace(List::NULL) }
patch! { CREW = IntroCutscene::M_BeginCrewmate, (this: IntroCutscene, team: List<PlayerControl>); prefix { team = icons(this, team); Run } postfix { setupIntroTeam(this, team); } }
patch! { IMPOSTORS = IntroCutscene::M_BeginImpostor, (this: IntroCutscene, team: List<PlayerControl>); prefix { team = icons(this, team); Run } postfix { setupIntroTeam(this, team); } }
patch! { FIGURE = IntroCutscene::M_CreatePlayer, (this: IntroCutscene, i: i32, maxDepth: i32, pData: NetworkedPlayerInfo, impostorPositioning: bool) -> (result: PoolablePlayer); postfix { if impostorPositioning { result.SetNameColor(Palette::ImpostorRed()); } } }

// ---------------------------------------------------------------------------------------------- the role

own_fn! { pub fn SetRoleTexts = call Texts::M_SetRoleTexts; (intro: IntroCutscene) {
    let infos = info::getRoleInfoForPlayer(me(), true).to_vec();
    let of = |modifier: bool| infos.iter().find(|r| RoleInfoBody::of(r).isModifier.get() == modifier).cloned();
    let (mut role, modifier) = (of(false), of(true));
    // on the 1st of April somebody else's role
    if let Some(mine) = role.as_ref().filter(|_| EventUtility::isEnabled()) {
        let red = Palette::ImpostorRed();
        let team = |r: &RoleInfo| { let r = RoleInfoBody::of(r); (r.isNeutral.get(), r.color.get() == red) };
        let like: Vec<RoleInfo> = d::RoleInfo::allRoleInfos.get().to_vec().into_iter().filter(|r| !RoleInfoBody::of(r).isModifier.get() && team(r) == team(mine)).collect();
        if !like.is_empty() { role = Some(like[d::SetUpRoleTextPatch::seed.get() as usize % like.len()].clone()); }
    }
    let blurb = intro.RoleBlurbText();
    let mut text = String::new();
    if let Some(r) = role.as_ref().map(RoleInfoBody::of) {
        intro.RoleText().set_text(r.name.get());
        intro.RoleText().set_color(r.color.get());
        text += &r.introDescription.get().to_string();
        blurb.set_color(r.color.get());
    }
    let name = |p: PlayerControl| if p.alive() && p.Data().alive() { p.Data().PlayerName().to_string() } else { String::new() };
    if let Some(m) = modifier.as_ref().map(RoleInfoBody::of) {
        if m.roleId.get() != RoleId::Lover { text += &cs(m.color.get(), format!("\n{}", m.introDescription.get())); }
        else { text += &cs(Lovers::color.get(), format!("\n♥ You are in love with {} ♥", name(if me() == Lovers::lover1.get() { Lovers::lover2.get() } else { Lovers::lover1.get() }))); }
    }
    let (deputy, sheriff) = (Deputy::deputy.get(), Sheriff::sheriff.get());
    if Deputy::knowsSheriff.get() && deputy.alive() && sheriff.alive() {
        let am = |id: RoleId| infos.iter().any(|r| RoleInfoBody::of(r).roleId.get() == id);
        if am(RoleId::Sheriff) { text += &cs(Sheriff::color.get(), format!("\nYour Deputy is {}", name(deputy))); }
        else if am(RoleId::Deputy) { text += &cs(Sheriff::color.get(), format!("\nYour Sheriff is {}", name(sheriff))); }
    }
    blurb.set_text(&text);
} }
patch! { ROLE = IntroCutscene::M_ShowRole, (this: IntroCutscene) -> (result: Obj); prefix {
    d::SetUpRoleTextPatch::seed.set(random(5000));
    lerp(HudManager::Instance(), 1.0, move |_| SetRoleTexts(this));
    Run
} }

// a week instead of the 1st of April alone
patch! { APRIL = AprilFoolsMode::M_ShouldShowAprilFoolsToggle, () -> (result: bool); postfix { result = result || EventUtility::isEventDate() || EventUtility::canBeEnabled(); } }
