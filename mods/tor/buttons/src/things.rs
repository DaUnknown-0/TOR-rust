//! Objects/*.cs: what lies in the world or points at something: arrows, blood, bombs, messages, footprints, garlic, boxes, traces, portals, silhouettes, traps.
use tor_rules::prelude::*;

const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);
const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);

fn thing(name: &str, layer: Option<i32>) -> GameObject {
    let g = GameObject::named(name);
    if let Some(l) = layer { g.set_layer(l); }
    g
}
fn painted(g: GameObject, s: Sprite) -> SpriteRenderer { let r = g.add::<SpriteRenderer>(); r.set_sprite(s); r }
/// On the floor: what lies further down on the map is in front.
fn floor(p: Vector2, behind: f32) -> Vector3 { Vector3::new(p.x, p.y, p.y / 1000.0 + behind) }
fn hud() -> HudManager { HudManager::Instance() }
fn ghost() -> bool { me().Data().IsDead() }
fn mix(from: Color, to: Color, p: f32) -> Color {
    let f = |a: f32, b: f32| a * (1.0 - p).clamp(0.0, 1.0) + b * p.clamp(0.0, 1.0);
    Color::new(f(from.r, to.r), f(from.g, to.g), f(from.b, to.b), f(from.a, to.a))
}
fn player_color(i: i32) -> Color { Palette::PlayerColors().get(i as usize).into() }
fn color_of(p: PlayerControl) -> Color { player_color(p.Data().DefaultOutfit().ColorId()) }
fn camouflaged() -> bool { d::Camouflager::camouflageTimer.get() > 0.0 || Helpers::MushroomSabotageActive() }

pub mod arrow {
    use super::*;
    use d::Arrow::sprite;
    use d::Tracker::{tracked, tracker, DangerMeterParent, Meter};
    use tor::Arrow as Net;
    picture! { getSprite = Net::M_getSprite, sprite, "Arrow.png", 200.0 }
    own_fn! { pub fn new_arrow = new "TheOtherRoles.Objects.Arrow|UnityEngine.Color"; (color: Color) -> Net {
        let g = thing("Arrow", Some(5));
        let image = painted(g, getSprite());
        image.set_color(color);
        let b = g.add::<ArrowBehaviour>();
        b.set_image(image);
        ArrowBody { arrow: Var::holding(g), image: Var::holding(image), arrowBehaviour: Var::holding(b), ..Default::default() }.make()
    } }
    own_fn! { pub fn again = call Net::M_Update; (this: Net) { let at = ArrowBody::of(&this).oldTarget.get(); point(this.clone(), at, Managed::NULL); } }
    // `color` is always null: nobody gives an arrow a new colour this way
    own_fn! { pub fn point = call Net::M_Update_Vector3_Nullable; (this: Net, target: Vector3, color: Managed) {
        let a = ArrowBody::of(&this);
        if !a.arrow.get().alive() { return; }
        a.oldTarget.set(target);
        let b = a.arrowBehaviour.get();
        b.set_target(target);
        b.Update();
    } }
    own_fn! { pub fn UpdateProximity = call Net::M_UpdateProximity; (position: Vector3) {
        if !GameManager::Instance().GameHasStarted() { return; }
        let place = Vector3::new(3.7, -1.6, 0.0);
        if !DangerMeterParent.get().alive() {
            let g = instantiate(GameObject::Find("ImpostorDetector"), hud().transform());
            DangerMeterParent.set(g);
            Meter.set(g.transform().GetChild(0).get::<DangerMeter>());
            g.transform().set_localPosition(place);
            let back = g.transform().GetChild(0).GetChild(0).get::<SpriteRenderer>();
            back.set_color(back.color().alpha(0.5));
        }
        let (g, meter, he) = (DangerMeterParent.get(), Meter.get(), tracker.get());
        let dead = he.Data().IsDead();
        let shown = !MeetingHud::Instance().alive() && !LobbyBehaviour::Instance().alive() && !dead && tracked.get().alive();
        stay_shown(g, shown);
        stay_shown(meter.gameObject(), shown);
        if dead { return; }
        if !tracked.get().alive() { return meter.SetDangerValue(0.0, 0.0); }
        if engine::local_position(g.transform().obj()).x != place.x { g.transform().set_localPosition(place); }
        let speed = GameOptionsManager::Instance().currentNormalGameOptions().PlayerSpeedMod();
        let away = position - he.transform().position();
        let away = away.x * away.x + away.y * away.y + away.z * away.z;
        let num = if away < 55.0 * speed { away } else { f32::MAX };
        meter.SetDangerValue(((55.0 - num) / (55.0 - 15.0 * speed)).clamp(0.0, 1.0), ((15.0 - num) / (15.0 * speed)).clamp(0.0, 1.0));
    } }
}

