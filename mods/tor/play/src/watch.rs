//! UsablesPatch.cs, second part: vitals, admin table and cameras, with what Hacker and Security Guard see there.
use tor_rules::prelude::*;
use d::{AdminPanelPatch as Admin, CounterAreaUpdateCountPatch as Icons, SurveillanceMinigamePatch as Cams, VitalsMinigamePatch::hackerTexts};
use tor::SurveillanceMinigamePatch as Net;

const LIGHT: usize = 7;
const DARK: usize = 6;
const BLACK: usize = 11;
fn hacker() -> bool { Hacker::hacker.get().alive() && Hacker::hacker.get() == me() }
fn hacking() -> bool { hacker() && Hacker::hackerTimer.get() > 0.0 }
fn repairs(what: TaskTypes) -> bool { me().myTasks().iter().any(|t| t.alive() && t.TaskType() == what) }

// ---------------------------------------------------------------------------------------------- vitals

patch! { VITALS = VitalsMinigame::M_Begin, (this: VitalsMinigame, task: PlayerTask); postfix {
    if hacker() {
        hackerTexts.set(List_TextMeshPro::made(this.vitals().iter().map(|panel| {
            let text = instantiate(this.SabText(), panel.transform());
            UObject::DestroyImmediate(text.get::<AlphaBlink>());
            text.gameObject().SetActive(false);
            text.transform().set_localScale(Vector3::ONE * 0.75);
            text.transform().set_localPosition(Vector3::new(-0.75, -0.23, 0.0));
            text
        })));
    }
    // Fix Visor in Vitals
    for panel in this.vitals().iter() {
        if let Some(skin) = panel.PlayerIcon().live().and_then(|i| i.cosmetics().skin().live()) { skin.transform().set_position(Vector3::ZERO); }
    }
} }
patch! { SINCE = VitalsMinigame::M_Update, (this: VitalsMinigame); while { hackerTexts.get().len() > 0 } postfix {
    // Hacker show time since death
    let on = hacking();
    let now = utc_now();
    for (text, panel) in hackerTexts.get().to_vec().into_iter().zip(this.vitals().iter()).filter(|t| t.0.alive()) {
        let dead = if on && panel.IsDead() { panel.PlayerInfo().live().and_then(|p| history::dead(p.PlayerId())) } else { None };
        if let Some(dead) = &dead { say(text, &format!("{}s", (ms_between(&now, &DeadPlayerBody::of(dead).timeOfDeath.get()) / 1000.0).round_ties_even())); }
        if dead.is_some() || !on { stay_shown(text.gameObject(), dead.is_some()); }
    }
} }

// ---------------------------------------------------------------------------------------------- admin table

