//! UpdatePatch.cs: names, the timers of the roles and the buttons of the game, once a frame.
//! The Other Roles writes every name plain and then colours and extends it in four functions. Here the result is made first and written when
//! the label says something else.
use tor_rules::prelude::*;
use tor::HudManagerUpdatePatch as Net;

fn is(role: &Var<PlayerControl>, p: PlayerControl) -> bool { role.get().alive() && role.get() == p }
fn dead(role: &Var<PlayerControl>) -> bool { let p = role.get(); !p.alive() || p.Data().IsDead() }
fn meeting() -> Option<MeetingHud> { MeetingHud::Instance().live() }
fn cuffed() -> bool { Deputy::handcuffedKnows.get().get(&me().PlayerId()).is_some_and(|t| t > 0.0) }

// ---------------------------------------------------------------------------------------------- names

/// The colour of my own role. This runs through the patches of all role mods: four times a second is enough.
fn my_color() -> Color {
    static LAST: MainCell<Cell<(f32, u8, Color)>> = MainCell::new(Cell::new((-1.0, 255, WHITE)));
    let (now, id, (at, of, color)) = (engine::real_time(), me().PlayerId(), LAST.get());
    if of == id && at >= 0.0 && now >= at && now < at + 0.25 { return color; }
    let color = info::main_role(me()).map_or(WHITE, |r| RoleInfoBody::of(&r).color.get());
    LAST.set((now, id, color));
    color
}
/// What the names look like to me right now.
struct Look { me: PlayerControl, impostor: bool, dead: bool, mine: Color }
impl Look {
    fn color(&self, p: PlayerControl) -> Color {
        let am = |r: &Var<PlayerControl>| is(r, self.me);
        // the Impostors need the Spy name to be colored
        if self.impostor && (is(&Spy::spy, p) || Sidekick::wasTeamRed.get() && is(&Sidekick::sidekick, p) || Jackal::wasTeamRed.get() && is(&Jackal::jackal, p)) { return Spy::color.get(); }
        // Sidekick can see the jackal
        if am(&Sidekick::sidekick) { if p == self.me { return Sidekick::color.get(); } if is(&Jackal::jackal, p) { return Jackal::color.get(); } }
        if am(&Deputy::deputy) { if p == self.me { return Deputy::color.get(); } if Deputy::knowsSheriff.get() && is(&Sheriff::sheriff, p) { return Sheriff::color.get(); } }
        // Jackal can see his sidekick
        else if am(&Jackal::jackal) && [&Jackal::jackal, &Sidekick::sidekick, &Jackal::fakeSidekick].iter().any(|r| is(r, p)) { return Jackal::color.get(); }
        if p == self.me { return self.mine; }
        if self.impostor && p.Data().Role().IsImpostor() { Palette::ImpostorRed() } else { WHITE }
    }
    fn mafia(&self, p: PlayerControl) -> &'static str {
        if !self.impostor { "" } else if is(&Godfather::godfather, p) { " (G)" } else if is(&Mafioso::mafioso, p) { " (M)" } else if is(&Janitor::janitor, p) { " (J)" } else { "" }
    }
    /// What stands behind the name everywhere.
    fn tags(&self, p: PlayerControl, to: &mut String) {
        let (a, b) = (Lovers::lover1.get(), Lovers::lover2.get());
        if a.alive() && b.alive() && (a == self.me || b == self.me) && (p == a || p == b) { *to += &cs(Lovers::color.get(), " ♥"); }
        if is(&Lawyer::lawyer, self.me) && is(&Lawyer::target, p) { *to += &cs(Lawyer::color.get(), " §"); }
        if is(&Thief::formerThief, p) && (p == self.me || self.dead) { *to += &cs(Thief::color.get(), " $"); }
    }
}
/// The age behind the name of the Mini. None: nothing to add now.
fn age() -> Option<String> {
    let mini = Mini::mini.get();
    if !mini.alive() || Camouflager::camouflageTimer.get() > 0.0 || Helpers::MushroomSabotageActive() || is(&Morphling::morphling, mini) && Morphling::morphTimer.get() > 0.0 || is(&Ninja::ninja, mini) && Ninja::isInvisble.get() || d::SurveillanceMinigamePatch::nightVisionIsActive.get() { return None; }
    let (grown, at_meeting) = (Mini::growingProgress(), Mini::ageOnMeetingStart.get() as i32);
    let years = if !Mini::isGrowingUpInMeeting.get() && meeting().is_some() && at_meeting != 0 && at_meeting < 18 { at_meeting } else if grown != 1.0 { (grown * 18.0).floor() as i32 } else { return None };
    Some(format!(" <color=#FAD934FF>({years})</color>"))
}
fn names() {
    let me = me();
    let look = Look { me, impostor: me.Data().Role().IsImpostor(), dead: me.Data().IsDead(), mine: my_color() };
    let morph = Morphling::morphTarget.get().live().filter(|_| Morphling::morphTimer.get() > 0.0);
    let areas: Vec<(u8, TextMeshPro)> = meeting().map_or_else(Vec::new, |m| m.playerStates().iter().map(|a| (a.TargetPlayerId(), a.NameText())).filter(|a| a.1.alive()).collect());
    let age = age();
    let shielded = Medic::shielded.get().live().filter(|p| !areas.is_empty() && Medic::medic.get().alive() && Medic::shieldVisible(*p));
    let bracket = |s: &str| cs(Medic::color.get(), s);
    let mut text = String::new();
    for data in GameData::Instance().AllPlayers().iter() {
        let (p, id, name) = (data.Object(), data.PlayerId(), data.PlayerName().to_string());
        let area = areas.iter().find(|a| a.0 == id).map(|a| a.1);
        if !p.alive() { if let Some(l) = area { say(l, &name); say_in(l, WHITE); } continue; }
        let (color, mafia, young) = (look.color(p), look.mafia(p), age.as_deref().filter(|_| is(&Mini::mini, p)));
        let label = p.cosmetics().nameText();
        text.clear();
        // the tag of the Mafia comes with the name, even where the names are hidden
        if !mafia.is_empty() { text += &name; }
        else if !Helpers::hidePlayerName(me, p) { match morph { Some(m) if is(&Morphling::morphling, p) => text += &m.Data().PlayerName().to_string(), _ => text += &name } }
        text += mafia;
        look.tags(p, &mut text);
        if let Some(a) = young.or(age.as_deref().filter(|_| is(&Morphling::morphling, p) && morph == Some(Mini::mini.get()))) { text += a; }
        say(label, &text);
        say_in(label, color.alpha(Chameleon::visibility(id)));

        let Some(label) = area else { continue };
        text.clear();
        if shielded == Some(p) { text += &bracket("["); }
        text += &name;
        text += mafia;
        look.tags(p, &mut text);
        // Display lighter / darker color for all alive players
        if d::TORMapOptions::showLighterDarker.get() { text += if Helpers::isLighterColor(p) { " (L)" } else { " (D)" }; }
        if shielded == Some(p) { text += &bracket("]"); }
        if let Some(a) = young { text += a; }
        say(label, &text);
        say_in(label, color);
    }
}