pub mod blood {
    use super::*;
    use d::Bloodytrail::*;
    use tor::Bloodytrail as Net;
    own_fn! { pub fn getBloodySprites = call Net::M_getBloodySprites; () -> List_Sprite {
        let all = sprites.get();
        if all.len() == 0 { for (n, ppu) in [(1, 700.0), (2, 500.0), (3, 300.0)] { all.add(&pictures::load(&format!("Blood{n}.png"), ppu)); } }
        all
    } }
    // one drop of the trail, a function of its own so that others can leave it out
    own_fn! { pub fn drop_blood = call "TheOtherRoles.Objects.Bloodytrail|Drop|PlayerControl,PlayerControl"; (player: PlayerControl, bloodyPlayer: PlayerControl) { new_trail(player, bloodyPlayer); } }
    own_fn! { pub fn new_trail = new "TheOtherRoles.Objects.Bloodytrail|PlayerControl,PlayerControl"; (player: PlayerControl, bloodyPlayer: PlayerControl) -> Net {
        let color = color_of(bloodyPlayer);
        let sp = getBloodySprites();
        let index = random_from(0, sp.len() as i32);
        let blood = thing(&format!("Blood{index}"), None);
        let at = player.transform().position();
        let at = floor(at.xy(), 0.001);
        on_elevator(blood);
        let t = blood.transform();
        t.set_position(at);
        t.set_localPosition(at);
        t.SetParent(player.transform().parent());
        t.Rotate_Single_Single_Single(0.0, 0.0, Random::Range(0.0, 360.0));
        let r = painted(blood, sp.get(index as usize));
        r.set_material(HatManager::Instance().PlayerMaterial());
        bloodyPlayer.SetPlayerMaterialColors(r);
        blood.SetActive(true);
        let this = BloodytrailBody { color: Var::holding(color), blood: Var::holding(blood), spriteRenderer: Var::holding(r) }.make();
        bloodytrail.get().add(&this);
        let mine = this.clone();
        lerp(hud(), 10.0, move |p| {
            if r.alive() { r.set_color(if camouflaged() { player_color(6) } else { color }.alpha((1.0 - p).clamp(0.0, 1.0))); }
            if p == 1.0 && blood.alive() { destroy(blood); bloodytrail.get().remove(&mine); }
        });
        this
    } }
    own_fn! { pub fn resetSprites = call Net::M_resetSprites; () { sprites.get().clear(); } }
}

pub mod bomb {
    use super::*;
    use d::Bomb::*;
    use tor::Bomb as Net;
    picture! { getBombSprite = Net::M_getBombSprite, bombSprite, "Bomb.png", 300.0 }
    picture! { getDefuseSprite = Net::M_getDefuseSprite, defuseSprite, "Bomb_Button_Defuse.png", 115.0 }
    // Its size is how far one hears the bomb
    own_fn! { pub fn getBackgroundSprite = call Net::M_getBackgroundSprite; () -> Sprite {
        if !backgroundSprite.get().alive() { backgroundSprite.set(pictures::load("BombBackground.png", 110.0 / Bomber::hearRange.get())); }
        backgroundSprite.get()
    } }
    own_fn! { pub fn new_bomb = new "TheOtherRoles.Objects.Bomb|UnityEngine.Vector2"; (p: Vector2) -> Net {
        let bomb = thing("Bomb", Some(11));
        on_elevator(bomb);
        let at = floor(p, 0.001); // just behind player
        bomb.transform().set_position(at);
        let background = thing("Background", Some(11));
        background.transform().SetParent(bomb.transform());
        background.transform().set_localPosition(Vector3::new(0.0, 0.0, -1.0)); // before player
        background.transform().set_position(at);
        painted(bomb, getBombSprite());
        let circle = painted(background, getBackgroundSprite());
        bomb.SetActive(me() == Bomber::bomber.get());
        background.SetActive(false);
        let this = BombBody { bomb: Var::holding(bomb), background: Var::holding(background) }.make();
        Bomber::bomb.set(this.clone());
        circle.set_color(WHITE);
        Bomber::isActive.set(false);
        let mine = this.clone();
        lerp(hud(), Bomber::bombActiveAfter.get(), move |x| {
            if x != 1.0 || !bomb.alive() { return; }
            bomb.SetActive(true);
            background.SetActive(true);
            SoundEffectsManager::playAtPosition("bombFuseBurning", p, Bomber::destructionTime.get(), Bomber::hearRange.get(), true);
            Bomber::isActive.set(true);
            let mine = mine.clone();
            lerp(hud(), Bomber::destructionTime.get(), move |x| { // can you feel the pain?
                if circle.alive() { circle.set_color(mix(WHITE, RED, x)); }
                if x == 1.0 { explode(mine.clone()); }
            });
        });
        this
    } }
    own_fn! { pub fn explode = call Net::M_explode; (b: Net) {
        if b.is_null() { return; }
        let bomber = Bomber::bomber.get();
        if bomber.alive() {
            let bomb = BombBody::of(&b).bomb.get();
            if !bomb.alive() { return; } // defused
            let at = bomb.transform().position().xy();
            // every player only checks that for their own client (desynct with positions sucks)
            if at.distance(me().transform().position().xy()) < Bomber::destructionRange.get() && !ghost() {
                Helpers::checkMurderAttemptAndKill(bomber, me(), false, false, true, true);
                let reason = DeadPlayer_CustomDeathReason::Bomb;
                tell_ghosts(RPCProcedure_GhostInfoTypes::DeathReasonAndKiller, |w| { w.Write_Byte(me().PlayerId()); w.Write_Byte(reason.0 as u8); w.Write_Byte(bomber.PlayerId()); });
                GameHistory::overrideDeathReasonAndKiller(me(), reason, bomber);
            }
            step!("sound of the bomb", SoundEffectsManager::playAtPosition("bombExplosion", at, 1.6, Bomber::hearRange.get(), false));
        }
        Bomber::clearBomb(true);
        canDefuse.set(false);
        Bomber::isActive.set(false);
    } }
    own_fn! { pub fn update = call Net::M_update; () {
        let b = Bomber::bomb.get();
        if b.is_null() || !Bomber::isActive.get() { return canDefuse.set(false); }
        let b = BombBody::of(&b);
        b.background.get().transform().Rotate(Vector3::new(0.0, 0.0, 50.0 * engine::fixed_delta_time()));
        if MeetingHud::Instance().alive() { Bomber::clearBomb(true); return canDefuse.set(false); }
        canDefuse.set(me().GetTruePosition().distance(b.bomb.get().transform().position().xy()) <= 1.0);
    } }
    own_fn! { pub fn clearBackgroundSprite = call Net::M_clearBackgroundSprite; () { backgroundSprite.clear(); } }
}