patch! { TABLE = MapCountOverlay::M_Update, (this: MapCountOverlay); prefix {
    this.set_timer(this.timer() + engine::delta_time());
    if this.timer() < 0.1 { return Skip; }
    this.set_timer(0.0);
    // Save colors for the Hacker
    let seen = hacking();
    if seen || !Admin::players.get().is_null() { Admin::players.set(new()); }
    let out = repairs(TaskTypes::FixComms);
    if out != this.isSab() {
        this.set_isSab(out);
        this.BackgroundColor().SetColor(if out { Palette::DisabledGrey() } else { Color::new(0.0, 1.0, 0.0, 1.0) });
        this.SabotageText().gameObject().SetActive(out);
        if out { return Skip; }
    }
    let ship = d::MapUtilities::CachedShipStatus.get();
    let (body, front) = (Str::new("DeadBody"), Palette::PlayerColors());
    for area in this.CountAreas().iter() {
        if out { area.UpdateCount(0); continue; }
        let Some(room) = ship.FastRooms().get(area.RoomType()).filter(|r| r.alive() && r.roomArea().alive()) else { continue };
        let found = room.roomArea().OverlapCollider(this.filter(), this.buffer()) as usize;
        let (mut there, mut colors) = (0, Vec::new());
        let mut ids: Vec<u8> = Vec::new();
        let kind = |light: bool| front.get(if light { LIGHT } else { DARK }).into();
        for c in this.buffer().iter().take(found) {
            if this.includeDeadBodies() && c.CompareTag(body) {
                there += 1;
                let Some(owner) = c.get::<DeadBody>().live().map(|b| GameData::Instance().GetPlayerById(b.ParentId())).filter(|p| seen && p.alive()) else { continue };
                colors.push(if Hacker::onlyColorType.get() { kind(Helpers::isD(owner.PlayerId())) } else { front.get(owner.DefaultOutfit().ColorId() as usize).into() });
            } else if !c.isTrigger() {
                let p: PlayerControl = c.get();
                if !p.alive() || !p.Data().alive() || p.Data().Disconnected() || p.Data().IsDead() || !this.showLivePlayerPosition() && p.AmOwner() || ids.contains(&p.PlayerId()) { continue; }
                ids.push(p.PlayerId());
                there += 1;
                let Some(sprite) = crate::glow::body(p).filter(|_| seen) else { continue };
                colors.push(if Hacker::onlyColorType.get() { kind(Helpers::isLighterColor(p)) } else { sprite.material().GetColor("_BodyColor") });
            }
        }
        if seen { Admin::players.get().set(&area.RoomType(), &List_Color::made(colors)); }
        area.UpdateCount(there);
    }
    Skip
} }
/// The icons that have a material of their own right now.
static COLOURED: MainCell<RefCell<Vec<Held<SpriteRenderer>>>> = MainCell::new(RefCell::new(Vec::new()));
patch! { COLOURS = CounterArea::M_UpdateCount, (this: CounterArea, count: i32); while { hacker() || !COLOURED.borrow().is_empty() } postfix {
    // Hacker display saved colors on the admin panel
    let colors = if hacking() && !Admin::players.get().is_null() { Admin::players.get().get(&this.RoomType()).map(|l| l.to_vec()) } else { None }.unwrap_or_default();
    for (i, icon) in this.myIcons().iter().enumerate() {
        let Some(r) = icon.get::<SpriteRenderer>().live() else { continue };
        let own = COLOURED.borrow().iter().position(|c| c.get() == r);
        let Some(color) = colors.get(i).copied() else {
            if let Some(at) = own { COLOURED.borrow_mut().swap_remove(at); let copy = r.material(); r.set_material(Icons::defaultMat.get()); destroy(copy); }
            continue;
        };
        if own.is_none() {
            if !Icons::defaultMat.get().alive() { Icons::defaultMat.set(r.sharedMaterial()); }
            if !Icons::newMat.get().alive() { Icons::newMat.set(instantiate_free(Icons::defaultMat.get())); }
            r.set_material(Icons::newMat.get());
            let mut all = COLOURED.borrow_mut();
            all.retain(|c| c.get().alive());
            let h = Held::default();
            h.set(r);
            all.push(h);
        }
        let m = r.material();
        let shade = Palette::PlayerColors().iter().position(|c| c == Color32::from(color)).map_or(color, |i| Color::from(Palette::ShadowColors().get(i)));
        m.SetColor("_BodyColor", color);
        m.SetColor("_BackColor", shade);
        m.SetColor("_VisorColor", Palette::VisorColor().into());
    }
} }

// ---------------------------------------------------------------------------------------------- cameras

