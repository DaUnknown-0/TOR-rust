//! RoleDraft.cs: in the intro everybody picks a role, one after the other.
use tor_rules::prelude::*;
use tor::RoleDraft as Net;
use d::RoleDraft::*;
use il2::task::next_frame;
use RoleManagerSelectRolesPatch_RoleAssignmentDataBody as DataBody;

own_fn! { pub fn isEnabled = call Net::M_isEnabled; () -> bool { o::isDraftMode.on() && matches!(d::TORMapOptions::gameMode.get(), CustomGamemodes::Classic | CustomGamemodes::Guesser) } }

patch! { SHOW = IntroCutscene::M_ShowTeam, (this: IntroCutscene, team: List<PlayerControl>, duration: f32) -> (result: Obj); postfix {
    if !isEnabled() { return; }
    // the draft runs as an async function, asked once per frame after the coroutine of the game
    let job = RefCell::new(Box::pin(CoSelectRoles(this)));
    let pick = wait_until(move || match guard(|| job.borrow_mut().as_mut().poll(&mut Context::from_waker(Waker::noop())).is_ready()) {
        Ok(done) => done,
        Err(e) => { error!("Role Draft: {e}"); true } // the game goes on without it
    });
    result = in_turn(&[result, pick]);
} }
use core::{future::Future, task::{Context, Waker}};

/// Between two pictures of the same colour: how bright the screen is while my turn begins.
fn flash(t: f32) -> f32 {
    let (min, max) = (50.0 / 255.0, 230.0 / 255.0);
    if t < 0.5 { (t / 0.5).powi(2) * max } else if t < 1.0 { let p = ((1.0 - t) / 0.5).powi(2); p * max + (1.0 - p) * min } else { min }
}
fn gray(v: f32) -> Color { Color::new(v, v, v, 1.0) }
fn background(on: bool) { let g = GameObject::Find("BackgroundLayer"); if g.alive() { g.SetActive(on); } }

async fn CoSelectRoles(intro: IntroCutscene) {
    isRunning.set(true);
    SoundEffectsManager::play("draft", 1.0, true, true);
    alreadyPicked.get().clear();
    let mut playedAlert = false;
    let title = intro.TeamTitle();
    let feed = instantiate(title, intro.transform());
    feedText.set(feed);
    let at = feed.gameObject().add::<AspectPosition>();
    at.set_Alignment(AspectPosition_EdgeAlignments::LeftTop);
    at.set_DistanceFromEdge(Vector3::new(1.62, 1.2, 0.0));
    at.AdjustPosition();
    feed.transform().set_localScale(Vector3::new(0.6, 0.6, 1.0));
    feed.set_text("<size=200%>Player's Picks:</size>\n\n");
    feed.set_alignment(TextAlignmentOptions::TopLeft);
    feed.set_autoSizeTextContainer(true);
    feed.set_fontSize(3.0);
    feed.set_enableAutoSizing(false);
    title.transform().set_localPosition(title.transform().localPosition() + Vector3::new(1.0, 0.0, 0.0));
    title.set_text("Currently Picking:");
    intro.BackgroundBar().set_enabled(false);
    title.transform().set_localScale(Vector3::new(0.25, 0.25, 1.0));
    title.set_autoSizeTextContainer(true);
    title.set_enableAutoSizing(false);
    title.set_fontSize(5.0);
    title.set_alignment(TextAlignmentOptions::Top);
    intro.ImpostorText().gameObject().SetActive(false);
    background(false);
    for p in UObject::find_all::<PoolablePlayer>(false).iter() { if p.name().to_string().contains("Dummy") { p.gameObject().SetActive(false); } }
    intro.FrontMost().gameObject().SetActive(false);

    if AmongUsClient::Instance().AmHost() { sendPickOrder(); }
    while pickOrder.get().len() == 0 { next_frame().await; }

    let screen = || HudManager::Instance().FullScreen();
    let mut shown = String::new();
    let mut my_turn = false;
    while pickOrder.get().len() > 0 {
        picked.set(false);
        timer.set(0.0);
        let maxTimer = o::draftModeTimeToChoose.float();
        while timer.get() < maxTimer || !picked.get() {
            let order = pickOrder.get();
            if order.len() == 0 { break; }
            timer.set(timer.get() + engine::delta_time());
            let who = if order.own().get(0) == me().PlayerId() {
                if !playedAlert {
                    playedAlert = true;
                    SoundManager::Instance().PlaySound(ShipStatus::Instance().SabotageSound(), false, 1.0, AudioMixerGroup::NULL);
                }
                let now = timer.get();
                screen().set_color(gray(flash(now)));
                if !core::mem::replace(&mut my_turn, true) { background(false); }
                // the choice is only made when it is needed: for the buttons, or because the time is over
                let late = now >= maxTimer;
                if late || !buttons.get().own().any(|b| b.alive()) {
                    let all = offered();
                    if late { sendPick(all[random_place(all.len())].clone().roleId().0 as u8); } else { show_buttons(title, some_of(all)); }
                }
                cs(if now - now.trunc() > 0.5 { Color::new(1.0, 0.0, 0.0, 1.0) } else { YELLOW }, "You!")
            } else {
                my_turn = false;
                screen().set_color(Color::new(0.0, 0.0, 0.0, 1.0));
                format!("Anonymous Player {}", PlayerControl::AllPlayerControls().len() - order.len() + 1)
            };
            let wait = match pickOrder.get().own().to_vec().iter().position(|id| *id == me().PlayerId()) { Some(n) if n > 0 => format!(" ({n} rounds until your turn)"), _ => String::new() };
            let text = format!("{}\n\n\n<size=200%> Currently Picking:</size>\n\n\n<size=250%>{who}</size>\n\n{wait}\nRandom Selection In... {}\n {}",
                cs(WHITE, "<size=280%>Welcome to the Role Draft!</size>"), (maxTimer + 1.0 - timer.get()) as i32, if SoundManager::MusicVolume() > -80.0 { "♫ Music: Ultimate Superhero 3 - Kenët & Rez ♫" } else { "" });
            if text != shown { title.set_text(&text); shown = text; }
            next_frame().await;
        }
    }
    screen().set_color(Color::new(0.0, 0.0, 0.0, 1.0));
    intro.FrontMost().gameObject().SetActive(true);
    background(true);
    if AmongUsClient::Instance().AmHost() {
        // through the directory: the pacing of Forgotten Fixes holds these back
        crate::assign::assignRoleTargets(own::null()); // Lawyer & Prosecutor
        if crate::assign::isGuesserGamemode() { crate::assign::assignGuesserGamemode(); }
        crate::assign::assignModifiers();
    }
    let mut myTimer = 0.0;
    while myTimer < 3.0 {
        myTimer += engine::delta_time();
        intro.FrontMost().set_color(Color::new(0.0, 0.0, 0.0, myTimer / 3.0));
        next_frame().await;
    }
    SoundEffectsManager::stop("draft");
    isRunning.set(false);
}