pub mod message {
    use super::*;
    use d::CustomMessage::*;
    // A line in the middle of the screen that blinks
    own_fn! { pub fn new_message = new "TheOtherRoles.Objects.CustomMessage|string,float"; (message: Str, duration: f32) -> CustomMessage {
        let this = CustomMessageBody::default().make();
        let Some(tracker) = hud().live().and_then(|h| h.roomTracker().live()) else { return this };
        let g = instantiate_free(tracker.gameObject());
        g.transform().SetParent(hud().transform());
        UObject::DestroyImmediate(g.get::<RoomTracker>());
        let text = g.get::<TMP_Text>();
        CustomMessageBody::of(&this).text.set(text);
        // Use local position to place it in the player's view instead of the world location
        g.transform().set_localPosition(Vector3::new(0.0, -1.8, g.transform().localPosition().z));
        customMessages.get().add(&this);
        let (mine, line) = (this.clone(), message.to_string());
        text.set_text(message);
        lerp(hud(), duration, move |p| {
            // taken away by somebody else
            if !text.alive() { customMessages.get().remove(&mine); return; }
            let even = (p * duration / 0.25) as i32 % 2 == 0; // Bool flips every 0.25 seconds
            say(text, &format!("{}{line}</color>", if even { "<color=#FCBA03FF>" } else { "<color=#FF0000FF>" }));
            say_in(text, if even { YELLOW } else { RED });
            if p == 1.0 { destroy(text.gameObject()); customMessages.get().remove(&mine); }
        });
        this
    } }
}

/// FootprintHolder.cs: what the Detective sees. In C# a component of its own that is called ten times a second, here the clock below.
/// `_instance` is an empty object: the other mods ask it for its footprints.
pub mod footprints {
    use super::*;
    use d::FootprintHolder::*;
    use tor::FootprintHolder as Net;
    use tor::FootprintHolder_Footprint as Print;
    static ACTIVE: Var<List_FootprintHolder_Footprint> = Var::new(List_FootprintHolder_Footprint::NULL);
    static POOL: Var<List_FootprintHolder_Footprint> = Var::new(List_FootprintHolder_Footprint::NULL);
    picture! { FootprintSprite = Net::M_FootprintSprite, _footprintSprite, "Footprint.png", 600.0 }
    own_fn! { pub fn AnonymousFootprints = call Net::M_AnonymousFootprints; () -> bool { Detective::anonymousFootprints.get() } }
    own_fn! { pub fn FootprintDuration = call Net::M_FootprintDuration; () -> f32 { Detective::footprintDuration.get() } }
    own_fn! { pub fn active = get "TheOtherRoles.Objects.FootprintHolder|_activeFootprints"; (this: Net) -> List_FootprintHolder_Footprint { ACTIVE.get() } }
    fn there() -> bool { Transform(_instance.get().0.get().0).alive() }
    own_fn! { pub fn Instance = call Net::M_Instance; () -> Net {
        if !there() {
            // the footprints went with the scene
            ACTIVE.set(new());
            POOL.set(new());
            let h = Net(il2::obj::Gc::new(thing("FootprintHolder", None).transform().obj()));
            _instance.set(h);
        }
        _instance.get()
    } }
    own_fn! { pub fn set_Instance = call Net::M_set_Instance; (value: Net) { _instance.set(value); } }
    own_fn! { pub fn new_print = new "TheOtherRoles.Objects.FootprintHolder+Footprint|"; () -> Print {
        let g = thing("Footprint", Some(8));
        let r = painted(g, FootprintSprite());
        r.set_color(Color::new(0.0, 0.0, 0.0, 0.0));
        on_elevator(g);
        FootprintHolder_FootprintBody { GameObject: Var::holding(g), Transform: Var::holding(g.transform()), Renderer: Var::holding(r), ..Default::default() }.make()
    } }
    own_fn! { pub fn MakeFootprint = call Net::M_MakeFootprint; (this: Net, player: PlayerControl) {
        let pool = POOL.get();
        let print = if pool.len() > 0 { let p = pool.get(pool.len() - 1); pool.remove_at(pool.len() - 1); p } else { new_print() };
        let b = FootprintHolder_FootprintBody::of(&print);
        b.Lifetime.set(Detective::footprintDuration.get());
        let t = b.Transform.get();
        t.set_position(floor(player.transform().position().xy(), 0.001));
        // Quaternion.EulerRotation takes radians: 0 to 360 of them are as good as any angle
        t.set_localEulerAngles(Vector3::new(0.0, 0.0, Random::Range(0.0, 360.0)));
        b.GameObject.get().SetActive(true);
        b.Owner.set(player);
        b.Data.set(player.Data());
        ACTIVE.get().add(&print);
    } }
    own_fn! { pub fn FootprintUpdate = call Net::M_FootprintUpdate; (this: Net) {
        let (all, lasts) = (ACTIVE.get(), Detective::footprintDuration.get());
        let gray = Detective::anonymousFootprints.get() || camouflaged();
        let morphed = if d::Morphling::morphTimer.get() > 0.0 { d::Morphling::morphTarget.get().live().filter(|t| !t.Data().is_null()) } else { None };
        for print in all.to_vec() {
            let b = FootprintHolder_FootprintBody::of(&print);
            let life = b.Lifetime.get();
            // the player has left: his footprints go with him
            if life <= 0.0 || !b.Data.get().alive() || !b.Renderer.get().alive() {
                if b.GameObject.get().alive() { b.GameObject.get().SetActive(false); POOL.get().add(&print); }
                all.remove(&print);
                continue;
            }
            let color = match morphed {
                _ if gray => player_color(6),
                Some(t) if b.Owner.get() == d::Morphling::morphling.get() => color_of(t),
                _ => player_color(b.Data.get().DefaultOutfit().ColorId()),
            };
            b.Renderer.get().set_color(color.alpha((life / lasts).clamp(0.0, 1.0)));
            b.Lifetime.set(life - updateDt.get());
        }
    } }
    static SINCE: MainCell<Cell<f32>> = MainCell::new(Cell::new(0.0));
    il2::every_frame! { STEPS; while { ACTIVE.get().len() > 0 } {
        if !there() { return ACTIVE.set(new()); }
        let t = SINCE.get() + engine::delta_time();
        SINCE.set(if t < updateDt.get() { t } else { FootprintUpdate(_instance.get()); (t - updateDt.get()).min(updateDt.get()) });
    } }
    pub fn start() { ACTIVE.set(new()); POOL.set(new()); }
}

