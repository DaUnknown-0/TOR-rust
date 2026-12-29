//! PropHunt.cs: the mode in which the crew hides as objects.
use tor::PropHunt as Net;
use tor_rules::prelude::*;
use d::{PropHunt::*, HudManagerStartPatch as buttons};
use std::collections::HashMap;

const UI: i32 = 5;
const EVERY_LAYER: i32 = -5; // Physics2D.DefaultRaycastLayers

own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
    remainingShots.set(new());
    isPropHuntGM.set(d::TORMapOptions::gameMode.get() == CustomGamemodes::PropHunt);
    numberOfHunters.set(o::propHuntNumberOfHunters.count());
    initialBlackoutTime.set(o::hunterInitialBlackoutTime.float());
    propBecomesHunterWhenFound.set(o::propBecomesHunterWhenFound.on());
    killCooldownMiss.set(o::hunterMissCooldown.float());
    killCooldownHit.set(o::hunterHitCooldown.float());
    hunterVision.set(o::propHunterVision.float());
    propVision.set(o::propVision.float());
    timer.set(o::propHuntTimer.float() * 60.0);
    revealDuration.set(o::propHuntRevealDuration.float());
    revealCooldown.set(o::propHuntRevealCooldown.float());
    unstuckDuration.set(o::propHuntUnstuckDuration.float());
    unstuckCooldown.set(o::propHuntUnstuckCooldown.float());
    revealPunish.set(o::propHuntRevealPunish.float());
    invisCooldown.set(o::propHuntInvisCooldown.float());
    invisDuration.set(o::propHuntInvisDuration.float());
    speedboostCooldown.set(o::propHuntSpeedboostCooldown.float());
    speedboostDuration.set(o::propHuntSpeedboostDuration.float());
    speedboostRatio.set(o::propHuntSpeedboostSpeed.float());
    enableSpeedboost.set(o::propHuntSpeedboostEnabled.on());
    enableInvis.set(o::propHuntInvisEnabled.on());
    adminCooldown.set(o::propHuntAdminCooldown.float());
    findCooldown.set(o::propHuntFindCooldown.float());
    findDuration.set(o::propHuntFindDuration.float());
    timerRunning.set(false);
    if let Some(t) = timerText.get().live() { destroy(t.gameObject()); }
    timerText.clear();
    history::PROPS.borrow_mut().clear();
    isCurrentlyRevealed.set(new());
    destroy(poolablesBackground.get());
    for (_, g) in revealRenderer.get().to_vec() { destroy(g); }
    revealRenderer.set(new());
    speedboostActive.set(new());
    invisPlayers.set(new());
    for g in duplicatedCollider.get().to_vec() { destroy(g); }
    duplicatedCollider.set(new());
    SEEN.borrow_mut().take();
    ICONS.borrow_mut().take();
} }
own_fn! { pub fn getIntroSprite = call Net::M_getIntroSprite; (index: i32) -> Sprite { pictures::load(&format!("IntroAnimation/intro_{}.png", index + 1000), 150.0) } }
// The names of what one may hide as. The list in the released DLL has single line ends, C# splits it at double ones and gets one endless name.
own_fn! { pub fn updateWhitelistedObjects = call Net::M_updateWhitelistedObjects; (debug: bool) {
    let all = if debug { std::fs::read(il2::host::path(il2::host::Dir::Game).join("Props.txt")).unwrap_or_default() } else { pictures::bytes_of("Txt/Props.txt").unwrap_or_default() };
    whitelistedObjects.set(List_Str::made(String::from_utf8_lossy(&all).trim_start_matches('\u{feff}').lines().filter(|l| !l.is_empty()).map(Str::new)));
    SEEN.borrow_mut().take();
} }

// ---------------------------------------------------------------------------------------------- every frame

