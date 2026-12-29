//! CustomButton.cs: the round buttons of the roles, of The Other Roles and of its mods.
use d::CustomButton::{buttons, Action2Keycode, Action3Keycode, Desat};
use tor::CustomButton as Net;
use tor_rules::prelude::*;

/// The numbers of a running effect
pub const RUNNING: Color = Color::new(0.0, 0.8, 0.0, 1.0);

// The two constructors. A button of another mod brings .NET delegates, one of ours Rust functions: both run through own::call and own::ask.
own_fn! { pub fn with_effect = new "TheOtherRoles.Objects.CustomButton|action,ask,ask,action,UnityEngine.Sprite,UnityEngine.Vector3,HudManager,UnityEngine.KeyCode?,bool,float,action,bool,string";
    (OnClick: Managed, HasButton: Managed, CouldUse: Managed, OnMeetingEnds: Managed, picture: Sprite, PositionOffset: Vector3, hudManager: HudManager, hotkey: Option<i32>, HasEffect: bool, EffectDuration: f32, OnEffectEnds: Managed, mirror: bool, buttonText: Str) -> CustomButton {
    let kill = hudManager.KillButton();
    let action: ActionButton = instantiate(kill, kill.transform().parent()).up();
    let face = action.graphic();
    let this = CustomButtonBody {
        actionButton: Var::holding(action), actionButtonGameObject: Var::holding(action.gameObject()), actionButtonRenderer: Var::holding(face), actionButtonMat: Var::holding(face.material()), actionButtonLabelText: Var::holding(action.buttonLabelText()),
        PositionOffset: Var::holding(PositionOffset), Timer: Var::holding(16.2), InitialOnClick: Var::holding(OnClick.clone()), OnClick: Var::holding(OnClick), OnMeetingEnds: Var::holding(OnMeetingEnds), HasButton: Var::holding(HasButton), CouldUse: Var::holding(CouldUse), OnEffectEnds: Var::holding(OnEffectEnds),
        HasEffect: Var::holding(HasEffect), EffectDuration: Var::holding(EffectDuration), showButtonText: Var::holding(face.sprite() == picture || !buttonText.is_empty()), Sprite: Var::holding(picture), hudManager: Var::holding(hudManager), mirror: Var::holding(mirror),
        hotkey: Var::holding(hotkey), originalHotkey: Var::holding(hotkey), buttonText: Var::holding(buttonText), ..Default::default()
    }.make();
    buttons.get().add(&this);
    let press = action.get::<PassiveButton>();
    press.set_OnClick(Button_ButtonClickedEvent::new());
    let b = this.clone();
    press.OnClick().AddListener(unity_action(move || onClickEvent(b.clone())));
    setActive(this.clone(), false);
    this
} }
own_fn! { pub fn plain = new "TheOtherRoles.Objects.CustomButton|action,ask,ask,action,UnityEngine.Sprite,UnityEngine.Vector3,HudManager,UnityEngine.KeyCode?,bool,string";
    (OnClick: Managed, HasButton: Managed, CouldUse: Managed, OnMeetingEnds: Managed, picture: Sprite, PositionOffset: Vector3, hudManager: HudManager, hotkey: Option<i32>, mirror: bool, buttonText: Str) -> CustomButton {
    with_effect(OnClick, HasButton, CouldUse, OnMeetingEnds, picture, PositionOffset, hudManager, hotkey, false, 0.0, Managed::NULL, mirror, buttonText)
} }

/// How long the own player still wears handcuffs that he knows of
fn known_cuffs() -> f32 { d::Deputy::handcuffedKnows.get().get(&me().PlayerId()).unwrap_or(0.0) }

own_fn! { pub fn onClickEvent = call Net::M_onClickEvent; (this: CustomButton) {
    let b = CustomButtonBody::of(&this);
    if !(b.Timer.get() < 0.0 && own::ask(&b.HasButton.get()) && own::ask(&b.CouldUse.get())) { return; }
    b.actionButtonRenderer.get().set_color(Color::new(1.0, 1.0, 1.0, 0.3));
    own::call(&b.OnClick.get());
    // Deputy skip onClickEvent if handcuffed
    if known_cuffs() > 0.0 { return; }
    if b.HasEffect.get() && !b.isEffectActive.get() {
        b.DeputyTimer.set(b.EffectDuration.get());
        b.Timer.set(b.EffectDuration.get());
        b.actionButton.get().cooldownTimerText().set_color(RUNNING);
        b.isEffectActive.set(true);
    }
} }

/// Buttons whose object went with an old HUD leave the list.
fn drop_dead() {
    let all = buttons.get();
    for i in (0..all.len()).rev() { if !CustomButtonBody::of(&all.own().get(i)).actionButton.get().alive() { all.own().remove_at(i); } }
}
/// Every button of the list, also those that are added on the way. A mistake in one of them leaves the others alone.
fn each(f: impl Fn(&CustomButton)) {
    let all = buttons.get();
    let mut i = 0;
    while i < all.len() { let b = all.own().get(i); step!("button", f(&b)); i += 1; }
}
own_fn! { pub fn HudUpdate = call Net::M_HudUpdate; () { drop_dead(); each(|b| Update(b.clone())); } }
own_fn! { pub fn MeetingEndedUpdate = call Net::M_MeetingEndedUpdate; () {
    drop_dead();
    each(|b| { own::call(&CustomButtonBody::of(b).OnMeetingEnds.get()); Update(b.clone()); });
} }
own_fn! { pub fn ResetAllCooldowns = call Net::M_ResetAllCooldowns; () {
    each(|this| {
        let b = CustomButtonBody::of(this);
        b.Timer.set(b.MaxTimer.get());
        b.DeputyTimer.set(b.MaxTimer.get());
        Update(this.clone());
    });
} }