pub mod garlic {
    use super::*;
    use d::Garlic::*;
    use tor::Garlic as Net;
    picture! { getGarlicSprite = Net::M_getGarlicSprite, garlicSprite, "Garlic.png", 300.0 }
    picture! { getBackgroundSprite = Net::M_getBackgroundSprite, backgroundSprite, "GarlicBackground.png", 60.0 }
    own_fn! { pub fn new_garlic = new "TheOtherRoles.Objects.Garlic|UnityEngine.Vector2"; (p: Vector2) -> Net {
        let garlic = thing("Garlic", Some(11));
        on_elevator(garlic);
        let background = thing("Background", Some(11));
        background.transform().SetParent(garlic.transform());
        garlic.transform().set_position(floor(p, 0.001)); // just behind player
        background.transform().set_localPosition(Vector3::new(0.0, 0.0, -1.0)); // before player
        painted(garlic, getGarlicSprite());
        painted(background, getBackgroundSprite());
        garlic.SetActive(true);
        let this = GarlicBody { garlic: Var::holding(garlic), background: Var::holding(background) }.make();
        garlics.get().add(&this);
        this
    } }
    own_fn! { pub fn clearGarlics = call Net::M_clearGarlics; () { garlics.set(new()); } }
    own_fn! { pub fn UpdateAll = call Net::M_UpdateAll; () { for g in garlics.get().to_vec() { if !g.is_null() { Update(g); } } } }
    own_fn! { pub fn Update = call Net::M_Update; (this: Net) {
        let b = GarlicBody::of(&this).background.get();
        if b.alive() { b.transform().Rotate(Vector3::new(0.0, 0.0, 6.0 * engine::fixed_delta_time())); }
    } }
}