// ---------------------------------------------------------------------------------------------- the rest of a frame

fn shield() { if Medic::shielded.get().alive() && (dead(&Medic::shielded) || dead(&Medic::medic)) { Medic::shielded.set(PlayerControl::NULL); } }
fn timers() {
    let dt = engine::delta_time();
    for t in [&Hacker::hackerTimer, &Trickster::lightsOutTimer, &Tracker::corpsesTrackingTimer, &Ninja::invisibleTimer, &d::HideNSeek::timer] { t.set(t.get() - dt); }
    let cuffs = Deputy::handcuffedKnows.get();
    if cuffs.len() > 0 { for (id, t) in cuffs.to_vec() { cuffs.set(&id, &(t - dt)); } }
}
fn show(b: impl Is<ActionButton>, on: bool) { let b: ActionButton = b.up(); if engine::active_self(b.gameObject()) != on { if on { b.Show() } else { b.Hide() } } }
const USE_VENT: i32 = 50; // RewiredConsts.Action.UseVent
fn vent_key() -> bool {
    static PLAYER: MainCell<Held<Obj>> = MainCell::new(Held::new(Obj::NULL));
    if PLAYER.get().is_null() { PLAYER.set(il2::thunk!("call|Rewired.ReInput+PlayerHelper|GetPlayer|int" => Obj, il2::thunk!("sget|Rewired.ReInput|players" => Obj) => Obj, 0 => i32)); }
    il2::thunk!("call|Rewired.Player|GetButtonDown|int" => bool, PLAYER.get() => Obj, USE_VENT => i32)
}
fn buttons(hud: HudManager) {
    let (me, open) = (me(), meeting().is_some());
    let (impostor, ghost, away) = (me.Data().Role().IsImpostor(), me.Data().IsDead(), open || cuffed());
    if impostor { show(hud.KillButton(), !(away || is(&Vampire::vampire, me) || is(&Mafioso::mafioso, me) && !dead(&Godfather::godfather) || is(&Janitor::janitor, me))); }
    // Deputy Sabotage, Use and Vent Button Disabling
    show(hud.ReportButton(), !away);
    let vents = Helpers::roleCanUseVents(me);
    if away { show(hud.ImpostorVentButton(), false); } else if vents { show(hud.ImpostorVentButton(), true); }
    if vents && !impostor && vent_key() { hud.ImpostorVentButton().DoClick(); }
    // Meeting hide buttons if needed (used for the map usage, because closing the map would show buttons)
    if open || matches!(d::TORMapOptions::gameMode.get(), CustomGamemodes::HideNSeek | CustomGamemodes::PropHunt) || ghost && o::deadImpsBlockSabotage.on() { show(hud.SabotageButton(), false); }
    if open { show(hud.UseButton(), false); }
    if is(&Trapper::trapper, me) {
        if let Some(r) = hud.MapButton().live().and_then(|b| b.HeldButtonSprite().live()) { let c = if Trapper::playersOnMap.get().len() > 0 { Trapper::color.get() } else { WHITE }; if r.color() != c { r.set_color(c); } }
    }
    // Unity calls it as long as the button is there. A hidden one comes back through `ABILITY` in haunt.rs
    if ghost && !open { if let Some(b) = hud.AbilityButton().live() { if !b.gameObject().activeInHierarchy() { b.Update(); } } }
}
/// Fix dead player's pets being visible by just always updating whether the pet should be visible at all.
fn pets() {
    let ghost = me().Data().IsDead();
    for p in players() {
        let Some(pet) = p.GetPet().live() else { continue };
        let on = (ghost || !p.Data().IsDead()) && !p.inVent();
        let drawn = pet.renderers().iter().next().filter(|r| r.alive()).map_or(on, |r| r.enabled());
        if pet.Visible() != on || drawn != on { pet.set_Visible(on); }
    }
}
own_fn! { pub fn frame = call Net::M_Postfix; (hud: HudManager) {
    if AmongUsClient::Instance().GameState() != InnerNetClient_GameStates::Started || crate::death::hide_n_seek_of_the_game() { return; }
    step!("event", tor::EventUtility::Update());
    step!("buttons of the roles", tor::CustomButton::HudUpdate());
    step!("shield", shield());
    step!("names", names());
    step!("timers", timers());
    step!("buttons", buttons(hud));
    step!("pets", pets());
} }
patch! { FRAME = HudManager::M_Update, (this: HudManager); postfix { frame(this); } }
