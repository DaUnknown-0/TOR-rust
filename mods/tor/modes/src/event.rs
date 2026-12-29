//! EventUtility.cs: the event of the first of April. The Mini can be kicked, and the chat is written backwards.
use tor::EventUtility as Net;
use tor_rules::prelude::*;
use d::EventUtility::*;

picture! { getKickButtonSprite = Net::M_getKickButtonSprite, kickButtonSprite, "EventKickButton.png", 115.0 }
own_fn! { pub fn isEventDate = call Net::M_isEventDate; () -> bool { let c = kit::Clock::now(); (c.month, c.day) == (4, 1) } }
// One Week after the EVENT
own_fn! { pub fn canBeEnabled = call Net::M_canBeEnabled; () -> bool { let c = kit::Clock::now(); c.month == 4 && c.day <= 8 } }
own_fn! { pub fn isEnabled = call Net::M_isEnabled; () -> bool { isEventDate() || canBeEnabled() && !o::enableEventMode.get().is_null() && o::enableEventMode.on() } }
own_fn! { pub fn Load = call Net::M_Load; () {} }
own_fn! { pub fn clearAndReload = call Net::M_clearAndReload; () { kickCounter.set(0); } }
own_fn! { pub fn meetingStartsUpdate = call Net::M_meetingStartsUpdate; () {} }
own_fn! { pub fn meetingEndsUpdate = call Net::M_meetingEndsUpdate; () {} }
own_fn! { pub fn gameStartsUpdate = call Net::M_gameStartsUpdate; () {} }
own_fn! { pub fn gameEndsUpdate = call Net::M_gameEndsUpdate; () {} }
// Every frame: only the Mini can be kicked.
own_fn! { pub fn Update = call Net::M_Update; () {
    let mini = Mini::mini.get();
    if !mini.alive() || !isEnabled() { return currentTarget.set(PlayerControl::NULL); }
    let others = List_PlayerControl::made(players().filter(|p| *p != mini));
    currentTarget.set(PlayerControlFixedUpdatePatch::setTarget(false, false, &others, PlayerControl::NULL));
    PlayerControlFixedUpdatePatch::setPlayerOutline(currentTarget.get(), YELLOW);
} }
own_fn! { pub fn kickTarget = call Net::M_kickTarget; () {
    // send rpc to kick target
    let (me, target) = (me(), currentTarget.get());
    let distance = 1.0 + random_unit() as f32 * 1.5; // 1- 2.5
    send(CustomRPC::EventKick, |w| { w.Write_Byte(me.PlayerId()); w.Write_Byte(target.PlayerId()); w.Write_Single(distance); });
    handleKick(me, target, distance);
} }
own_fn! { pub fn handleKick = call Net::M_handleKick; (source: PlayerControl, target: PlayerControl, kickDistance: f32) {
    if currentlyKicking.get() || !isEnabled() { return; }
    kickCounter.set(kickCounter.get() + 1);
    // actual movement, canceled if meeting started
    let too_heavy = Mini::growingProgress() * 18.0 >= o::eventHeavyAge.float() || kickCounter.get() as f32 > o::eventKicksPerRound.float();
    let (source, target) = if too_heavy { (Mini::mini.get(), source) } else { (source, target) }; // boing flip
    SoundEffectsManager::playAtPosition("fail", target.GetTruePosition(), 3.0, 3.0, false);
    if target == me() { target.set_moveable(false); target.NetTransform().Halt(); }
    let way = target.transform().position() - source.transform().position();
    let length = (way.x * way.x + way.y * way.y + way.z * way.z).sqrt();
    let way = if length > 1e-5 { Vector2::new(way.x / length, way.y / length) } else { Vector2::new(0.0, 0.0) };
    let from: Vector2 = target.transform().position().into();
    lerp(HudManager::Instance(), 3.0, move |p| {
        let done = 1.0 - (1.0 - p).powi(4);
        currentlyKicking.set(true);
        if MeetingHud::Instance().alive() { return currentlyKicking.set(false); }
        if !target.alive() { return currentlyKicking.set(p < 1.0); }
        let mut angle = 360.0 * 4.0 * done * if way.x > 0.0 { 1.0 } else { -1.0 };
        if p == 1.0 {
            if target == me() { target.set_moveable(true); target.NetTransform().RpcSnapTo(target.transform().position().into()); }
            angle = 0.0;
            currentlyKicking.set(false);
            target.NetTransform().Halt();
        }
        target.transform().SetLocalEulerAngles(Vector3::new(0.0, 0.0, angle), RotationOrder::OrderXYZ);
        // move the player:
        let here = target.GetTruePosition();
        if !PhysicsHelpers::AnythingBetween(here, here + way, Constants::ShipAndObjectsMask(), false) { target.transform().set_position((from + way * (done * kickDistance)).into()); }
    });
} }
patch! { BACKWARDS = ChatController::M_AddChat, (this: ChatController, from: PlayerControl, text: Str, censor: bool); while { isEnabled() } prefix {
    if !text.0.is_null() { text = Str::new(&text.to_string().chars().rev().collect::<String>()); }
    Run
} }