pub mod boxes {
    use super::*;
    use d::JackInTheBox::*;
    use tor::JackInTheBox as Net;
    /// How many pictures the box has when it opens
    const STEPS: usize = 18;
    own_fn! { pub fn getBoxAnimationSprite = call Net::M_getBoxAnimationSprite; (index: i32) -> Sprite {
        let all = boxAnimationSprites.get();
        if all.len() == 0 { return Sprite::NULL; }
        let i = (index.max(0) as usize).min(all.len() - 1);
        if !all.own().get(i).alive() { all.own().set(i, pictures::load(&format!("TricksterAnimation/trickster_box_00{:02}.png", i + 1), 175.0)); }
        all.own().get(i)
    } }
    own_fn! { pub fn startAnimation = call Net::M_startAnimation; (ventId: i32) {
        let Some(r) = AllJackInTheBoxes.get().to_vec().iter().filter(|b| !b.is_null()).map(JackInTheBoxBody::of).find(|b| b.vent.get().alive() && b.vent.get().Id() == ventId).map(|b| b.boxRenderer.get()) else { return };
        lerp(hud(), 0.6, move |p| if r.alive() { r.set_sprite(getBoxAnimationSprite(if p == 1.0 { 0 } else { (p * STEPS as f32) as i32 })); });
    } }
    fn shown() -> bool { me() == Trickster::trickster.get() || ghost() }
    own_fn! { pub fn new_box = new "TheOtherRoles.Objects.JackInTheBox|UnityEngine.Vector2"; (p: Vector2) -> Net {
        let g = thing("JackInTheBox", Some(11));
        on_elevator(g);
        // Add collider offset that DoMove moves the player up at a valid position
        let at = floor(p, 0.01) + Vector3::from(me().Collider().offset());
        // Create the marker
        g.transform().set_position(at);
        let r = painted(g, getBoxAnimationSprite(0));
        r.set_color(r.color().alpha(0.5));
        // Create the vent
        let vent = instantiate_free(UObject::find::<Vent>(false));
        on_elevator(vent.gameObject());
        vent.transform().set_position(g.transform().position());
        for set in [Vent::set_Left, Vent::set_Right, Vent::set_Center] { set(vent, Vent::NULL); }
        vent.set_EnterVentAnim(AnimationClip::NULL);
        vent.set_ExitVentAnim(AnimationClip::NULL);
        vent.set_Offset(Vector3::new(0.0, 0.25, 0.0));
        if let Some(a) = vent.get::<SpriteAnim>().live() { a.Stop(); }
        let ship = MapUtilities::CachedShipStatus.get();
        let mut all: Vec<Vent> = ship.AllVents().iter().collect();
        vent.set_Id(all.iter().map(|v| v.Id()).max().unwrap_or(0) + 1); // Make sure we have a unique id
        let mut face = vent.get::<SpriteRenderer>();
        if Helpers::isFungle() {
            let part = vent.transform().GetChild(3);
            face = part.get();
            if let Some(a) = part.get::<SpriteAnim>().live() { a.Stop(); }
        }
        face.set_sprite(Sprite::NULL); // Use the box.boxRenderer instead
        vent.set_myRend(face);
        all.push(vent);
        ship.set_AllVents(Arr::refs(&all));
        vent.gameObject().SetActive(false);
        vent.set_name(&*format!("JackInTheBoxVent_{}", vent.Id()));
        g.SetActive(shown()); // Only render the box for the Trickster and for Ghosts
        let this = JackInTheBoxBody { gameObject: Var::holding(g), vent: Var::holding(vent), boxRenderer: Var::holding(r), ventRenderer: Var::holding(face) }.make();
        AllJackInTheBoxes.get().add(&this);
        this
    } }
    own_fn! { pub fn UpdateStates = call Net::M_UpdateStates; () {
        if boxesConvertedToVents.get() { return; }
        for b in AllJackInTheBoxes.get().to_vec() { stay_shown(JackInTheBoxBody::of(&b).gameObject.get(), shown()); }
    } }
    own_fn! { pub fn convertToVent = call Net::M_convertToVent; (this: Net) {
        let b = JackInTheBoxBody::of(&this);
        b.gameObject.get().SetActive(true);
        b.vent.get().gameObject().SetActive(true);
        let r = b.boxRenderer.get();
        r.set_color(r.color().alpha(1.0));
        b.ventRenderer.get().set_sprite(Sprite::NULL);
    } }
    own_fn! { pub fn convertToVents = call Net::M_convertToVents; () {
        let all = AllJackInTheBoxes.get().to_vec();
        if all.is_empty() { return; }
        for b in all { convertToVent(b); }
        connectVents();
        boxesConvertedToVents.set(true);
    } }
    own_fn! { pub fn hasJackInTheBoxLimitReached = call Net::M_hasJackInTheBoxLimitReached; () -> bool { AllJackInTheBoxes.get().len() as i32 >= JackInTheBoxLimit.get() } }
    // One after the other, and the first with the last
    own_fn! { pub fn connectVents = call Net::M_connectVents; () {
        let all: Vec<Vent> = AllJackInTheBoxes.get().to_vec().iter().map(|b| JackInTheBoxBody::of(b).vent.get()).collect();
        for pair in all.windows(2) { pair[0].set_Right(pair[1]); pair[1].set_Left(pair[0]); }
        if let (Some(first), Some(last)) = (all.first(), all.last()) { first.set_Left(*last); last.set_Right(*first); }
    } }
    own_fn! { pub fn clearJackInTheBoxes = call Net::M_clearJackInTheBoxes; () { boxesConvertedToVents.set(false); AllJackInTheBoxes.set(new()); } }
    pub fn start() { boxAnimationSprites.set(Array_Sprite::made([Sprite::NULL; STEPS])); }
}

pub mod trace {
    use super::*;
    use d::NinjaTrace::*;
    use tor::NinjaTrace as Net;
    picture! { getTraceSprite = Net::M_getTraceSprite, TraceSprite, "NinjaTraceW.png", 225.0 }
    own_fn! { pub fn new_trace = new "TheOtherRoles.Objects.NinjaTrace|UnityEngine.Vector2,float"; (p: Vector2, duration: f32) -> Net {
        let g = thing("NinjaTrace", None);
        on_elevator(g);
        let at = floor(p, 0.01);
        g.transform().set_position(at);
        g.transform().set_localPosition(at);
        let r = painted(g, getTraceSprite());
        // display the ninjas color in the trace
        lerp(hud(), o::ninjaTraceColorTime.float(), move |p| {
            if r.alive() { r.set_color(mix(if Helpers::isLighterColor(Ninja::ninja.get()) { WHITE } else { player_color(6) }, GREEN, p)); }
        });
        let fade = if 1.0 > duration { 0.5 * duration } else { 1.0 };
        lerp(hud(), duration, move |p| {
            let gone = if p < (duration - fade) / duration { 0.0 } else { (p * duration + fade - duration) / fade };
            if r.alive() { r.set_color(r.color().alpha((1.0 - gone).clamp(0.0, 1.0))); }
        });
        g.SetActive(true);
        let this = NinjaTraceBody { trace: Var::holding(g), timeRemaining: Var::holding(duration) }.make();
        traces.get().add(&this);
        this
    } }
    own_fn! { pub fn clearTraces = call Net::M_clearTraces; () { traces.set(new()); } }
    own_fn! { pub fn UpdateAll = call Net::M_UpdateAll; () {
        for t in traces.get().to_vec() {
            let b = NinjaTraceBody::of(&t);
            b.timeRemaining.set(b.timeRemaining.get() - engine::fixed_delta_time());
            if b.timeRemaining.get() < 0.0 { destroy(b.trace.get()); traces.get().remove(&t); }
        }
    } }
}