fn random_place(n: usize) -> usize { shuffled((0..n).collect::<Vec<_>>())[0] }
/// Some of the roles go, so that it is not always the same choice.
fn some_of(all: Vec<RoleInfo>) -> Vec<RoleInfo> {
    if all.len() as f32 <= o::draftModeAmountOfChoices.float() { return all; }
    let keep = &shuffled((0..all.len()).collect::<Vec<_>>())[..o::draftModeAmountOfChoices.float() as usize];
    all.into_iter().enumerate().filter(|(i, _)| keep.contains(i)).map(|(_, r)| r).collect()
}
/// The roles I can take now: what the settings give, what is still free, and what has to come because of its 100%.
fn offered() -> Vec<RoleInfo> {
    let impostor = |p: PlayerControl| p.alive() && p.Data().Role().IsImpostor();
    let am_impostor = impostor(me());
    let everybody = PlayerControl::AllPlayerControls().len() as i32;
    let impostorCount = players().filter(|p| impostor(*p)).count() as i32;
    let data = crate::assign::getRoleAssignmentData();
    let data = DataBody::of(&data);
    let [imp, neutral, crew] = [&data.impSettings, &data.neutralSettings, &data.crewSettings].map(|r| r.get());
    crew.own().set(RoleId::Sheriff.0 as u8, o::sheriffSpawnRate.pick());
    if o::sheriffSpawnRate.pick() > 0 { crew.own().set(RoleId::Deputy.0 as u8, o::deputySpawnRate.pick()); }
    let picks = alreadyPicked.get().to_vec();
    let order = pickOrder.get().to_vec();
    let [imps_ahead, impsPicked, neutralsPicked] = {
        let picks = |f: &dyn Fn(&RoleInfo) -> bool| picks.iter().filter(|id| d::RoleInfo::roleInfoById.get().own().get(&RoleId(**id as i32)).is_some_and(|r| f(&r))).count() as i32;
        [order.iter().filter(|id| impostor(Helpers::playerById(**id))).count() as i32, picks(&|r| r.isImpostor()), picks(&|r| RoleInfoBody::of(r).isNeutral.get())]
    };
    let always = |r: &Dict_u8_i32| r.to_vec().iter().filter(|r| r.1 == 10).count() as i32;
    let always_picked = |r: &Dict_u8_i32| picks.iter().filter(|id| r.own().get(id) == Some(10)).count() as i32;
    let fill = o::crewmateRolesFill.on();
    let (prosecutor, lawyer) = (o::lawyerIsProsecutorChance.pick(), o::lawyerSpawnRate.pick());
    let mafia = o::mafiaSpawnRate.pick() > 0 && GameOptionsManager::Instance().currentGameOptions().NumImpostors() >= 3;
    let guessers = d::TORMapOptions::gameMode.get() != CustomGamemodes::Guesser;

    // Impostors
    let impsMax = o::impostorRolesCountMax.pick();
    let impsMin = o::impostorRolesCountMin.pick().min(impsMax);
    let imps100 = always(&imp).min(impsMax) - always_picked(&imp);
    // Crew and neutrals
    let crewPicked = picks.len() as i32 - impsPicked - neutralsPicked;
    let neutralsMax = o::neutralRolesCountMax.pick();
    let neutrals100 = always(&neutral);
    let neutralsMin = o::neutralRolesCountMin.pick().max(neutrals100).min(neutralsMax);
    // without filling up with roles, and with the allowed number of crew roles gone, only the plain Crewmate is left
    let crewLimit = everybody - impostorCount - if neutralsMin > neutrals100 { neutralsMin } else { neutrals100.min(neutralsMax) };
    let maxCrew = if fill { o::crewmateRolesCountMax.pick().min(crewLimit) } else { crewLimit };
    let crewmatesLeft = order.len() as i32 - imps_ahead;
    let any_neutral = neutralsMin - neutrals100 > neutralsPicked;
    let neutrals100Picked = always_picked(&neutral);
    let neutrals_due = neutrals100.min(neutralsMax) - neutrals100Picked;
    let crew_due = always(&crew).min(maxCrew) - always_picked(&crew);

    let fits = |info: &RoleInfo| -> bool {
        let b = RoleInfoBody::of(info);
        let (role, is_neutral) = (b.roleId.get(), b.isNeutral.get());
        let id = role.0 as u8;
        if b.isModifier.get() || am_impostor != info.isImpostor() { return false; }
        if [&neutral, &imp, &crew].iter().any(|r| r.own().get(&id) == Some(0)) { return false; }
        if match role {
            RoleId::Janitor | RoleId::Godfather | RoleId::Mafioso => !mafia,
            RoleId::Sidekick | RoleId::Pursuer => true,
            RoleId::Deputy => !Sheriff::sheriff.get().alive(),
            RoleId::Spy => impostorCount < 2,
            RoleId::Prosecutor => prosecutor == 0 || lawyer == 0,
            RoleId::Lawyer => prosecutor == 10 || lawyer == 0,
            RoleId::EvilGuesser | RoleId::NiceGuesser => !guessers,
            RoleId::Crewmate => fill,
            _ => false,
        } { return false; }
        if picks.contains(&id) && role != RoleId::Crewmate { return false; }
        let sure = |r: &Dict_u8_i32| r.own().get(&id) == Some(10);
        if am_impostor {
            if imps100 >= imps_ahead && !sure(&imp) { return false; }
            if impsMin - impsPicked >= imps_ahead && role == RoleId::Impostor { return false; }
            if impsPicked >= impsMax && role != RoleId::Impostor { return false; }
        } else {
            if crewPicked >= crewLimit && !is_neutral && role != RoleId::Crewmate { return false; }
            if neutralsPicked >= neutralsMax && is_neutral { return false; }
            // more neutrals needed: no crew, even with 100%
            if crewmatesLeft <= neutralsMin - neutralsPicked && !is_neutral { return false; }
            let free = any_neutral && is_neutral;
            if (neutrals_due >= crewmatesLeft || is_neutral && neutrals_due >= neutralsMax - neutralsPicked) && neutrals100Picked < neutralsMax && !sure(&neutral) { return false; }
            if !free && crew_due >= crewmatesLeft && !sure(&crew) { return false; }
            if !free && neutrals_due + crew_due >= crewmatesLeft && !sure(&crew) && !sure(&neutral) { return false; }
        }
        // pairs that do not go together, like Vampire and Warlock
        !o::blockedRolePairings.get().to_vec().iter().any(|(first, others)| picks.contains(first) && others.own().contains(&id))
    };
    let mut all: Vec<RoleInfo> = d::RoleInfo::allRoleInfos.get().to_vec().into_iter().filter(fits).collect();
    if all.is_empty() {
        all.push(if am_impostor { d::RoleInfo::impostor.get() } else { d::RoleInfo::crewmate.get() });
        warning!("Draft Mode: Fallback triggered, because no roles were left. Forced addition of basegame Imp/Crewmate");
    }
    all
}

