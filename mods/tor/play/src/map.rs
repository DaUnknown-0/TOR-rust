//! MapBehaviourPatch.cs: who and which vents stand on the map.
use tor_rules::prelude::*;
use d::MapBehaviourPatch::{herePoints, mapIcons, VentNetworks};
use tor::MapBehaviourPatch as Net;

const ABOVE: f32 = -2.1;
own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
    for (_, icon) in mapIcons.get().to_vec() { destroy(icon); }
    forget_points();
    mapIcons.set(new());
    VentNetworks.set(new());
    herePoints.set(new());
} }
fn forget_points() { for (_, p) in herePoints.get().to_vec() { if p.alive() { destroy(p.gameObject()); } } if !herePoints.get().is_null() { herePoints.get().clear(); } }

/// Which players I see on the map, and why. A change starts with an empty map.
#[derive(Clone, Copy, PartialEq)]
enum View { Nobody, Trapped, Evil, All, Other }
static VIEW: MainCell<Cell<View>> = MainCell::new(Cell::new(View::Nobody));
fn view() -> View {
    let me = me();
    let (ghost, am) = (me.Data().IsDead(), |r: &Var<PlayerControl>| r.get().alive() && r.get() == me);
    // Show location of all players on the map for ghosts!
    if ghost && (!me.Data().Role().IsImpostor() || o::deadImpsBlockSabotage.on()) { return View::All; }
    if am(&Trapper::trapper) { return View::Trapped; }
    if ghost || !am(&Snitch::snitch) { return View::Nobody; }
    if Snitch::mode.get() == Snitch_Mode::Chat { return View::Other; } // somebody else may draw there
    let (done, all) = history::tasks(me.Data());
    if all == done && !MeetingHud::Instance().alive() { View::Evil } else { View::Nobody }
}
struct Map { of: MapBehaviour, scale: f32, flip: f32 }
impl Map {
    fn at(&self, p: Vector3, z: f32) -> Vector3 { Vector3::new(p.x / self.scale * self.flip, p.y / self.scale, z) }
    /// `color`: None is his own
    fn point(&self, p: PlayerControl, at: Vector3, color: Option<i32>) -> SpriteRenderer {
        let (points, id) = (herePoints.get(), p.PlayerId());
        let at = self.at(at, ABOVE);
        if let Some(r) = points.get(&id).filter(|r| r.alive()) { stay_at(r.transform(), at); return r; }
        let like = self.of.HerePoint();
        let r: SpriteRenderer = UObject::Instantiate_Object_Transform_Boolean(like, like.transform().parent(), true).cast();
        r.set_name(format!("TOR HerePoint {id}"));
        r.transform().set_localPosition(at);
        r.set_enabled(true);
        let outfit = p.CurrentOutfit();
        let own = outfit.ColorId();
        if let Some(c) = color { outfit.set_ColorId(c); }
        let done = guard(|| p.SetPlayerMaterialColors(r));
        outfit.set_ColorId(own);
        points.set(&id, &r);
        if let Err(e) = done { il2::info!("colours of a point on the map: {e}"); }
        r
    }
}
fn people(map: &Map) {
    let view = view();
    if VIEW.replace(view) != view { forget_points(); }
    match view {
        View::Nobody | View::Other => {}
        View::Trapped => {
            let ids = Trapper::playersOnMap.get().to_vec();
            for (id, r) in herePoints.get().to_vec() { if !ids.contains(&id) { if r.alive() { destroy(r.gameObject()); } herePoints.get().remove(&id); } }
            for id in ids {
                let (p, trap) = (Helpers::playerById(id), d::Trap::trapPlayerIdMap.get().get(&id));
                let Some(trap) = trap.map(|t| TrapBody::of(&t).trap.get()).filter(|t| p.alive() && t.alive()) else { continue };
                map.point(p, trap.transform().position(), Trapper::anonymousMap.get().then_some(6));
            }
        }
        View::Evil => for p in players() {
            let of = Snitch::targets.get();
            if p.Data().IsDead() || of == Snitch_Targets::EvilPlayers && !Helpers::isEvil(p) || of == Snitch_Targets::Killers && !Helpers::isKiller(p) { continue; }
            map.point(p, p.transform().position(), Some(6));
        },
        View::All => for p in players().filter(|p| *p != me()) {
            let r = map.point(p, p.transform().position(), None);
            let (c, alpha) = (r.color(), if p.Data().IsDead() { 0.25 } else { 1.0 });
            if c.a != alpha { r.set_color(c.alpha(alpha)); }
        },
    }
}

// ---------------------------------------------------------------------------------------------- vents