pub mod portal {
    use super::*;
    use d::Portal::*;
    use tor::Portal as Net;
    const STEPS: usize = 205;
    own_fn! { pub fn getFgAnimationSprite = call Net::M_getFgAnimationSprite; (index: i32) -> Sprite {
        let all = portalFgAnimationSprites.get();
        if all.len() == 0 { return Sprite::NULL; }
        let i = (index.max(0) as usize).min(all.len() - 1);
        if !all.own().get(i).alive() { all.own().set(i, pictures::load(&format!("PortalAnimation/portal_{i:03}.png"), 115.0)); }
        all.own().get(i)
    } }
    fn face(p: &Net) -> Option<SpriteRenderer> { if p.is_null() { None } else { PortalBody::of(p).animationFgRenderer.get().live() } }
    fn place(p: &Net) -> Vector2 { PortalBody::of(p).portalGameObject.get().transform().position().xy() }
    fn room_of(p: &Net) -> Str { PortalBody::of(p).room.get() }
    own_fn! { pub fn startTeleport = call Net::M_startTeleport; (playerId: u8, exit: u8) {
        let pair = [firstPortal.get(), secondPortal.get()];
        if pair.iter().any(|p| p.is_null()) { return; }
        isTeleporting.set(true);
        // Generate log info
        let mut who = Helpers::playerById(playerId);
        let flip = who.cosmetics().currentBodySprite().BodySprite().flipX(); // use the original player control here, not the morhpTarget.
        for p in &pair { PortalBody::of(p).animationFgRenderer.get().set_flipX(flip); }
        if d::Morphling::morphling.get().alive() && d::Morphling::morphTimer.get() > 0.0 { who = d::Morphling::morphTarget.get(); } // Will output info of morph-target instead
        let name = if camouflaged() { Str::new("A camouflaged player") } else if Portalmaker::logOnlyHasColors.get() { Str::new(&format!("A player ({})", if Helpers::isLighterColor(who) { "L" } else { "D" })) } else { who.Data().PlayerName() };
        if !who.Data().IsDead() { teleportedPlayers.get().add(&Portal_tpLogEntryBody { playerId: Var::holding(playerId), name: Var::holding(name), time: Var::holding(utc_now()) }.make()); }
        lerp(hud(), teleportDuration.get(), move |p| {
            let (Some(a), Some(b)) = (face(&firstPortal.get()), face(&secondPortal.get())) else { return };
            let now = getFgAnimationSprite((p * STEPS as f32) as i32);
            if exit == 0 || exit == 1 { a.set_sprite(now); }
            if exit == 0 || exit == 2 { b.set_sprite(now); }
            who.SetPlayerMaterialColors(a);
            who.SetPlayerMaterialColors(b);
            if p == 1.0 {
                a.set_sprite(Sprite::NULL);
                b.set_sprite(Sprite::NULL);
                isTeleporting.set(false);
            }
        });
    } }
    own_fn! { pub fn new_portal = new "TheOtherRoles.Objects.Portal|UnityEngine.Vector2"; (p: Vector2) -> Net {
        let g = thing("Portal", Some(11));
        // Create the portal
        g.transform().set_position(floor(p, 0.01));
        on_elevator(g);
        let r = painted(g, portalSprite.get());
        let f = thing("PortalAnimationFG", None);
        f.transform().SetParent(g.transform());
        on_elevator(f);
        f.transform().set_localPosition(Vector3::new(0.0, 0.0, -1.0));
        let front = f.add::<SpriteRenderer>();
        front.set_material(HatManager::Instance().PlayerMaterial());
        // Only render the inactive portals for the Portalmaker
        g.SetActive(me() == Portalmaker::portalmaker.get());
        f.SetActive(true);
        let room = hud().live().and_then(|h| h.roomTracker().live()).and_then(|t| t.LastRoom().live()).map_or(Str::new("Open Field"), |l| TranslationController::Instance().GetString(l.RoomId()));
        let this = PortalBody { room: Var::holding(room), portalFgAnimationGameObject: Var::holding(f), portalGameObject: Var::holding(g), animationFgRenderer: Var::holding(front), portalRenderer: Var::holding(r) }.make();
        if firstPortal.get().is_null() { firstPortal.set(this.clone()); } else if secondPortal.get().is_null() { secondPortal.set(this.clone()); }
        LOADED.set(0);
        this
    } }
    own_fn! { pub fn locationNearEntry = call Net::M_locationNearEntry; (p: Vector2) -> bool {
        bothPlacedAndEnabled.get() && [firstPortal.get(), secondPortal.get()].iter().any(|x| p.distance(place(x)) <= 0.25)
    } }
    /// The nearer and the other one
    fn sorted(p: Vector2) -> (Vector2, Vector2) { let (a, b) = (place(&firstPortal.get()), place(&secondPortal.get())); if p.distance(a) < p.distance(b) { (a, b) } else { (b, a) } }
    own_fn! { pub fn findExit = call Net::M_findExit; (p: Vector2) -> Vector2 { sorted(p).1 } }
    own_fn! { pub fn findEntry = call Net::M_findEntry; (p: Vector2) -> Vector2 { sorted(p).0 } }
    own_fn! { pub fn meetingEndsUpdate = call Net::M_meetingEndsUpdate; () {
        // checkAndEnable
        let second = secondPortal.get();
        if !second.is_null() {
            for p in [&firstPortal.get(), &second] { PortalBody::of(p).portalGameObject.get().SetActive(true); }
            bothPlacedAndEnabled.set(true);
            d::HudManagerStartPatch::portalmakerButtonText2.get().set_text(&format!("2. {}", room_of(&second)));
        }
        // reset teleported players
        teleportedPlayers.set(new());
    } }
    /// The 205 pictures (27 MB) are only loaded when somebody has placed a portal, two in every frame: C# loads them all before every round.
    static LOADED: MainCell<Cell<usize>> = MainCell::new(Cell::new(STEPS));
    il2::every_frame! { PICTURES; while { LOADED.get() < STEPS } {
        let i = LOADED.get();
        for i in i..i + 2 { getFgAnimationSprite(i as i32); }
        LOADED.set(i + 2);
    } }
    own_fn! { pub fn preloadSprites = call Net::M_preloadSprites; () { portalSprite.set(pictures::load("PortalAnimation/plattform.png", 115.0)); } }
    own_fn! { pub fn clearPortals = call Net::M_clearPortals; () {
        preloadSprites();
        bothPlacedAndEnabled.set(false);
        firstPortal.clear();
        secondPortal.clear();
        isTeleporting.set(false);
        teleportedPlayers.set(new());
    } }
    /// "1. Cafeteria"
    pub fn first_room() -> String { format!("1. {}", room_of(&firstPortal.get())) }
    pub fn at(first: bool) -> Vector3 { PortalBody::of(&if first { firstPortal.get() } else { secondPortal.get() }).portalGameObject.get().transform().position() }
    pub fn start() { portalFgAnimationSprites.set(Array_Sprite::made([Sprite::NULL; STEPS])); }
}