own_fn! { pub fn propTargetAndTimerDisplayUpdate = call Net::M_propTargetAndTimerDisplayUpdate; () {
    if !me().Data().Role().IsImpostor() { currentTarget.set(FindClosestDisguiseObject(me().gameObject(), 1.0, false)); }
    if let Some(text) = timerText.get().live() {
        let (running, dark) = (timerRunning.get(), blackOutTimer.get());
        if running || dark > 0.0 {
            let left = if running { timer.get() } else { dark } as i32;
            let color = if running { Color::new(0.0, 0.0, 1.0, 1.0) } else { Color::new(1.0, 0.0, 0.0, 1.0) };
            say(text, &cs(color, format_args!(" {:02}:{:02}", left / 60, left % 60)));
            if text.outlineWidth() != 0.1 { text.set_outlineColor(WHITE.into()); text.set_outlineWidth(0.1); }
            say_in(text, color);
        }
    } else if HudManager::InstanceExists() {
        if let Some(tracker) = HudManager::Instance().roomTracker().live() {
            let g = instantiate_free(tracker.gameObject());
            let t = g.transform();
            t.SetParent(HudManager::Instance().transform());
            UObject::DestroyImmediate(g.get::<RoomTracker>());
            timerText.set(g.get::<TMP_Text>());
            // Use local position to place it in the player's view instead of the world location
            t.set_localPosition(Vector3::new(0.0, if DataManager::Settings().Gameplay().StreamerMode() { 2.0 } else { -1.8 }, t.localPosition().z));
        }
    }
    let b = buttons::propDisguiseButton.get();
    if !b.is_null() { let b = CustomButtonBody::of(&b); if b.Timer.get() > b.MaxTimer.get() { b.Timer.set(b.MaxTimer.get()); } }
} }
/// How the picture of a player in the corner looks: written when it changes.
#[derive(Clone, Copy, PartialEq)]
enum Face { Dead, Hunter, Prop }
static ICONS: MainCell<RefCell<Option<HashMap<u8, (usize, Face)>>>> = MainCell::new(RefCell::new(None));