const OWN: usize = 4;
patch! { SCREENS_BEGIN = SurveillanceMinigame::M_Begin, (this: SurveillanceMinigame, task: PlayerTask); postfix {
    // Add securityGuard cameras
    Cams::page.set(0);
    Cams::timer.set(0.0);
    let all = d::MapUtilities::CachedShipStatus.get().AllCameras();
    if all.len() <= OWN || this.FilteredRooms().len() == 0 { return; }
    let mut textures: Vec<RenderTexture> = this.textures().iter().collect();
    for surv in all.iter().skip(OWN) {
        let camera = instantiate_free(this.CameraPrefab());
        camera.transform().SetParent(this.transform());
        let at = surv.transform().position();
        camera.transform().set_position(Vector3::new(at.x, at.y, 8.0));
        camera.set_orthographicSize(2.35);
        let t = RenderTexture::GetTemporary_Int32_Int32_Int32_RenderTextureFormat(256, 256, 16, RenderTextureFormat(0));
        textures.push(t);
        camera.set_targetTexture(t);
    }
    this.set_textures(Arr::refs(&textures));
} }
fn pressed(a: KeyCode, b: KeyCode) -> bool { Input::GetKeyDown(a) || Input::GetKeyDown(b) }
fn next() -> bool { pressed(KeyCode::RightArrow, KeyCode::D) }
fn back() -> bool { pressed(KeyCode::LeftArrow, KeyCode::A) }
patch! { SCREENS = SurveillanceMinigame::M_Update, (this: SurveillanceMinigame); prefix {
    // Update normal and securityGuard cameras
    Cams::timer.set(Cams::timer.get() + engine::delta_time());
    let pages = (d::MapUtilities::CachedShipStatus.get().AllCameras().len() as i32 + 3) / 4;
    let step = if pages < 1 { 0 } else if Cams::timer.get() > 3.0 || next() { 1 } else if back() { pages - 1 } else { 0 };
    let turned = step != 0 || Cams::timer.get() > 3.0;
    if turned { Cams::timer.set(0.0); Cams::page.set((Cams::page.get() + step) % pages.max(1)); }
    let out = repairs(TaskTypes::FixComms);
    if !out && (this.isStatic() || turned) {
        this.set_isStatic(false);
        let first = Cams::page.get() as usize * 4;
        for (i, screen) in this.ViewPorts().iter().enumerate() {
            this.SabText().get(i).gameObject().SetActive(false);
            if first + i < this.textures().len() {
                screen.set_sharedMaterial(this.DefaultMaterial());
                screen.material().SetTexture("_MainTex", this.textures().get(first + i));
            } else { screen.set_sharedMaterial(this.StaticMaterial()); }
        }
    } else if out && !this.isStatic() {
        this.set_isStatic(true);
        for (screen, text) in this.ViewPorts().iter().zip(this.SabText().iter()) { screen.set_sharedMaterial(this.StaticMaterial()); text.gameObject().SetActive(true); }
    }
    nightVisionUpdate(this, PlanetSurveillanceMinigame::NULL, FungleSurveillanceMinigame::NULL);
    Skip
} }
patch! { SWITCH = PlanetSurveillanceMinigame::M_Update, (this: PlanetSurveillanceMinigame); postfix {
    if next() { this.NextCamera(1); }
    if back() { this.NextCamera(-1); }
    nightVisionUpdate(SurveillanceMinigame::NULL, this, FungleSurveillanceMinigame::NULL);
} }
patch! { FUNGLE = FungleSurveillanceMinigame::M_Update, (this: FungleSurveillanceMinigame); postfix { nightVisionUpdate(SurveillanceMinigame::NULL, PlanetSurveillanceMinigame::NULL, this); } }
patch! { SCREENS_GONE = SurveillanceMinigame::M_OnDestroy, (this: SurveillanceMinigame); prefix { resetNightVision(); Run } }
patch! { SWITCH_GONE = PlanetSurveillanceMinigame::M_OnDestroy, (this: PlanetSurveillanceMinigame); prefix { resetNightVision(); Run } }

fn overlays(of: Transform, close: GameObject, screens: &[MeshRenderer], scale: Vector3, inside: bool) {
    if !Cams::overlaySprite.get().alive() { Cams::overlaySprite.set(pictures::load("NightVisionOverlay.png", 350.0)); }
    Cams::nightVisionOverlays.set(List_GameObject::made(screens.iter().map(|screen| {
        let g = instantiate(close, if inside { screen.transform() } else { of });
        g.set_layer(if inside { screen.gameObject().layer() } else { close.layer() });
        if inside { g.transform().set_localPosition(Vector3::new(0.0, 0.0, -0.5)); }
        else { let at = screen.transform().position(); g.transform().set_position(Vector3::new(at.x, at.y, g.transform().position().z)); }
        g.transform().set_localScale(scale);
        g.get::<SpriteRenderer>().set_sprite(Cams::overlaySprite.get());
        g.SetActive(false);
        destroy(g.get::<CircleCollider2D>());
        g
    })));
}
fn dress(p: PlayerControl, color: i32) { let no = || Str::new(""); Helpers::setLook(p, no(), color, no(), no(), no(), no(), false); }
fn hidden_ninja(p: PlayerControl) -> bool { p == Ninja::ninja.get() && Ninja::invisibleTimer.get() > 0.0 }
fn paint(r: SpriteRenderer, color: usize) {
    if !r.alive() { return; }
    r.material().SetColor("_BackColor", Palette::ShadowColors().get(color).into());
    r.material().SetColor("_BodyColor", Palette::PlayerColors().get(color).into());
}
fn first_part(b: DeadBody) -> SpriteRenderer { b.bodyRenderers().iter().next().unwrap_or(SpriteRenderer::NULL) }