pub mod silhouette {
    use super::*;
    use d::Silhouette::*;
    use tor::Silhouette as Net;
    picture! { getSilhouetteSprite = Net::M_getSilhouetteSprite, SilhouetteSprite, "Silhouette.png", 225.0 }
    fn seen(everybody: bool) -> bool { everybody || me() == Yoyo::yoyo.get() || ghost() }
    own_fn! { pub fn new_silhouette = new "TheOtherRoles.Objects.Silhouette|UnityEngine.Vector3,float,bool"; (p: Vector3, duration: f32, visibleForEveryOne: bool) -> Net {
        let g = thing("Silhouette", None);
        on_elevator(g);
        let at = floor(p.xy(), 0.01);
        g.transform().set_position(at);
        g.transform().set_localPosition(at);
        let r = painted(g, getSilhouetteSprite());
        r.set_color(r.color().alpha(Yoyo::SilhouetteVisibility()));
        g.SetActive(seen(visibleForEveryOne));
        let this = SilhouetteBody { gameObject: Var::holding(g), timeRemaining: Var::holding(duration), permanent: Var::holding(duration <= 0.0), visibleForEveryOne: Var::holding(visibleForEveryOne), renderer: Var::holding(r) }.make();
        silhouettes.get().add(&this);
        this
    } }
    own_fn! { pub fn clearSilhouettes = call Net::M_clearSilhouettes; () {
        for s in silhouettes.get().to_vec() { destroy(SilhouetteBody::of(&s).gameObject.get()); }
        silhouettes.set(new());
    } }
    own_fn! { pub fn UpdateAll = call Net::M_UpdateAll; () {
        for s in silhouettes.get().to_vec() {
            let b = SilhouetteBody::of(&s);
            let left = b.timeRemaining.get() - engine::fixed_delta_time();
            b.timeRemaining.set(left);
            let visible = seen(b.visibleForEveryOne.get());
            if !b.gameObject.get().alive() { silhouettes.get().remove(&s); continue; }
            stay_shown(b.gameObject.get(), visible);
            let r = b.renderer.get();
            if visible && left > 0.0 && left < 0.5 { r.set_color(r.color().alpha(Yoyo::SilhouetteVisibility() * left / 0.5)); }
            if left < 0.0 && !b.permanent.get() { destroy(b.gameObject.get()); silhouettes.get().remove(&s); }
        }
    } }
}