own_fn! { pub fn poolablePlayerUpdate = call Net::M_poolablePlayerUpdate; () {
    let hud = HudManager::Instance();
    let count = PlayerControl::AllPlayerControls().len() as f32;
    if !poolablesBackground.get().alive() {
        let g = GameObject::named("poolablesBackground");
        g.set_layer(UI);
        if !poolablesBackgroundSprite.get().alive() { poolablesBackgroundSprite.set(pictures::load("poolablesBackground.jpg", 200.0)); }
        g.add::<SpriteRenderer>().set_sprite(poolablesBackgroundSprite.get());
        g.transform().SetParent(hud.transform());
        poolablesBackground.set(g);
    }
    let back = poolablesBackground.get();
    let t = back.transform();
    stay_at(t, d::IntroCutsceneOnDestroyPatch::bottomLeft.get() + Vector3::new(-1.45 + count * 0.2, -0.05, 0.0));
    let (wide, is) = (count * 0.4 + 0.2, back.get::<SpriteRenderer>().bounds().extents.x * 2.0);
    if is > 0.0 && (is - wide).abs() > 0.001 { let s = t.localScale(); t.set_localScale(Vector3::new(s.x * wide / is, s.y, s.z)); }

    let icons = d::TORMapOptions::playerIcons.get();
    for p in players() {
        let id = p.PlayerId();
        let Some(icon) = icons.get(&id).and_then(|i| i.live()) else { continue };
        let Some(data) = p.Data().live() else { continue };
        let face = if data.IsDead() { Face::Dead } else if data.Role().IsImpostor() { Face::Hunter } else { Face::Prop };
        let color = match face { Face::Dead => Palette::DisabledGrey(), Face::Hunter => Palette::ImpostorRed(), Face::Prop => Palette::CrewmateBlue() };
        say(icon.cosmetics().nameText(), &cs(color, data.PlayerName()));
        let now = (icon.0 as usize, face);
        if ICONS.borrow_mut().get_or_insert_default().insert(id, now) != Some(now) {
            match face {
                Face::Dead => Helpers::setSemiTransparent(icon, true, 0.25),
                Face::Hunter => {
                    let m = icon.cosmetics().currentBodySprite().BodySprite().material();
                    m.SetFloat("_Outline", 2.0);
                    m.SetColor("_OutlineColor", Palette::ImpostorRed());
                    icon.cosmetics().nameText().set_fontSize(4.0);
                }
                Face::Prop => {}
            }
        }
        reveal(p, icon);
    }
} }
/// A revealed prop shows its object in the corner for a while.
fn reveal(p: PlayerControl, icon: PoolablePlayer) {
    let (times, shown, id) = (isCurrentlyRevealed.get(), revealRenderer.get(), p.PlayerId());
    let Some(left) = times.get(&id).map(|t| t - engine::delta_time()) else { return };
    if left <= 0.0 {
        if let Some(g) = shown.get(&id) { destroy(g); }
        times.remove(&id);
        shown.remove(&id);
        stay_shown(icon.gameObject(), true);
        return sound("morphlingMorph");
    }
    times.set(&id, &left);
    let g = shown.get(&id).and_then(|g| g.live()).unwrap_or_else(|| {
        let g = GameObject::named(&format!("reveal_renderer_{id}"));
        g.set_layer(UI);
        g.add::<SpriteRenderer>();
        g.transform().SetParent_Transform_Boolean(icon.transform().parent(), false);
        g.transform().set_localPosition(icon.transform().localPosition() + Vector3::new(0.0, 0.0, -50.0));
        icon.gameObject().SetActive(false);
        shown.set(&id, &g);
        g
    });
    if !history::PROPS.borrow().contains_key(&id) { return; }
    let (r, own) = (g.get::<SpriteRenderer>(), p.get::<SpriteRenderer>());
    if !own.alive() { return; }
    if r.sprite() != own.sprite() { r.set_sprite(own.sprite()); }
    let e = r.bounds().extents;
    let size = 2.0 * (e.x * e.x + e.y * e.y + e.z * e.z).sqrt();
    if size > 0.0 && (size - 0.5).abs() > 0.001 { let t = g.transform(); let (s, k) = (t.localScale(), 0.5 / size); t.set_localScale(Vector3::new(s.x * k, s.y * k, s.z * k)); }
}
own_fn! { pub fn invisUpdate = call Net::M_invisUpdate; () {
    let times = invisPlayers.get();
    if times.len() == 0 { return; }
    for (id, t) in times.to_vec() {
        let p = Helpers::playerById(id);
        if !p.alive() || p.Data().IsDead() { continue; }
        let left = t - engine::delta_time();
        let see = if left > 0.0 { times.set(&id, &left); if me().Data().IsDead() || is_me(id) { 0.1 } else { 0.0 } } else { times.remove(&id); 1.0 };
        for r in [p.get::<SpriteRenderer>(), revealRenderer.get().get(&id).map_or(SpriteRenderer::NULL, |g| if g.alive() { g.get() } else { SpriteRenderer::NULL })] {
            if r.alive() && r.color() != WHITE.alpha(see) { r.set_color(WHITE.alpha(see)); }
        }
    }
} }
own_fn! { pub fn speedboostUpdate = call Net::M_speedboostUpdate; () {
    let times = speedboostActive.get();
    if times.len() == 0 { return; }
    for (id, t) in times.to_vec() { let left = t - engine::delta_time(); if left < 0.0 { times.remove(&id); } else { times.set(&id, &left); } }
} }
own_fn! { pub fn dangerMeterUpdate = call Net::M_dangerMeterUpdate; () {
    if !HudManager::InstanceExists() { return; }
    let Some(meter) = HudManager::Instance().DangerMeter().live() else { return };
    let me = me();
    let hunter = me.Data().Role().IsImpostor();
    if engine::active_self(meter.gameObject()) {
        let (far, near, here) = (55.0f32, 15.0f32, me.transform().position());
        let closest = players().filter(|p| {
            // Dont light up for invisible players
            p.Data().live().is_some_and(|d| !d.IsDead() && d.Role().live().is_some_and(|r| r.IsImpostor() != hunter)) && !invisPlayers.get().has(&p.PlayerId())
        }).map(|p| { let d = p.transform().position() - here; d.x * d.x + d.y * d.y + d.z * d.z }).filter(|d| *d < far).fold(f32::MAX, f32::min);
        meter.SetDangerValue(((far - closest) / (far - near)).clamp(0.0, 1.0), ((near - closest) / near).clamp(0.0, 1.0));
    }
    let find = buttons::propHuntFindButton.get();
    stay_shown(meter.gameObject(), !me.Data().IsDead() && (!hunter || !find.is_null() && CustomButtonBody::of(&find).isEffectActive.get()));
} }
own_fn! { pub fn update = call Net::M_update; () {
    if !isPropHuntGM.get() {
        // Make sure the DangerMeter is not displayed in TOR HideNSeek, Classic or Guesser Game mode.
        let meter = HudManager::Instance().DangerMeter();
        if meter.alive() && engine::active_self(meter.gameObject()) && GameOptionsManager::Instance().currentGameOptions().GameMode() != GameModes::HideNSeek { meter.gameObject().SetActive(false); }
        return;
    }
    if timerRunning.get() { timer.set((timer.get() - engine::delta_time()).max(0.0)); }
    else if blackOutTimer.get() > 0.0 { blackOutTimer.set(blackOutTimer.get() - engine::delta_time()); }
    // Local player find prop Target
    step!("target and timer", propTargetAndTimerDisplayUpdate());
    step!("players", poolablePlayerUpdate());
    step!("speed", speedboostUpdate());
    step!("invisible", invisUpdate());
    step!("danger", dangerMeterUpdate());
} }