fn show_buttons(title: TextMeshPro, roles: Vec<RoleInfo>) {
    sound("timemasterShield");
    const IN_ROW: usize = 4;
    let (last, in_last) = (roles.len() / IN_ROW, roles.len() % IN_ROW);
    for (i, role) in roles.iter().enumerate() {
        let (row, mut col) = (i / IN_ROW, (i % IN_ROW) as f32);
        if in_last != 0 && row == last { col += (IN_ROW - in_last) as f32 / 2.0; }
        // room for 4 rows
        let row = row as f32 + (4.0 - last as f32 - 1.0) / 2.0;
        let button = instantiate(Is::<ActionButton>::up(HudManager::Instance().KillButton()), title.transform());
        let g = button.gameObject();
        g.SetActive(true);
        g.set_name("RoleButton");
        button.transform().set_localPosition(Vector3::new(-8.4 + col * 5.5, -10.0 - row * 3.0, 0.0));
        button.transform().set_localScale(Vector3::new(2.0, 2.0, 0.0));
        button.SetCoolDown(0.0, 0.0);
        let holder = GameObject::new_String("textHolder");
        let text = holder.add::<TextMeshPro>();
        let info = RoleInfoBody::of(role);
        let name = info.name.get().to_string().replace(' ', "\n");
        text.set_text(&name);
        text.set_horizontalAlignment(HorizontalAlignmentOptions::Center);
        text.set_fontSize(5.0);
        holder.set_layer(g.layer());
        text.set_outlineWidth(0.1);
        text.set_outlineColor(WHITE.into());
        text.set_color(info.color.get());
        holder.transform().SetParent_Transform_Boolean(button.transform(), false);
        holder.transform().set_localPosition(Vector3::new(0.0, if name.contains('\n') { -1.975 } else { -2.2 }, -1.0));
        let press = button.get::<PassiveButton>();
        press.set_OnClick(Button_ButtonClickedEvent::new());
        let id = info.roleId.get().0 as u8;
        press.OnClick().AddListener(unity_action(move || sendPick(id)));
        lerp(HudManager::Instance(), 0.5, move |_| button.OverrideText(""));
        buttons.get().own().push(button);
    }
}