pub mod trap {
    use super::*;
    use d::Trap::*;
    use tor::Trap as Net;
    picture! { getTrapSprite = Net::M_getTrapSprite, trapSprite, "Trapper_Trap_Ingame.png", 300.0 }
    fn arrow_of(b: &TrapBody) -> GameObject { ArrowBody::of(&b.arrow.get()).arrow.get() }
    own_fn! { pub fn new_trap = new "TheOtherRoles.Objects.Trap|UnityEngine.Vector2"; (p: Vector2) -> Net {
        let trap = thing("Trap", Some(11));
        on_elevator(trap);
        let at = floor(p, 0.001); // just behind player
        trap.transform().set_position(at);
        let r = painted(trap, getTrapSprite());
        trap.SetActive(is_me(Trapper::trapper.get().PlayerId()));
        r.set_color(WHITE.alpha(0.5));
        instanceCounter.set(instanceCounter.get() + 1);
        let arrow = super::arrow::new_arrow(BLUE);
        let this = TrapBody { instanceId: Var::holding(instanceCounter.get()), trap: Var::holding(trap), neededCount: Var::holding(Trapper::trapCountToReveal.get()), arrow: Var::holding(arrow.clone()), trappedPlayer: Var::holding(new()), ..Default::default() }.make();
        traps.get().add(&this);
        super::arrow::point(arrow.clone(), at, Managed::NULL);
        ArrowBody::of(&arrow).arrow.get().SetActive(false);
        let mine = this.clone();
        lerp(hud(), 5.0, move |x| if x == 1.0 {
            TrapBody::of(&mine).triggerable.set(true);
            if r.alive() { r.set_color(WHITE); }
        });
        this
    } }
    own_fn! { pub fn clearTraps = call Net::M_clearTraps; () {
        for t in traps.get().to_vec() { let b = TrapBody::of(&t); destroy(arrow_of(b)); destroy(b.trap.get()); }
        traps.set(new());
        trapPlayerIdMap.set(new());
        instanceCounter.set(0);
    } }
    own_fn! { pub fn clearRevealedTraps = call Net::M_clearRevealedTraps; () {
        for t in traps.get().to_vec() { let b = TrapBody::of(&t); if b.revealed.get() { traps.get().remove(&t); destroy(b.trap.get()); } }
    } }
    own_fn! { pub fn triggerTrap = call Net::M_triggerTrap; (playerId: u8, trapId: u8) {
        let trapper = Trapper::trapper.get();
        let player = Helpers::playerById(playerId);
        let Some(t) = traps.get().own().find(|t| TrapBody::of(t).instanceId.get() == trapId as i32) else { return };
        if !trapper.alive() || !player.alive() { return; }
        let b = TrapBody::of(&t);
        if !trapPlayerIdMap.get().has(&playerId) { trapPlayerIdMap.get().set(&playerId, &t); }
        b.usedCount.set(b.usedCount.get() + 1);
        if is_me(playerId) || playerId == trapper.PlayerId() {
            b.trap.get().SetActive(true);
            sound("trapperTrap");
        }
        player.set_moveable(false);
        player.NetTransform().Halt();
        Trapper::playersOnMap.get().add(&playerId);
        if is_me(trapper.PlayerId()) { arrow_of(b).SetActive(true); }
        let mine = t.clone();
        lerp(hud(), Trapper::trapDuration.get(), move |p| if p == 1.0 {
            if player.alive() { player.set_moveable(true); }
            while Trapper::playersOnMap.get().remove(&playerId) {}
            trapPlayerIdMap.get().remove(&playerId);
            let a = arrow_of(TrapBody::of(&mine));
            if a.alive() { a.SetActive(false); }
        });
        if b.usedCount.get() == b.neededCount.get() { b.revealed.set(true); }
        b.trappedPlayer.get().add(&playerId);
        b.triggerable.set(true);
    } }
    own_fn! { pub fn Update = call Net::M_Update; () {
        let trapper = Trapper::trapper.get();
        let all = traps.get();
        if !trapper.alive() || all.len() == 0 { return; }
        let me = me();
        let Some(vent) = MapUtilities::CachedShipStatus.get().live().and_then(|s| s.AllVents().iter().next()).filter(|v| v.alive()) else { return };
        if !me.alive() { return; }
        let (id, here, reach) = (me.PlayerId(), me.GetTruePosition(), vent.UsableDistance() / 2.0);
        let free = !me.inVent() && me.CanMove();
        let mut target: Option<(f32, i32)> = None;
        for t in all.to_vec() {
            let b = TrapBody::of(&t);
            if engine::active_self(arrow_of(b)) { super::arrow::again(b.arrow.get()); }
            if b.revealed.get() || !b.triggerable.get() || !free || b.trappedPlayer.get().contains(&id) { continue; }
            let away = here.distance(b.trap.get().transform().position().xy());
            if away <= reach && target.is_none_or(|t| away < t.0) { target = Some((away, b.instanceId.get())); }
        }
        let dead = me.Data().IsDead();
        if let (Some((_, n)), false) = (target, dead || id == trapper.PlayerId()) {
            send(CustomRPC::TriggerTrap, |w| { w.Write_Byte(id); w.Write_Int32(n); });
            RPCProcedure::triggerTrap(id, n as u8);
        }
        if !dead || id == trapper.PlayerId() { return; }
        for t in all.to_vec() { stay_shown(TrapBody::of(&t).trap.get(), true); }
    } }
}

/// The lists C# makes with the class.
pub fn start() { footprints::start(); boxes::start(); portal::start(); }