// ---------------------------------------------------------------------------------------------- objects

/// May one hide as the object `id`: its name says so. Asked once per object, the search runs every frame.
static SEEN: MainCell<RefCell<Option<HashMap<i32, bool>>>> = MainCell::new(RefCell::new(None));
fn allowed(g: GameObject) -> bool {
    let id = g.GetInstanceID();
    if let Some(&b) = SEEN.borrow_mut().get_or_insert_default().get(&id) { return b; }
    let name = g.name().to_string();
    let b = whitelistedObjects.get().own().any(|w| name.contains(&w.to_string()));
    SEEN.borrow_mut().get_or_insert_default().insert(id, b);
    b
}
// A bit of a hacky way to make sure that props as well as propable objects are not visible in the dark, while keeping collisions enabled.
own_fn! { pub fn transformLayers = call Net::M_transformLayers; () {
    let me = me();
    Helpers::clearAllTasks(me);
    if whitelistedObjects.get().len() == 0 { updateWhitelistedObjects(false); }
    let layer = me.gameObject().layer();
    for c in Physics2D::OverlapCircleAll(me.transform().position().into(), 500.0, EVERY_LAYER).iter() {
        let g = c.gameObject();
        let listed = allowed(g) && g.get::<SpriteRenderer>().alive();
        if !listed && !g.get::<Console>().alive() { continue; }
        if listed {
            let copy = instantiate(g, c.transform().parent());
            copy.set_name("DONTUSE");
            duplicatedCollider.get().add(&copy);
        }
        g.set_layer(layer);
    }
} }
picture! { getDisguiseButtonSprite = Net::M_getDisguiseButtonSprite, disguiseButtonSprite, "DisguiseButton.png", 115.0 }
picture! { getUnstuckButtonSprite = Net::M_getUnstuckButtonSprite, unstuckButtonSprite, "UnStuck.png", 115.0 }
picture! { getRevealButtonSprite = Net::M_getRevealButtonSprite, revealButtonSprite, "Reveal.png", 115.0 }
picture! { getInvisButtonSprite = Net::M_getInvisButtonSprite, invisButtonSprite, "InvisButton.png", 115.0 }
picture! { getFindButtonSprite = Net::M_getFindButtonSprite, findButtonSprite, "FindButton.png", 115.0 }
picture! { getSpeedboostButtonSprite = Net::M_getSpeedboostButtonSprite, speedboostButtonSprite, "SpeedboostButton.png", 115.0 }
own_fn! { pub fn FindClosestDisguiseObject = call Net::M_FindClosestDisguiseObject; (origin: GameObject, radius: f32, verbose: bool) -> GameObject {
    if whitelistedObjects.get().len() == 0 || verbose { updateWhitelistedObjects(verbose); }
    let here: Vector2 = origin.transform().position().into();
    let mut best = (9999.0f32, GameObject::NULL);
    for c in Physics2D::OverlapCircleAll(here, radius, EVERY_LAYER).iter() {
        let g = c.gameObject();
        if verbose { il2::info!("Nearby Object: {}", g.name()); }
        if !allowed(g) && !g.get::<Console>().alive() { continue; }
        let far = here.distance(c.transform().position().into());
        if far < best.0 { best = (far, g); }
    }
    best.1
} }
own_fn! { pub fn FindPropByNameAndPos = call Net::M_FindPropByNameAndPos; (propName: Str, posX: f32) -> GameObject {
    let name = propName.to_string();
    // the place first: it costs less than a name
    UObject::find_all::<GameObject>(false).iter().filter(|g| engine::position(Obj(g.transform().0)).x == posX && g.name().is(&name)).last().unwrap_or(GameObject::NULL)
} }