own_fn! { pub fn nightVisionUpdate = call Net::M_nightVisionUpdate; (skeld: SurveillanceMinigame, switch: PlanetSurveillanceMinigame, fungle: FungleSurveillanceMinigame) {
    if Cams::nightVisionOverlays.get().is_null() {
        if skeld.alive() { let t = skeld.Viewables().transform(); overlays(t, t.Find("CloseButton").gameObject(), &skeld.ViewPorts().iter().collect::<Vec<_>>(), Vector3::new(0.91, 0.612, 1.0), false); }
        else if switch.alive() { let t = switch.Viewables().transform(); overlays(t, t.Find("CloseButton").gameObject(), &[switch.ViewPort()], Vector3::new(2.124, 1.356, 1.0), false); }
        else if fungle.alive() { overlays(fungle.viewport().transform(), fungle.transform().Find("CloseButton").gameObject(), &[fungle.viewport()], Vector3::new(10.0, 10.0, 1.0), true); }
        else { return; }
    }
    let dark = repairs(TaskTypes::FixLights) || Trickster::lightsOutTimer.get() > 0.0;
    Cams::isLightsOut.set(dark);
    // only update when something changed!
    if dark == Cams::nightVisionIsActive.get() { return; }
    if !dark { return resetNightVision(); }
    let me = me();
    if !o::camsNightVision.on() || me.Data().IsDead() || o::camsNoNightVisionIfImpVision.on() && Helpers::hasImpVision(me.Data()) { return; }
    for p in players().filter(|p| !hidden_ninja(*p)) { dress(p, BLACK as i32); }
    for g in Cams::nightVisionOverlays.get().to_vec() { g.SetActive(true); }
    // Dead Bodies
    for b in UObject::find_all::<DeadBody>(false).iter() { paint(first_part(b), BLACK); }
    Cams::nightVisionIsActive.set(true);
} }
own_fn! { pub fn resetNightVision = call Net::M_resetNightVision; () {
    if !Cams::nightVisionOverlays.get().is_null() { for g in Cams::nightVisionOverlays.get().to_vec() { destroy(g); } }
    Cams::nightVisionOverlays.set(List_GameObject::NULL);
    if !Cams::nightVisionIsActive.get() { return; }
    Cams::nightVisionIsActive.set(false);
    for p in players().filter(|p| p.Data().alive()) {
        if Camouflager::camouflageTimer.get() > 0.0 { dress(p, 6); }
        else if p == Morphling::morphling.get() && Morphling::morphTimer.get() > 0.0 && Morphling::morphTarget.get().alive() {
            let target = Morphling::morphTarget.get().Data();
            let o = target.DefaultOutfit();
            Helpers::setLook(p, target.PlayerName(), o.ColorId(), o.HatId(), o.VisorId(), o.SkinId(), o.PetId(), false);
        } else if !hidden_ninja(p) { Helpers::setDefaultLook(p, false); }
    }
    // Dead Bodies. Their players may be gone.
    for b in UObject::find_all::<DeadBody>(false).iter() {
        if let Some(owner) = GameData::Instance().GetPlayerById(b.ParentId()).live() { paint(first_part(b), owner.DefaultOutfit().ColorId() as usize); }
    }
} }
own_fn! { pub fn enforceNightVision = call Net::M_enforceNightVision; (player: PlayerControl) {
    if Cams::isLightsOut.get() && !Cams::nightVisionOverlays.get().is_null() && Cams::nightVisionIsActive.get() { dress(player, BLACK as i32); }
} }
patch! { COLOUR = PlayerControl::M_SetPlayerMaterialColors, (this: PlayerControl, rend: Renderer); while { Cams::nightVisionIsActive.get() } postfix {
    for b in UObject::find_all::<DeadBody>(false).iter() { paint(first_part(b), BLACK); paint(b.bloodSplatter(), BLACK); }
} }