own_fn! { pub fn receivePick = call Net::M_receivePick; (playerId: u8, roleId: u8) {
    if !isEnabled() { return; }
    crate::rpc::setRole(roleId, playerId);
    alreadyPicked.get().add(&roleId);
    if let Err(e) = guard(|| {
        pickOrder.get().remove(&playerId);
        timer.set(0.0);
        picked.set(true);
        let info = d::RoleInfo::allRoleInfos.get().own().find(|r| RoleInfoBody::of(r).roleId.get().0 as u8 == roleId).expect("Sequence contains no matching element");
        let b = RoleInfoBody::of(&info);
        let mine = is_me(playerId);
        let role = if !o::draftModeShowRoles.on() && !mine { "Unknown Role".into() }
            else if o::draftModeHideImpRoles.on() && info.isImpostor() && !mine { cs(Palette::ImpostorRed(), "Impostor Role") }
            else if o::draftModeHideNeutralRoles.on() && b.isNeutral.get() && !mine { cs(Palette::Blue(), "Neutral Role") }
            else { cs(b.color.get(), b.name.get()) };
        let who = if mine { "You:".into() } else { format!("{}:", alreadyPicked.get().len()) };
        let feed = feedText.get();
        feed.set_text(&format!("{}{who:<6}{role}\n", feed.text()));
        sound("select");
    }) { error!("{e}"); }
} }
own_fn! { pub fn sendPick = call Net::M_sendPick; (role: u8) {
    SoundEffectsManager::stop("timeMasterShield");
    let id = me().PlayerId();
    send(CustomRPC::DraftModePick, |w| { w.Write_Byte(id); w.Write_Byte(role); });
    receivePick(id, role);
    for b in buttons.get().to_vec() { if b.alive() { destroy(b.gameObject()); } }
    buttons.get().clear();
} }
own_fn! { pub fn sendPickOrder = call Net::M_sendPickOrder; () {
    let order = shuffled(players().map(|p| p.PlayerId()).collect());
    pickOrder.set(List_u8::made(order.iter().copied()));
    send(CustomRPC::DraftModePickOrder, |w| { w.Write_Byte(order.len() as u8); for id in &order { w.Write_Byte(*id); } });
} }
own_fn! { pub fn receivePickOrder = call Net::M_receivePickOrder; (amount: i32, reader: MessageReader) {
    let order = pickOrder.get();
    order.clear();
    for _ in 0..amount { order.add(&reader.ReadByte()); }
} }