// ---------------------------------------------------------------------------------------------- patches

fn on() -> bool { isPropHuntGM.get() }
fn faster(p: PlayerControl, body: Rigidbody2D) { if speedboostActive.get().has(&p.PlayerId()) && GameData::Instance().alive() && p.CanMove() { body.set_velocity(body.velocity() * speedboostRatio.get()); } }
patch! { SPEED = PlayerPhysics::M_FixedUpdate, (this: PlayerPhysics); while { speedboostActive.get().len() > 0 } postfix { if this.AmOwner() { faster(this.myPlayer(), this.body()); } } }
patch! { SPEED_OF_OTHERS = CustomNetworkTransform::M_FixedUpdate, (this: CustomNetworkTransform); while { speedboostActive.get().len() > 0 } postfix { if !this.AmOwner() { faster(this.myPlayer(), this.body()); } } }

patch! { INTRO_OVER = IntroCutscene::M_OnDestroy, (this: IntroCutscene); while { on() } postfix {
    let me = me();
    if !me.Data().Role().IsImpostor() { return; }
    me.set_moveable(false);
    send(CustomRPC::PropHuntStartTimer, |w| w.Write(true));
    RPCProcedure::propHuntStartTimer(true);
    let film = guard(film).unwrap_or_else(|e| { il2::warning!("Prop Hunt intro: {e}"); None });
    lerp(HudManager::Instance(), initialBlackoutTime.get() + 10.0 / 25.0, move |p| {
        let full = HudManager::Instance().FullScreen();
        if p < 1.0 { if !full.enabled() { full.set_enabled(true); } return stay_shown(full.gameObject(), true); }
        // start timer
        send(CustomRPC::PropHuntStartTimer, |w| w.Write(false));
        RPCProcedure::propHuntStartTimer(false);
        PlayerControl::LocalPlayer().set_moveable(true);
        full.set_enabled(false);
        if let Some((player, bundle)) = &film { destroy(player.get()); if bundle.get().alive() { bundle.get().Unload(false); } }
    });
} }
/// The film the hunters see while the others hide.
fn film() -> Option<(Gc<VideoPlayer>, Gc<AssetBundle>)> {
    let bundle = AssetBundle::LoadFromMemory(game::bytes(&pictures::bytes_of("IntroAnimation/intro")?));
    if !bundle.alive() { return None; }
    let clip = VideoClip(bundle.LoadAsset("Assets/Video/intro.webm", il2::obj::type_of::<VideoClip>()).0);
    let p = GameObject::Find("Main Camera").add::<VideoPlayer>();
    p.set_playOnAwake(false);
    p.set_renderMode(VideoRenderMode::CameraNearPlane);
    p.set_targetCameraAlpha(1.0);
    p.set_source(VideoSource::VideoClip);
    p.set_clip(clip);
    p.set_aspectRatio(VideoAspectRatio::FitVertically);
    // the film counts down from 21 seconds: only the rest of it, 25 pictures a second
    p.set_frame((21 - initialBlackoutTime.get() as i64) * 25);
    p.set_isLooping(false);
    p.Play();
    Some((Gc::new(p), Gc::new(bundle)))
}
patch! { BODY = PlayerControl::M_FixedUpdate, (this: PlayerControl); while { on() } postfix {
    let Some(data) = this.Data().live() else { return };
    let thin = |r: f32| { let c = this.get::<CircleCollider2D>(); if c.alive() && c.radius() != r { c.set_radius(r); } };
    if data.Role().live().is_some_and(|r| r.IsImpostor()) { return thin(0.2234); }
    if data.IsDead() || this.get::<SpriteRenderer>().alive() { return; }
    this.gameObject().add::<SpriteRenderer>();
    thin(0.00001);
} }
// Runs periodically, resets animation data for players
patch! { ANIMATION = PlayerPhysics::M_HandleAnimation, (this: PlayerPhysics, dead: bool); while { on() } postfix {
    if !AmongUsClient::Instance().IsGameStarted() { return; }
    let (p, r) = (this.myPlayer(), this.get::<SpriteRenderer>());
    let Some(data) = p.Data().live().filter(|_| r.alive()) else { return };
    if r.sprite().alive() && !data.Role().IsImpostor() {
        p.set_Visible(false);
        let flip = p.cosmetics().currentBodySprite().BodySprite().flipX();
        if r.flipX() != flip { r.set_flipX(flip); }
        destroy(p.cosmetics().currentPet());
    }
    if data.IsDead() { p.set_Visible(me().Data().IsDead()); destroy(r); }
} }
// Make prop impostor on death
patch! { DIES = PlayerControl::M_Die, (this: PlayerControl, reason: DeathReason, ghost: bool); while { on() } postfix { MakePropImpostorPatch(this); } }
own_fn! { fn MakePropImpostorPatch = call Net::M_MakePropImpostorPatch; (this: PlayerControl) {
    if !on() { return; }
    this.transform().set_localScale(Vector3::new(0.7, 0.7, 1.0));
    let r = this.get::<SpriteRenderer>();
    if !this.Data().Role().IsImpostor() && propBecomesHunterWhenFound.get() {
        this.Revive();
        RoleManager::Instance().SetRole(this, RoleTypes::Impostor);
        if this == me() {
            for (b, t) in [(&buttons::propHuntRevealButton, &revealCooldown), (&buttons::propHuntFindButton, &findCooldown), (&buttons::propHuntAdminButton, &adminCooldown)] { if !b.get().is_null() { CustomButtonBody::of(&b.get()).Timer.set(t.get()); } }
        }
        this.MyPhysics().SetBodyType(PlayerBodyTypes::Seeker);
    } else if r.alive() && r.sprite().alive() {
        // Find correct dead body, set sprite to dead console object...
        for body in UObject::find_all::<DeadBody>(false).iter().filter(|b| b.ParentId() == this.PlayerId()) {
            if let Some(b) = body.bodyRenderers().iter().next() { b.set_sprite(r.sprite()); b.set_color(GRAY.alpha(0.5)); }
        }
    }
    if r.alive() { r.set_sprite(Sprite::NULL); }
} }
// Make sure the map in the settings is in sync with the map of the lobby
patch! { MAP = HudManager::M_Update, (this: HudManager); while { matches!(d::TORMapOptions::gameMode.get(), CustomGamemodes::PropHunt | CustomGamemodes::HideNSeek) } postfix {
    if !AmongUsClient::Instance().alive() || AmongUsClient::Instance().IsGameStarted() || GameOptionsManager::Instance().0.is_null() { return; }
    let options = GameOptionsManager::Instance().currentGameOptions();
    if options.0.is_null() { return; }
    let map = options.MapId() as i32;
    let map = if map > 3 { map - 1 } else { map };
    let setting = if d::TORMapOptions::gameMode.get() == CustomGamemodes::HideNSeek { &o::hideNSeekMap } else { &o::propHuntMap };
    if setting.pick() != map { setting.get().updateSelection(map, true); }
} }
fn hunting() -> bool { on() && me().Data().Role().IsImpostor() }
patch! { TABLE = MapConsole::M_CanUse, (this: MapConsole, pc: NetworkedPlayerInfo, can: *mut bool, could: *mut bool) -> (r: f32); while { on() } postfix {
    if unsafe { *can } && hunting() && CustomButtonBody::of(&buttons::propHuntAdminButton.get()).Timer.get() > 0.0 { unsafe { *can = false; *could = false; } r = f32::MAX; }
} }
patch! { TABLE_USED = MapConsole::M_Use, (this: MapConsole); while { on() } prefix {
    if !hunting() { return Run; }
    buttons::propHuntAdminButton.get().onClickEvent();
    Skip
} }
patch! { KILLED = PlayerControl::M_MurderPlayer, (this: PlayerControl, target: PlayerControl, flags: MurderResultFlags); while { on() } postfix {
    if target == me() { let _ = guard(|| target.NetTransform().RpcSnapTo(this.transform().position().into())); }
} }
// Make it so that the kill button doesn't light up when near a player
patch! { VENT_LIGHT = VentButton::M_SetTarget, (this: VentButton, target: Vent); while { on() } postfix { this.SetEnabled(); } }
patch! { KILL_LIGHT = KillButton::M_SetTarget, (this: KillButton, target: PlayerControl); while { on() } postfix { this.SetEnabled(); } }
// Penalize the impostor if there is no prop killed
patch! { CHECK_CLICK = KillButton::M_CheckClick, (this: KillButton, target: PlayerControl); while { on() } prefix { this.DoClick(); Skip } }
patch! { CLICK = KillButton::M_DoClick, (this: KillButton); while { on() } prefix {
    let me = me();
    if this.isCoolingDown() || me.Data().IsDead() || me.inVent() { return Skip; }
    let target = me.Data().Role().GetPlayersInAbilityRangeSorted_List_Boolean(RoleBehaviour::GetTempPlayerList(), true).iter().next().unwrap_or(PlayerControl::NULL);
    this.SetTarget(target);
    if this.currentTarget().alive() {
        // There is a target, execute kill!
        Helpers::checkMurderAttemptAndKill(me, this.currentTarget(), false, true, false, false);
        this.SetTarget(PlayerControl::NULL);
        me.SetKillTimer(killCooldownHit.get());
    } else { me.SetKillTimer(killCooldownMiss.get()); }
    Skip
} }
patch! { VALID = RoleBehaviour::M_IsValidTarget, (this: RoleBehaviour, target: NetworkedPlayerInfo) -> (r: bool); while { on() } prefix {
    r = target.live().is_some_and(|t| !t.Disconnected() && !t.IsDead() && t.PlayerId() != this.Player().PlayerId() && t.Role().alive() && t.Object().live().is_some_and(|p| !p.inVent() && !p.inMovingPlat()));
    Skip
} }
patch! { SHOW_MAP = MapBehaviour::M_Show, (this: MapBehaviour, opts: MapOptions); while { on() } prefix { if opts.Mode() == MapOptions_Modes::Sabotage { opts.set_Mode(MapOptions_Modes::Normal); } Run } }
// Disable a lot of stuff
patch! { NO_REPORT = PlayerControl::M_CmdReportDeadBody, (this: PlayerControl, target: NetworkedPlayerInfo); while { on() } prefix { Skip } }
patch! { NO_OUTLINE = Vent::M_SetOutline, (this: Vent, on_: bool, main: bool); while { on() } prefix { Skip } }
