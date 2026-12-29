//! HideNSeekGM.cs (the mode "TOR Hide N Seek") and GameModePatches.cs (the button in the lobby that goes through the modes).
use tor_rules::prelude::*;

pub mod seek {
    use tor::HideNSeek as Net;
    use tor_rules::prelude::*;
    use d::HideNSeek::*;
    /// The local player in this mode: Some(hunter).
    fn local() -> Option<bool> { me().live().filter(|_| isHideNSeekGM.get()).map(|p| p.Data().Role().IsImpostor()) }
    own_fn! { pub fn isHunter = call Net::M_isHunter; () -> bool { local() == Some(true) } }
    own_fn! { pub fn isHunted = call Net::M_isHunted; () -> bool { local() == Some(false) } }
    own_fn! { pub fn getHunters = call Net::M_getHunters; () -> List_PlayerControl { List_PlayerControl::made(players().filter(|p| p.Data().Role().IsImpostor())) } }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        isHideNSeekGM.set(d::TORMapOptions::gameMode.get() == CustomGamemodes::HideNSeek);
        if let Some(t) = timerText.get().live() { destroy(t.gameObject()); }
        timerText.clear();
        destroy(polusVent.get());
        polusVent.clear();
        isWaitingTimer.set(true);
        startTime.set(utc_now());
        timer.set(o::hideNSeekTimer.float() * 60.0);
        hunterVision.set(o::hideNSeekHunterVision.float());
        huntedVision.set(o::hideNSeekHuntedVision.float());
        taskWinPossible.set(o::hideNSeekTaskWin.on());
        taskPunish.set(o::hideNSeekTaskPunish.float());
        impNumber.set(round(o::hideNSeekHunterCount.float()));
        canSabotage.set(o::hideNSeekCanSabotage.on());
        killCooldown.set(o::hideNSeekKillCooldown.float());
        hunterWaitingTime.set(o::hideNSeekHunterWaiting.float());
        super::hunter::clearAndReload();
        super::hunted::clearAndReload();
    } }
}
pub mod hunter {
    use tor::Hunter as Net;
    use tor_rules::prelude::*;
    use d::Hunter::*;
    own_fn! { pub fn isLightActive = call Net::M_isLightActive; (playerId: u8) -> bool { lightActive.get().contains(&playerId) } }
    picture! { getArrowSprite = Net::M_getArrowSprite, buttonSpriteArrow, "HideNSeekArrowButton.png", 115.0 }
    picture! { getLightSprite = Net::M_getLightSprite, buttonSpriteLight, "LighterButton.png", 115.0 }
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        for a in localArrows.get().to_vec() { destroy_arrow(&a); }
        localArrows.set(new());
        lightActive.set(new());
        arrowActive.set(false);
        lightCooldown.set(o::hunterLightCooldown.float());
        lightDuration.set(o::hunterLightDuration.float());
        lightVision.set(o::hunterLightVision.float());
        lightPunish.set(o::hunterLightPunish.float());
        AdminCooldown.set(o::hunterAdminCooldown.float());
        AdminDuration.set(o::hunterAdminDuration.float());
        AdminPunish.set(o::hunterAdminPunish.float());
        ArrowCooldown.set(o::hunterArrowCooldown.float());
        ArrowDuration.set(o::hunterArrowDuration.float());
        ArrowPunish.set(o::hunterArrowPunish.float());
    } }
}
pub mod hunted {
    use tor::Hunted as Net;
    use tor_rules::prelude::*;
    use d::Hunted::*;
    own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () {
        timeshieldActive.set(new());
        taskPunish.set(false);
        shieldCount.set(round(o::huntedShieldNumber.float()));
        shieldCooldown.set(o::huntedShieldCooldown.float());
        shieldDuration.set(o::huntedShieldDuration.float());
        shieldRewindTime.set(o::huntedShieldRewindTime.float());
    } }
}

/// How many modes there are.
const MODES: i32 = 4;
patch! { LOBBY = LobbyInfoPane::M_Update, (this: LobbyInfoPane); while { !d::LobbyInfoPanePatch::gameModeButton.get().alive() } postfix {
    if !AmongUsClient::Instance().AmHost() { return; }
    let (template, mode) = (GameObject::Find("PRIVATE BUTTON"), GameObject::Find("GameModeText"));
    if !template.alive() || !mode.alive() { return; }
    let g = instantiate(template, template.transform().parent());
    d::LobbyInfoPanePatch::gameModeButton.set(g);
    g.transform().set_localPosition(template.transform().localPosition() + Vector3::new(0.0, 0.65, -2.0));
    g.set_name("TOR GameModeButton");
    let b = g.get::<PassiveButton>();
    let label = move || { if mode.alive() && b.alive() { say(b.buttonText(), &cs(YELLOW, mode.get::<TextMeshPro>().text())); } };
    // the text of the lobby changes a moment later
    let follow = move || lerp(this, 0.1, move |_| label());
    follow();
    let part = move |i: i32| g.transform().GetChild(i).gameObject();
    part(1).get::<SpriteRenderer>().set_color(Color::new(0.1, 0.1, 0.1, 1.0));
    part(2).get::<SpriteRenderer>().set_color(Color::new(0.0, 0.0, 0.0, 1.0));
    b.set_OnClick(Button_ButtonClickedEvent::new());
    b.OnClick().AddListener(unity_action(move || {
        let next = (d::TORMapOptions::gameMode.get().0 + 1) % MODES;
        d::TORMapOptions::gameMode.set(CustomGamemodes(next));
        follow();
        send(CustomRPC::ShareGamemode, |w| w.Write_Byte(next as u8));
        RPCProcedure::shareGamemode(next as u8);
    }));
    let lit = move |on: bool| { part(1).SetActive(on); part(2).SetActive(!on); };
    b.set_OnMouseOver(UnityEvent::new());
    b.OnMouseOver().AddListener(unity_action(move || lit(true)));
    b.set_OnMouseOut(UnityEvent::new());
    b.OnMouseOut().AddListener(unity_action(move || lit(false)));
} }
