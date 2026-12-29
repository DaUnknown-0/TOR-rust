//! HauntMenuMinigamePatch.cs: what the dead see of those they follow.
use tor_rules::prelude::*;
use tor::HauntMenuMinigamePatch as Net;

fn normal() -> bool { GameOptionsManager::Instance().currentGameOptions().GameMode() == GameModes::Normal }

// Show the role name instead of just Crewmate / Impostor
own_fn! { pub fn filter_text = call Net::M_Postfix; (menu: HauntMenuMinigame) {
    let target = menu.HauntTarget();
    if !normal() || !target.alive() { return; }
    let role = if d::TORMapOptions::ghostsSeeRoles.get() { info::main_role(target).map_or(String::new(), |r| RoleInfoBody::of(&r).name.get().to_string()) } else { String::new() };
    menu.FilterText().set_text(if target.Data().IsDead() { format!("{role} Ghost") } else { role });
} }
patch! { TEXT = HauntMenuMinigame::M_SetFilterText, (this: HauntMenuMinigame); postfix { filter_text(this); } }
// The impostor filter now includes neutral roles
patch! { FILTER = HauntMenuMinigame::M_MatchesFilter, (this: HauntMenuMinigame, pc: PlayerControl) -> (result: bool); postfix {
    if !normal() || this.filterMode() != HauntMenuMinigame_HauntFilters::Impostor { return; }
    result = !pc.Data().IsDead() && (pc.Data().Role().IsImpostor() || info::getRoleInfoForPlayer(pc, false).to_vec().iter().any(|r| RoleInfoBody::of(r).isNeutral.get()));
} }
// Shows the "haunt evil roles button"
patch! { START = HauntMenuMinigame::M_Start, (this: HauntMenuMinigame); prefix {
    if !normal() || !d::TORMapOptions::ghostsSeeRoles.get() { return Run; }
    this.FilterButtons().get(0).gameObject().SetActive(true);
    let shown: Vec<PassiveButton> = this.FilterButtons().iter().filter(|b| b.isActiveAndEnabled()).collect();
    let (n, edge) = (shown.len() as i32, 0.6 * shown.len() as f32);
    for (i, b) in shown.iter().enumerate() {
        let (t, x) = (b.transform(), FloatRange::SpreadToEdges_Single_Single_Int32_Int32(-edge, edge, i as i32, n));
        let at = t.localPosition();
        t.set_localPosition(Vector3::new(x, at.y, at.z));
    }
    Skip
} }
// Moves the haunt menu a bit further down
patch! { LOWER = HauntMenuMinigame::M_FixedUpdate, (this: HauntMenuMinigame); postfix {
    if !normal() || !me().Data().Role().IsImpostor() || Vampire::vampire.get() == me() { return; }
    let t = this.transform();
    stay_at(t, Vector3::new(-6.0, -1.1, engine::local_position(Obj(t.0)).z));
} }
own_fn! { pub fn haunt_button = call Net::M_showOrHideAbilityButtonPostfix; (button: AbilityButton) {
    if !me().alive() || !me().Data().alive() || !me().Data().IsDead() { return; }
    let mode = crate::death::hide_n_seek_of_the_game() || d::PropHunt::isPropHuntGM.get() || d::HideNSeek::isHideNSeekGM.get();
    if !mode && !o::finishTasksBeforeHauntingOrZoomingOut.on() { return; }
    // player has haunt button.
    let (done, all) = history::tasks(me().Data());
    let on = mode || all - done <= 0;
    if engine::active_self(button.gameObject()) != on { if on { button.Show() } else { button.Hide() } }
} }
patch! { ABILITY = AbilityButton::M_Update, (this: AbilityButton); postfix { haunt_button(this); } }