/// The key the player has set for one of the actions of the game. C# stops the whole reset of the round when there is none.
fn key_of(action: i32) -> Option<i32> {
    let map = ReInput::players().GetPlayer(0).controllers().maps().GetFirstButtonMapWithAction(action, true);
    if map.is_null() { return None; }
    let name = map.elementIdentifierName().to_string().replace(' ', "");
    (0..510).find(|k| KeyCode(*k).name().is_some_and(|n| n == name))
}
own_fn! { pub fn ReloadHotkeys = call Net::M_ReloadHotkeys; () {
    for b in buttons.get().to_vec() {
        let b = CustomButtonBody::of(&b);
        let key = match KeyCode(b.originalHotkey.get().unwrap_or(0)) {
            // Q button is used only for killing! This rebinds every button that would use Q to use the currently set killing button in among us.
            KeyCode::Q => key_of(8),
            // F is the default ability button. All buttons that would use F now use the ability button.
            KeyCode::F => key_of(49),
            KeyCode::G => Some(Action2Keycode.get().0),
            KeyCode::H => Some(Action3Keycode.get().0),
            _ => continue,
        };
        if key.is_some() { b.hotkey.set(key); }
    }
} }

own_fn! { pub fn setActive = call Net::M_setActive; (this: CustomButton, isActive: bool) {
    let b = CustomButtonBody::of(&this);
    stay_shown(b.actionButtonGameObject.get(), isActive);
    let face = b.actionButtonRenderer.get();
    if face.enabled() != isActive { face.set_enabled(isActive); }
} }

/// The left edge of the screen, where the mirrored buttons stand
fn left() -> f32 { let c = Camera::main(); 0.05 - CameraSafeArea::GetSafeOrthographicSize(c) * c.aspect() * 1.7 }
fn effect_ends(b: &CustomButtonBody) {
    b.isEffectActive.set(false);
    b.actionButton.get().cooldownTimerText().set_color(Palette::EnabledColor());
    own::call(&b.OnEffectEnds.get());
}
extern "C" fn show_cuffs(_: usize) { let _ = guard(|| Deputy::setHandcuffedKnows(true, u8::MAX)); }

own_fn! { pub fn Update = call Net::M_Update; (this: CustomButton) {
    let b = CustomButtonBody::of(&this);
    let me = me();
    let (hud, action, face, label) = (b.hudManager.get(), b.actionButton.get(), b.actionButtonRenderer.get(), b.actionButtonLabelText.get());
    if me.Data().is_null() || MeetingHud::Instance().alive() || ExileController::Instance().alive() || !own::ask(&b.HasButton.get()) { return setActive(this.clone(), false); }
    setActive(this.clone(), hud.UseButton().isActiveAndEnabled() || hud.PetButton().isActiveAndEnabled());

    let running = || b.HasEffect.get() && b.isEffectActive.get();
    let free = !me.inVent() && me.moveable();
    let dt = engine::delta_time();
    // This had to be reordered, so that the handcuffs do not stop the underlying timers from running
    if b.DeputyTimer.get() >= 0.0 && (running() || free) { b.DeputyTimer.set(b.DeputyTimer.get() - dt); }
    if b.DeputyTimer.get() <= 0.0 && running() { effect_ends(b); }
    if b.isHandcuffed.get() { return setActive(this.clone(), false); }

    if face.sprite() != b.Sprite.get() { face.set_sprite(b.Sprite.get()); }
    let shown = b.showButtonText.get();
    if shown { let t = b.buttonText.get(); if !t.is_empty() && label.text().units() != t.units() { action.OverrideText(t); } }
    if label.enabled() != shown { label.set_enabled(shown); } // Only show the text if it's a kill button
    if hud.UseButton().alive() {
        let mut at = engine::local_position(hud.UseButton().transform().obj());
        if b.mirror.get() { at.x = left(); }
        stay_at(action.transform(), at + b.PositionOffset.get());
    }
    let usable = own::ask(&b.CouldUse.get());
    let color = if usable { Palette::EnabledColor() } else { Palette::DisabledClear() };
    if face.color() != color { face.set_color(color); }
    say_in(label, color);
    b.actionButtonMat.get().SetFloat_Int32_Single(desat(), if usable { 0.0 } else { 1.0 });

    // Make sure role draft has finished or isnt running
    if b.Timer.get() >= 0.0 && !d::RoleDraft::isRunning.get() && (running() || free) { b.Timer.set(b.Timer.get() - dt); }
    if b.Timer.get() <= 0.0 && running() { effect_ends(b); }
    action.SetCoolDown(b.Timer.get(), if running() { b.EffectDuration.get() } else { b.MaxTimer.get() });

    // Trigger OnClickEvent if the hotkey is being pressed down
    if b.hotkey.get().is_some_and(|k| Input::GetKeyDown(KeyCode(k))) { onClickEvent(this.clone()); }
    // Deputy disable the button and display Handcuffs instead...
    if d::Deputy::handcuffedPlayers.get().contains(&me.PlayerId()) { b.OnClick.set(il2::host::action(show_cuffs, 0)); } else { b.OnClick.set(b.InitialOnClick.get()); }
} }

fn desat() -> i32 { if Desat.get() == 0 { Desat.set(Shader::PropertyToID("_Desat")); } Desat.get() }