fn key(v: Vent) -> String { format!("vent {} icon", v.Id()) }
fn is_box(v: Vent) -> bool { v.name().to_string().starts_with("JackInThe") }
/// Vents that lead to each other, in the order of the map.
fn networks(all: &[Vent], one: impl Fn(Vent) -> bool) -> Vec<Vec<Vent>> {
    let mut group: Vec<usize> = (0..all.len()).collect();
    let mut join = |a: usize, b: usize| { let (a, b) = (group[a], group[b]); let (to, from) = (a.min(b), a.max(b)); for g in &mut group { if *g == from { *g = to; } } };
    let first = all.iter().position(|v| one(*v));
    for (i, v) in all.iter().enumerate() {
        if let Some(f) = first.filter(|_| one(*v)) { join(f, i); }
        for next in [v.Left(), v.Center(), v.Right()].into_iter().filter(|n| n.alive()) { if let Some(k) = all.iter().position(|x| *x == next) { join(i, k); } }
    }
    let mut out: Vec<Vec<Vent>> = Vec::new();
    for g in 0..all.len() { let of: Vec<Vent> = (0..all.len()).filter(|i| group[*i] == g).map(|i| all[i]).collect(); if !of.is_empty() { out.push(of); } }
    out
}
own_fn! { pub fn GetNetworkFor = call Net::M_GetNetworkFor; (vent: Vent) -> List_Vent {
    VentNetworks.get().to_vec().into_iter().find(|n| n.to_vec().contains(&vent)).unwrap_or(List_Vent::NULL)
} }
own_fn! { pub fn GetIcon = call Net::M_GetIcon; (vent: Vent) -> GameObject { mapIcons.get().get(&Str::new(&key(vent))).unwrap_or(GameObject::NULL) } }
fn vents(map: &Map) {
    let icons = mapIcons.get();
    if !d::TORMapOptions::ShowVentsOnMap.get() {
        if icons.len() > 0 { for (_, i) in icons.to_vec() { destroy(i); } icons.clear(); }
        return;
    }
    let ship = d::MapUtilities::CachedShipStatus.get();
    let ghost = me().Data().IsDead();
    let (boxes, plain): (Vec<Vent>, Vec<Vent>) = ship.AllVents().iter().filter(|v| v.alive()).partition(|v| is_box(*v));
    let to_clean = me().myTasks().iter().find(|t| t.alive() && t.TaskType() == TaskTypes::VentCleaning && !t.IsComplete()).and_then(|t| t.FindConsoles().iter().next()).map(|c| c.ConsoleId());
    let (mira, submerged) = (Helpers::isMira(), SubmergedCompatibility::IsSubmerged());
    let groups = networks(&plain, |v| mira || submerged && matches!(v.Id(), 12 | 13 | 15 | 16));
    let like = map.of.HerePoint();
    let size = like.transform().localScale();
    let icon = |v: Vent, sprite: Sprite, color: Color, size: Vector3| {
        let name = key(v);
        let g = icons.get(&Str::new(&name)).filter(|g| g.alive()).unwrap_or_else(|| {
            let g = instantiate(like.gameObject(), like.transform().parent());
            g.set_name(name.as_str());
            icons.set(&Str::new(&name), &g);
            g
        });
        let (t, r) = (g.transform(), g.get::<SpriteRenderer>());
        stay_at(t, map.at(v.transform().position(), -2.0)); //show above sabotage buttons
        if t.localScale() != size { t.set_localScale(size); }
        if r.sprite() != sprite { r.set_sprite(sprite); }
        if r.color() != color { r.set_color(color); }
    };
    if !d::MapBehaviourPatch::Vent.get().alive() { d::MapBehaviourPatch::Vent.set(pictures::load("Vent.png", 150.0)); }
    let colors = Palette::PlayerColors();
    for (i, group) in groups.iter().enumerate() {
        for v in group { icon(*v, d::MapBehaviourPatch::Vent.get(), colors.get(i % colors.len()).into(), if to_clean == Some(v.Id()) { size * 0.6 } else { size }); }
    }
    // only the Trickster and the dead see the boxes
    if ghost || Trickster::trickster.get() == me() {
        let sprite = if boxes.is_empty() { Sprite::NULL } else { tor::JackInTheBox::getBoxAnimationSprite(0) };
        for v in &boxes { icon(*v, sprite, if v.isActiveAndEnabled() { YELLOW } else { YELLOW.alpha(0.5) }, Vector3::new(0.5, 0.5, 1.0)); }
    }
    VentNetworks.set(List_List_Vent::made(groups.into_iter().map(List_Vent::made)));
}

own_fn! { pub fn tick = call Net::M_Postfix; (map: MapBehaviour) {
    if map.infectedOverlay().gameObject().activeSelf() && me().Data().IsDead() && o::deadImpsBlockSabotage.on() { map.Close(); }
    let here = map.HerePoint().transform();
    let at = here.localPosition();
    stay_at(here, Vector3::new(at.x, at.y, ABOVE));
    let ship = d::MapUtilities::CachedShipStatus.get();
    if ship.alive() {
        let m = Map { of: map, scale: ship.MapScale(), flip: if ship.transform().localScale().x < 0.0 { -1.0 } else { 1.0 } };
        step!("people", people(&m));
        // vents hardly change: four times a second, and at once when the map opens
        static LAST: MainCell<Cell<f32>> = MainCell::new(Cell::new(-1.0));
        let now = engine::real_time();
        if now < LAST.get() || now - LAST.get() > 0.25 { LAST.set(now); step!("vents", vents(&m)); }
    }
    tor::HudManagerUpdate::CloseSettings();
} }
patch! { TICK = MapBehaviour::M_FixedUpdate, (this: MapBehaviour); postfix { tick(this); } }
