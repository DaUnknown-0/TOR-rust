//! MeetingPatch.cs: votes and who leaves, the Swapper, the Mayor, the window of the Guesser, what a meeting sets back.
use tor_rules::prelude::*;
use d::{HudManagerStartPatch as Buttons, MeetingHudPatch as m, TORMapOptions as map};
use std::rc::Rc;
use tor::{MeetingHudPatch as Net, MeetingHudPatch_MeetingCalculateVotesPatch as Votes, MeetingHudPatch_ShowHost as Host};

const NOBODY: u8 = 255;
const MISSED: u8 = 254;
const SKIPPED: u8 = 253;
const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);

fn id_of(p: &Var<PlayerControl>) -> Option<u8> { p.get().live().map(|p| p.PlayerId()) }
fn area(meeting: MeetingHud, id: u8) -> Option<PlayerVoteArea> { meeting.playerStates().iter().find(|a| a.TargetPlayerId() == id) }
/// Swapper.swapper != null && !Swapper.swapper.Data.IsDead
fn swapper_lives() -> bool { Swapper::swapper.get().live().is_some_and(|s| !s.Data().IsDead()) }
fn swapped_areas(meeting: MeetingHud) -> (PlayerVoteArea, PlayerVoteArea) { let of = |id: &Var<u8>| area(meeting, id.get()).unwrap_or(PlayerVoteArea::NULL); (of(&Swapper::playerId1), of(&Swapper::playerId2)) }

// ---------------------------------------------------------------------------------------------- the count

own_fn! { pub fn CalculateVotes = call Votes::M_CalculateVotes; (meeting: MeetingHud) -> Dict_u8_i32 {
    let votes = Dict_u8_i32::new();
    let more = |id: u8, n: i32| votes.set(&id, &(votes.get(&id).unwrap_or(0) + n));
    let mayor = id_of(&Mayor::mayor).filter(|_| Mayor::voteTwice.get());
    for a in meeting.playerStates().iter().filter(|a| !matches!(a.VotedFor(), 252 | MISSED | NOBODY)) {
        let voter = Helpers::playerById(a.TargetPlayerId());
        if !voter.alive() || !voter.Data().alive() || voter.Data().IsDead() || voter.Data().Disconnected() { continue; }
        more(a.VotedFor(), if mayor == Some(a.TargetPlayerId()) { 2 } else { 1 });
    }
    if swapper_lives() {
        let (a, b) = swapped_areas(meeting);
        m::swapped1.set(a);
        m::swapped2.set(b);
        if a.alive() && b.alive() {
            let (a, b) = (a.TargetPlayerId(), b.TargetPlayerId());
            let (of_a, of_b) = (votes.get(&a).unwrap_or(0), votes.get(&b).unwrap_or(0));
            votes.set(&a, &of_b);
            votes.set(&b, &of_a);
        }
    }
    votes
} }
/// Who has the most votes, and whether nobody is alone in front: MaxPair of Helpers.cs.
fn most(votes: &[(u8, i32)]) -> (u8, bool) {
    let (mut best, mut tie) = ((NOBODY, i32::MIN), true);
    for v in votes { if v.1 > best.1 { best = *v; tie = false; } else if v.1 == best.1 { tie = true; } }
    (best.0, tie)
}
static C_VOTER_STATE: il2::meta::ClassRef = il2::meta::ClassRef::nested(&C_MeetingHud, "VoterState\0");
own_fn! { pub fn count = call Votes::M_Prefix; (meeting: MeetingHud) -> bool {
    let areas: Vec<PlayerVoteArea> = meeting.playerStates().iter().collect();
    if !areas.iter().all(|a| a.AmDead() || a.DidVote()) { return false; }
    // If skipping is disabled, replace skipps/no-votes with self vote
    if !m::target.get().alive() && map::blockSkippingInEmergencyMeetings.get() && map::noVoteIsSelfVote.get() {
        for a in areas.iter().filter(|a| a.VotedFor() == MISSED) { a.set_VotedFor(a.TargetPlayerId()); }
    }
    let votes = CalculateVotes(meeting).to_vec();
    let all: Vec<NetworkedPlayerInfo> = GameData::Instance().AllPlayers().iter().collect();
    let info = |id: u8| all.iter().copied().find(|p| p.PlayerId() == id);
    let (first, mut tie) = most(&votes);
    let mut exiled = info(first).filter(|p| !tie && !p.IsDead());

    // TieBreaker
    if let Some(top) = votes.iter().map(|v| v.1).max() {
        Tiebreaker::isTiebreak.set(false);
        let tied: Vec<u8> = votes.iter().filter(|v| v.1 == top).map(|v| v.0).collect();
        let vote = id_of(&Tiebreaker::tiebreaker).and_then(|id| area(meeting, id)).filter(|a| !a.AmDead() && a.VotedFor() != SKIPPED).map(|a| a.VotedFor());
        if let Some(mut vote) = vote.filter(|_| tied.len() > 1) {
            let (a, b) = (m::swapped1.get(), m::swapped2.get());
            if a.alive() && b.alive() {
                let (a, b) = (a.TargetPlayerId(), b.TargetPlayerId());
                if vote == a { vote = b } else if vote == b { vote = a }
            }
            if let Some(chosen) = info(vote).filter(|_| tied.contains(&vote)) {
                exiled = Some(chosen);
                tie = false;
                send(CustomRPC::SetTiebreak, |_| {});
                tor::RPCProcedure::setTiebreak();
            }
        }
    }
    let states: Vec<MeetingHud_VoterState> = areas.iter().map(|a| MeetingHud_VoterState { VoterId: a.TargetPlayerId(), VotedForId: a.VotedFor() }).collect();
    meeting.RpcVotingComplete(Arr::values(C_VOTER_STATE.get(), &states), exiled.unwrap_or(NetworkedPlayerInfo::NULL), tie);
    false
} }
patch! { COUNT = MeetingHud::M_CheckForEndVoting, (this: MeetingHud); prefix { count(this); Skip } }

patch! { ICON = MeetingHud::M_BloopAVoteIcon, (this: MeetingHud, voter: NetworkedPlayerInfo, index: i32, parent: Transform); prefix {
    let icon = instantiate_free(this.PlayerVotePrefab());
    let me = me();
    let seen = !GameManager::Instance().LogicOptions().GetAnonymousVotes() || me.Data().IsDead() && map::ghostsSeeVotes.get()
        || Mayor::mayor.get().alive() && Mayor::mayor.get() == me && Mayor::canSeeVoteColors.get() && history::tasks(me.Data()).0 as f32 >= Mayor::tasksNeededToSeeVoteColors.get() as f32;
    if seen { PlayerMaterial::SetColors(voter.DefaultOutfit().ColorId(), icon); } else { PlayerMaterial::SetColors_Color_Renderer(Palette::DisabledGrey(), icon); }
    let t = icon.transform();
    t.SetParent(parent);
    t.set_localScale(Vector3::ZERO);
    if let Some(a) = parent.get::<PlayerVoteArea>().live() { icon.material().SetInt_Int32_Int32(PlayerMaterial::MaskLayer(), a.MaskLayer()); }
    this.StartCoroutine_IEnumerator(Effects::Bloop(index as f32 * 0.3, t, 1.0, 0.5));
    parent.get::<VoteSpreader>().AddVote(icon);
    Skip
} }

patch! { RESULTS = MeetingHud::M_PopulateResults, (this: MeetingHud, states: Arr<MeetingHud_VoterState>); prefix {
    let (a, b) = swapped_areas(this);
    let swap = a.alive() && b.alive() && swapper_lives();
    if swap {
        let (from, to) = (a.transform(), b.transform());
        this.StartCoroutine_IEnumerator(Effects::Slide3D(from, from.localPosition(), to.localPosition(), 1.5));
        this.StartCoroutine_IEnumerator(Effects::Slide3D(to, to.localPosition(), from.localPosition(), 1.5));
    }
    this.TitleText().set_text(TranslationController::Instance().GetString_StringNames_Array(StringNames::MeetingVotingResults, Arr::NULL));
    let mayor = id_of(&Mayor::mayor).filter(|_| Mayor::voteTwice.get());
    let votes: Vec<(NetworkedPlayerInfo, u8, i32)> = states.iter().filter_map(|s| {
        let who = GameData::Instance().GetPlayerById(s.VoterId);
        if !who.alive() { il2::info!("Couldn't find player info for voter: {}", s.VoterId); return None; }
        // Mayor vote: a second icon
        (!who.IsDead()).then_some((who, s.VotedForId, if mayor == Some(s.VoterId) { 2 } else { 1 }))
    }).collect();
    let show = |on: Transform, of: u8| { let mut n = 0; for (who, _, times) in votes.iter().filter(|v| v.1 == of) { for _ in 0..*times { this.BloopAVoteIcon(*who, n, on); n += 1; } } };
    for (i, at) in this.playerStates().iter().enumerate() {
        // Swapper change playerVoteArea that gets the votes
        let gets = if swap && at == a { b } else if swap && at == b { a } else { at };
        gets.ClearForResults();
        if i == 0 { show(this.SkippedVoting().transform(), SKIPPED); }
        show(gets.transform(), at.TargetPlayerId());
    }
    Skip
} }

patch! { COMPLETE = MeetingHud::M_VotingComplete, (this: MeetingHud, states: Arr<MeetingHud_VoterState>, exiled: NetworkedPlayerInfo, tie: bool); postfix {
    Swapper::playerId1.set(NOBODY);
    Swapper::playerId2.set(NOBODY);
    // Lovers, Lawyer & Pursuer save next to be exiled, because RPC of ending game comes before RPC of exiled
    let out = exiled.live().map(|p| p.PlayerId());
    let is_out = |p: &Var<PlayerControl>| out.is_some() && id_of(p) == out;
    Lovers::notAckedExiledIsLover.set(is_out(&Lovers::lover1) || is_out(&Lovers::lover2));
    Pursuer::notAckedExiled.set(is_out(&Pursuer::pursuer) || Lawyer::lawyer.get().alive() && is_out(&Lawyer::target) && Lawyer::target.get() != Jester::jester.get() && !Lawyer::isProsecutor.get());
    // Mini
    if !Mini::isGrowingUpInMeeting.get() { Mini::timeOfGrowthStart.set(later(&Mini::timeOfGrowthStart.get(), ms_between(&utc_now(), &Mini::timeOfMeetingStart.get()) as f64 + 10_000.0)); }
    // Snitch
    let snitch = Snitch::snitch.get();
    if snitch.alive() && !Snitch::needsUpdate.get() && snitch.Data().IsDead() && d::Snitch::text.get().alive() { destroy(d::Snitch::text.get().gameObject()); }
} }

// ---------------------------------------------------------------------------------------------- Swapper and Mayor

fn results(meeting: MeetingHud) -> bool { meeting.state() == MeetingHud_VoteStates::Results }
fn label(c: Color, text: &str) { if let Some(l) = m::meetingExtraButtonLabel.get().live() { l.set_text(cs(c, text)); } }
fn show_charges() { if let Some(l) = m::meetingExtraButtonText.get().live() { l.set_text(format!("Swaps: {}", Swapper::charges.get())); } }
fn on_click(b: PassiveButton, f: impl Fn() + 'static) { b.OnClick().AddListener(unity_action(f)); }

own_fn! { pub fn swapperOnClick = call Net::M_swapperOnClick; (i: i32, meeting: MeetingHud) {
    let at = i as usize;
    if results(meeting) || Swapper::charges.get() <= 0 || meeting.playerStates().get(at).AmDead() { return; }
    let chosen = m::selections.get();
    let (n, on, mark) = (chosen.own().to_vec().iter().filter(|b| **b).count(), chosen.own().get(at), m::renderers.get().own().get(at));
    let turn = |on: bool| { mark.set_color(if on { YELLOW } else { RED }); chosen.own().set(at, on); };
    match (n, on) {
        (0, _) => turn(true),
        (1, true) => turn(false),
        (1, false) => { turn(true); label(YELLOW, "Confirm Swap"); }
        (2, true) => { turn(false); label(RED, "Confirm Swap"); }
        _ => {}
    }
} }
own_fn! { pub fn swapperConfirm = call Net::M_swapperConfirm; (meeting: MeetingHud) {
    meeting.playerStates().get(0).Cancel(); // This will stop the underlying buttons of the template from showing up
    let chosen = m::selections.get().to_vec();
    let picked: Vec<usize> = (0..chosen.len()).filter(|i| chosen[*i]).collect();
    if results(meeting) || picked.len() != 2 || Swapper::charges.get() <= 0 || Swapper::playerId1.get() != NOBODY { return; }
    let (marks, buttons) = (m::renderers.get().to_vec(), m::swapperButtonList.get().to_vec());
    for (i, on) in chosen.iter().enumerate() {
        if marks[i].alive() { marks[i].set_color(if *on { GREEN } else { GRAY }); }
        if buttons[i].alive() { buttons[i].OnClick().RemoveAllListeners(); } // Swap buttons can't be clicked / changed anymore
    }
    let [a, b] = [picked[0], picked[1]].map(|i| meeting.playerStates().get(i).TargetPlayerId());
    send(CustomRPC::SwapperSwap, |w| { w.Write_Byte(a); w.Write_Byte(b); });
    tor::RPCProcedure::swapperSwap(a, b);
    label(GREEN, "Swapping!");
    Swapper::charges.set(Swapper::charges.get() - 1);
    show_charges();
} }
own_fn! { pub fn swapperCheckAndReturnSwap = call Net::M_swapperCheckAndReturnSwap; (meeting: MeetingHud, dyingPlayerId: u8) {
    // someone was guessed or dced in the meeting, check if this affects the swapper.
    let swapper = Swapper::swapper.get();
    if !swapper.alive() || results(meeting) { return; }
    let confirmed = dyingPlayerId == Swapper::playerId1.get() || dyingPlayerId == Swapper::playerId2.get();
    if confirmed { Swapper::playerId1.set(NOBODY); Swapper::playerId2.set(NOBODY); }
    // Only for the swapper: Reset all the buttons and charges value to their original state.
    if me() != swapper { return; }
    let areas: Vec<PlayerVoteArea> = meeting.playerStates().iter().collect();
    let (chosen, marks, buttons) = (m::selections.get(), m::renderers.get().to_vec(), m::swapperButtonList.get().to_vec());
    if chosen.len() != areas.len() || marks.len() != areas.len() || buttons.len() != areas.len() { return; } // those of another meeting
    // check if dying player was a selected player (but not confirmed yet)
    if !confirmed && !areas.iter().enumerate().any(|(i, a)| chosen.own().get(i) && a.TargetPlayerId() == dyingPlayerId) { return; }
    if confirmed { Swapper::charges.set(Swapper::charges.get() + 1); }
    for (i, a) in areas.iter().enumerate() {
        chosen.own().set(i, false);
        if a.AmDead() || !marks[i].alive() || !buttons[i].alive() { continue; }
        marks[i].set_color(RED);
        buttons[i].OnClick().RemoveAllListeners();
        on_click(buttons[i], move || swapperOnClick(i as i32, meeting));
    }
    show_charges();
    label(RED, "Confirm Swap");
} }
fn say_double() { label(Mayor::color.get(), &format!("Double Vote: {}", if Mayor::voteTwice.get() { cs(GREEN, "On ") } else { cs(RED, "Off") })); }
own_fn! { pub fn mayorToggleVoteTwice = call Net::M_mayorToggleVoteTwice; (meeting: MeetingHud) {
    meeting.playerStates().get(0).Cancel(); // This will stop the underlying buttons of the template from showing up
    let mayor = Mayor::mayor.get();
    if results(meeting) || mayor.Data().IsDead() { return; }
    // Only accept changes until the mayor voted
    if Mayor::mayorChooseSingleVote.get() == 1 && area(meeting, mayor.PlayerId()).is_some_and(|a| a.DidVote()) { return sound("fail"); }
    let twice = !Mayor::voteTwice.get();
    Mayor::voteTwice.set(twice);
    send(CustomRPC::MayorSetVoteTwice, |w| w.Write(twice));
    say_double();
} }

// ---------------------------------------------------------------------------------------------- Guesser

/// The screen of the meeting. In its own tree first: everything there is on the map is a long list.
fn phone(meeting: MeetingHud) -> Transform {
    let named = |t: &Transform| t.name().is("PhoneUI");
    meeting.all_in_children::<Transform>(false).iter().find(named).or_else(|| UObject::find_all::<Transform>(false).iter().find(named)).unwrap_or(Transform::NULL)
}
fn voting(meeting: MeetingHud) -> bool { matches!(meeting.state(), MeetingHud_VoteStates::Voted | MeetingHud_VoteStates::NotVoted) }
fn plate_picture() -> Sprite { ShipStatus::Instance().CosmeticsCache().GetNameplate("nameplate_NoPlate").Image() }

/// The open window: a card is chosen with the first click and guessed with the second one.
struct Window { meeting: MeetingHud, target: usize, ui: Held<GameObject>, cards: RefCell<Vec<Held<SpriteRenderer>>>, chosen: Cell<usize> }
fn held<T: il2::obj::Ref>(x: T) -> Held<T> { let h = Held::default(); h.set(x); h }
impl Window {
    fn close(&self) { for a in self.meeting.playerStates().iter() { a.gameObject().SetActive(true); } destroy(self.ui.get()); }
    fn click(&self, card: usize, role: &RoleInfo) {
        if self.chosen.replace(card) != card { for (i, c) in self.cards.borrow().iter().enumerate() { if c.get().alive() { c.get().set_color(if i == card { RED } else { WHITE }); } } return; }
        let me = me();
        let target = Helpers::playerById(self.meeting.playerStates().get(self.target).TargetPlayerId());
        if !voting(self.meeting) || !target.alive() || HandleGuesser::remainingShots(me.PlayerId(), false) <= 0 { return; }
        // Depending on the options, shooting the shielded player will not allow the guess, notifiy everyone about the kill attempt and close the window
        if !d::HandleGuesser::killsThroughShield.get() && target == Medic::shielded.get() {
            self.close();
            send(CustomRPC::ShieldedMurderAttempt, |_| {});
            tor::RPCProcedure::shieldedMurderAttempt();
            return sound("fail");
        }
        let Some(is) = info::main_role(target) else { return };
        let dying = if is.same(role) { target } else { me };
        self.close();
        let again = d::HandleGuesser::hasMultipleShotsPerMeeting.get() && HandleGuesser::remainingShots(me.PlayerId(), false) > 1 && dying != me;
        for a in self.meeting.playerStates().iter() { if !again || a.TargetPlayerId() == dying.PlayerId() { drop_shoot_button(a); } }
        // Shoot player and send chat info if activated
        let said = [me.PlayerId(), dying.PlayerId(), target.PlayerId(), RoleInfoBody::of(role).roleId.get().0 as u8];
        send(CustomRPC::GuesserShoot, |w| for b in said { w.Write_Byte(b) });
        tor::RPCProcedure::guesserShoot(said[0], said[1], said[2], said[3]);
    }
}
fn drop_shoot_button(a: PlayerVoteArea) { if let Some(b) = a.transform().FindChild("ShootButton").live() { destroy(b.gameObject()); } }

/// Which roles stand in the window: none that cannot be in this game.
fn guessable() -> impl Fn(&RoleInfo) -> bool {
    use RoleId as R;
    let (me, mode) = (me(), d::HandleGuesser::isGuesserGm.get());
    let own = if id_of(&Guesser::niceGuesser) == Some(me.PlayerId()) { R::NiceGuesser } else { R::EvilGuesser };
    let no_spy = !d::HandleGuesser::evilGuesserCanGuessSpy.get() && if mode { me.Data().Role().IsImpostor() } else { own == R::EvilGuesser };
    let data = tor::RoleManagerSelectRolesPatch::getRoleAssignmentData();
    let data = RoleManagerSelectRolesPatch_RoleAssignmentDataBody::of(&data);
    let rates = [data.neutralSettings.get(), data.impSettings.get(), data.crewSettings.get()];
    let one_impostor = data.impostors.get().len() <= 1;
    let snitch_done = d::HandleGuesser::guesserCantGuessSnitch.get() && Snitch::snitch.get().live().is_some_and(|s| { let (done, all) = history::tasks(s.Data()); all - done <= 0 });
    let off = |c: &Var<CustomOption>| c.pick() == 0;
    move |role| {
        let role = RoleInfoBody::of(role);
        let id = role.roleId.get();
        !(role.isModifier.get() || id == own || mode && matches!(id, R::NiceGuesser | R::EvilGuesser) || no_spy && id == R::Spy
            // remove all roles that cannot spawn due to the settings from the ui.
            || rates.iter().any(|r| r.get(&(id.0 as u8)) == Some(0))
            || match id {
                R::Janitor | R::Godfather | R::Mafioso => off(&o::mafiaSpawnRate) || GameOptionsManager::Instance().currentGameOptions().NumImpostors() < 3,
                R::Sidekick => !o::jackalCanCreateSidekick.on() || off(&o::jackalSpawnRate),
                R::Deputy => off(&o::deputySpawnRate) || off(&o::sheriffSpawnRate),
                R::Pursuer => off(&o::lawyerSpawnRate),
                R::Spy => one_impostor,
                R::Prosecutor => off(&o::lawyerIsProsecutorChance) || off(&o::lawyerSpawnRate),
                R::Lawyer => o::lawyerIsProsecutorChance.pick() == 10 || off(&o::lawyerSpawnRate),
                R::Snitch => snitch_done,
                _ => false,
            })
    }
}

own_fn! { pub fn guesserOnClick = call Net::M_guesserOnClick; (buttonTarget: i32, meeting: MeetingHud) {
    if m::guesserUI.get().alive() || !voting(meeting) { return; }
    let areas: Vec<PlayerVoteArea> = meeting.playerStates().iter().collect();
    let target = areas[buttonTarget as usize].TargetPlayerId();
    // found before anything is hidden: a mistake must not take the plates away
    let phone = phone(meeting);
    let first = areas[0].transform();
    let (plate, mask, name) = (first.FindChild("votePlayerBase"), first.FindChild("MaskArea"), areas[0].NameText());
    let cross = areas[0].Buttons().transform().Find("CancelButton").get::<SpriteRenderer>().sprite();
    for a in &areas { a.gameObject().SetActive(false); }

    let ui = instantiate(phone, meeting.transform());
    ui.set_localPosition(Vector3::new(0.0, 0.0, -5.0));
    m::guesserUI.set(ui.gameObject());
    m::guesserCurrentTarget.set(target);
    let window = Rc::new(Window { meeting, target: buttonTarget as usize, ui: held(ui.gameObject()), cards: RefCell::default(), chosen: Cell::new(usize::MAX) });
    let place = |at: Vector3, scale: Vector3| { let t = GameObject::new().transform(); t.SetParent(ui); t.set_localPosition(at); t.set_localScale(scale); t };

    let holder = place(Vector3::new(2.725, 2.1, -5.0), Vector3::new(0.217, 0.9, 1.0));
    let exit = instantiate(plate, holder);
    instantiate(mask, holder);
    exit.get::<SpriteRenderer>().set_sprite(cross);
    let exit: PassiveButton = exit.get();
    m::guesserUIExitButton.set(exit);
    exit.OnClick().RemoveAllListeners();
    let w = window.clone();
    on_click(exit, move || { w.close(); if me().Data().IsDead() { for a in w.meeting.playerStates().iter() { drop_shoot_button(a); } } });

    let may = guessable();
    let picture = plate_picture();
    let alive = !me().Data().IsDead() && !Helpers::playerById(target).Data().IsDead();
    for (i, role) in d::RoleInfo::allRoleInfos.get().to_vec().into_iter().filter(|r| may(r)).enumerate() {
        let holder = place(Vector3::new(-3.47 + 1.75 * (i % 5) as f32, 1.5 - 0.45 * (i / 5) as f32, -5.0), Vector3::new(0.55, 0.55, 1.0));
        let card = instantiate(plate, holder);
        instantiate(mask, holder);
        let text = instantiate(name, card);
        let face: SpriteRenderer = card.get();
        face.set_sprite(picture);
        window.cards.borrow_mut().push(held(face));
        let b = RoleInfoBody::of(&role);
        text.set_text(cs(b.color.get(), b.name.get()));
        text.set_alignment(TextAlignmentOptions::Center);
        let t = text.transform();
        t.set_localPosition(Vector3::new(0.0, 0.0, t.localPosition().z));
        t.set_localScale(t.localScale() * 1.7);
        let press: PassiveButton = card.get();
        press.OnClick().RemoveAllListeners();
        if alive { let (w, role) = (window.clone(), role.clone()); on_click(press, move || w.click(i, &role)); }
    }
    ui.set_localScale(ui.localScale() * 0.75);
} }
patch! { SELECT = PlayerVoteArea::M_Select, (this: PlayerVoteArea); while { m::guesserUI.get().alive() } prefix {
    if me().alive() && HandleGuesser::isGuesser(me().PlayerId()) { Skip } else { Run }
} }

// ---------------------------------------------------------------------------------------------- the buttons of a meeting

own_fn! { pub fn populateButtonsPostfix = call Net::M_populateButtonsPostfix; (meeting: MeetingHud) {
    let me = me();
    let mine = |role: &Var<PlayerControl>| role.get().alive() && role.get() == me && !me.Data().IsDead();
    let (swapper, mayor) = (mine(&Swapper::swapper), mine(&Mayor::mayor) && Mayor::mayorChooseSingleVote.get() > 0);
    let guesser = HandleGuesser::isGuesser(me.PlayerId());
    let areas: Vec<PlayerVoteArea> = meeting.playerStates().iter().collect();
    // Add Swapper Buttons
    if swapper { step!("swapper marks", swapper_marks(meeting, &areas, d::HandleGuesser::isGuesserGm.get() && guesser)); }
    // Add meeting extra button, i.e. Swapper Confirm Button or Mayor Toggle Double Vote Button. Swapper Button uses ExtraButtonText on the Left of the Button.
    if swapper || mayor { step!("extra button", extra_button(meeting, areas[0], swapper)); }
    // Add overlay for spelled players
    if Witch::witch.get().alive() && !Witch::futureSpelled.get().is_null() {
        let spelled: Vec<u8> = Witch::futureSpelled.get().to_vec().iter().filter(|p| p.alive()).map(|p| p.PlayerId()).collect();
        for a in areas.iter().filter(|a| spelled.contains(&a.TargetPlayerId())) {
            let mark = GameObject::new().add::<SpriteRenderer>();
            mark.transform().SetParent(a.transform());
            mark.gameObject().set_layer(a.Megaphone().gameObject().layer());
            mark.transform().set_localPosition(if me == Swapper::swapper.get() && guesser { Vector3::new(-0.725, -0.15, -1.0) } else { Vector3::new(-0.5, -0.03, -1.0) });
            mark.set_sprite(Witch::getSpelledOverlaySprite());
        }
    }
    // Add Guesser Buttons
    if !guesser || me.Data().IsDead() || HandleGuesser::remainingShots(me.PlayerId(), false) <= 0 { return; }
    if !Helpers::isEvil(me) && history::tasks(me.Data()).0 < d::HandleGuesser::tasksToUnlock.get() { return; }
    for (i, a) in areas.iter().enumerate() {
        if a.AmDead() || a.TargetPlayerId() == me.PlayerId() || me == Eraser::eraser.get() && Eraser::alreadyErased.get().contains(&a.TargetPlayerId()) { continue; }
        let button = instantiate(a.Buttons().transform().Find("CancelButton").gameObject(), a.transform());
        button.set_name("ShootButton");
        button.transform().set_localPosition(Vector3::new(-0.95, 0.03, -1.3));
        button.get::<SpriteRenderer>().set_sprite(HandleGuesser::getTargetSprite());
        let press: PassiveButton = button.get();
        press.OnClick().RemoveAllListeners();
        on_click(press, move || guesserOnClick(i as i32, meeting));
    }
} }
fn swapper_marks(meeting: MeetingHud, areas: &[PlayerVoteArea], guesser: bool) {
    let me = me().PlayerId();
    let (mut marks, mut buttons) = (vec![SpriteRenderer::NULL; areas.len()], vec![PassiveButton::NULL; areas.len()]);
    for (i, a) in areas.iter().enumerate() {
        if a.AmDead() || a.TargetPlayerId() == me && Swapper::canOnlySwapOthers.get() { continue; }
        let g = instantiate_free(a.Buttons().transform().Find("CancelButton").gameObject());
        g.transform().SetParent(a.transform());
        g.transform().set_localPosition(Vector3::new(if guesser { -0.5 } else { -0.95 }, 0.03, -1.3));
        marks[i] = g.get();
        marks[i].set_sprite(Swapper::getCheckSprite());
        marks[i].set_color(if Swapper::charges.get() <= 0 { GRAY } else { RED });
        buttons[i] = g.get();
        buttons[i].OnClick().RemoveAllListeners();
        on_click(buttons[i], move || swapperOnClick(i as i32, meeting));
    }
    m::selections.set(Array_bool::made(vec![false; areas.len()]));
    m::renderers.set(Array_SpriteRenderer::made(marks));
    m::swapperButtonList.set(Array_PassiveButton::made(buttons));
}
fn extra_button(meeting: MeetingHud, first: PlayerVoteArea, swapper: bool) {
    let holder = GameObject::new().transform();
    holder.SetParent(phone(meeting));
    let button = instantiate(first.transform().FindChild("votePlayerBase"), holder);
    let left = instantiate(first.NameText(), holder);
    m::meetingExtraButtonText.set(left);
    left.set_text("");
    left.set_enableWordWrapping(false);
    left.transform().set_localScale(Vector3::new(1.7, 1.7, 1.7));
    left.transform().set_localPosition(Vector3::new(-2.5, 0.0, 0.0));
    instantiate(first.transform().FindChild("MaskArea"), holder);
    let text = instantiate(first.NameText(), button);
    m::meetingExtraButtonLabel.set(text);
    button.get::<SpriteRenderer>().set_sprite(plate_picture());
    holder.set_localPosition(Vector3::new(0.0, -2.225, -5.0));
    holder.set_localScale(Vector3::new(0.55, 0.55, 1.0));
    text.set_alignment(TextAlignmentOptions::Center);
    let (t, scale) = (text.transform(), text.transform().localScale());
    t.set_localPosition(Vector3::new(0.0, 0.0, t.localPosition().z));
    let press: PassiveButton = button.get();
    press.OnClick().RemoveAllListeners();
    if swapper {
        t.set_localScale(scale * 1.7);
        label(RED, "Confirm Swap");
        show_charges();
        on_click(press, move || swapperConfirm(meeting));
    } else {
        t.set_localScale(Vector3::new(scale.x * 1.5, scale.x * 1.7, scale.x * 1.7));
        say_double();
        on_click(press, move || mayorToggleVoteTwice(meeting));
    }
    // Button appears delayed, so that its visible in the voting screen only!
    let g = holder.gameObject();
    g.SetActive(false);
    lerp(g, 7.27, move |p| if p == 1.0 { g.SetActive(true) });
}
patch! { STARTED = MeetingHud::M_ServerStart, (this: MeetingHud, reporter: u8); postfix { populateButtonsPostfix(this); } }
patch! { RECEIVED = MeetingHud::M_Deserialize, (this: MeetingHud, reader: MessageReader, initialState: bool); postfix { if initialState { populateButtonsPostfix(this); } } }

// ---------------------------------------------------------------------------------------------- a meeting is called

fn chat(from: PlayerControl, text: &str) { HudManager::Instance().Chat().AddChat(from, text, true); }
/// The role of `who` is alive, and I am allowed to read what he learns.
fn told(who: &Var<PlayerControl>) -> Option<PlayerControl> { who.get().live().filter(|p| (*p == me() || Helpers::shouldShowGhostInfo()) && !p.Data().IsDead()) }

own_fn! { pub fn meeting_starts = call tor::MeetingHudPatch_StartMeetingPatch::M_Prefix; (caller: PlayerControl, about: NetworkedPlayerInfo) {
    let me = me();
    step!("room", {
        let rooms = if HudManager::InstanceExists() { HudManager::Instance().roomTracker() } else { RoomTracker::NULL };
        if Snitch::snitch.get().alive() && rooms.alive() {
            let room = rooms.LastRoom().live().map_or(0, |r| r.RoomId().0 as u8);
            send(CustomRPC::ShareRoom, |w| { w.Write_Byte(me.PlayerId()); w.Write_Byte(room); });
        }
    });
    Bait::active.set(new());
    // Save AntiTeleport position, if the player is able to move (i.e. not on a ladder or a gap thingy)
    step!("position", {
        let busy = |b: &Var<CustomButton>| { let b = b.get(); !b.is_null() && CustomButtonBody::of(&b).isEffectActive.get() };
        let through = || d::Portal::isTeleporting.get() && d::Portal::teleportedPlayers.get().own().to_vec().last().is_some_and(|e| Portal_tpLogEntryBody::of(e).playerId.get() == me.PlayerId());
        if me.MyPhysics().enabled() && !me.inMovingPlat() && (me.moveable() || me.inVent() || busy(&Buttons::hackerVitalsButton) || busy(&Buttons::hackerAdminTableButton) || busy(&Buttons::securityGuardCamButton) || through()) {
            AntiTeleport::position.set(me.transform().position());
        }
    });
    Medium::meetingStartTime.set(utc_now());
    Mini::timeOfMeetingStart.set(utc_now());
    Mini::ageOnMeetingStart.set((Mini::growingProgress() * 18.0).floor() as i32 as _);
    Vampire::bitten.set(PlayerControl::NULL);
    if !about.alive() { map::meetingsCount.set(map::meetingsCount.get() + 1); }
    m::target.set(about);
    step!("portal log", if let Some(p) = told(&Portalmaker::portalmaker) { portal_log(p) });
    step!("trap log", if let Some(p) = told(&Trapper::trapper) { trap_log(p) });
    step!("snitch", if let Some(p) = told(&Snitch::snitch).filter(|p| Snitch::mode.get() != Snitch_Mode::Map && { let (done, all) = history::tasks(p.Data()); done == all }) { snitch_log(p) });
    Trapper::playersOnMap.set(new());
    Snitch::playerRoomMap.set(new());
    // Remove revealed traps, the bomb, the zoom of the ghosts, the sounds, the settings
    step!("traps", tor::Trap::clearRevealedTraps());
    step!("bomb", Bomber::clearBomb(true));
    step!("zoom", Helpers::toggleZoom(true));
    step!("sounds", SoundEffectsManager::stopAll());
    step!("settings", tor::HudManagerUpdate::CloseSettings());
} }
fn portal_log(to: PlayerControl) {
    let all = d::Portal::teleportedPlayers.get().to_vec();
    if all.is_empty() { return; }
    let now = utc_now();
    let mut msg = String::from("Portal Log:\n");
    for e in &all {
        let e = Portal_tpLogEntryBody::of(e);
        if Portalmaker::logShowsTime.get() { msg += &format!("{}s ago: ", (ms_between(&now, &e.time.get()) / 1000.0) as i32); }
        msg += &format!("{} used the teleporter\n", e.name.get());
    }
    chat(to, &msg);
}
fn trap_log(to: PlayerControl) {
    let shown: Vec<Trap> = d::Trap::traps.get().to_vec().into_iter().filter(|t| TrapBody::of(t).revealed.get()).collect();
    if !shown.is_empty() { chat(to, "Trap Logs:"); }
    for trap in &shown {
        let trap = TrapBody::of(trap);
        let ids = shuffled(trap.trappedPlayer.get().to_vec());
        trap.trappedPlayer.set(List_u8::made(ids.iter().copied()));
        let mut msg = format!("Trap {}: \n", trap.instanceId.get());
        for p in ids.into_iter().map(Helpers::playerById).filter(|p| p.alive()) {
            msg += &match Trapper::infoType.get() {
                0 => format!("{}\n", info::GetRolesString(p, false, false, true)),
                1 => format!("{} Role \n", if Helpers::isNeutral(p) || p.Data().Role().IsImpostor() { "Evil" } else { "Good" }),
                _ => format!("{}\n", p.Data().PlayerName()),
            };
        }
        chat(to, &msg);
    }
}
/// The rooms of the others arrive within the next moment.
fn snitch_log(to: PlayerControl) { lerp(HudManager::Instance(), 0.4, move |x| {
    if x != 1.0 { return; }
    let mut msg = String::from("Bad alive roles in game: \n \n");
    for p in players() {
        let of = Snitch::targets.get();
        if of == Snitch_Targets::Killers && !Helpers::isKiller(p) || of == Snitch_Targets::EvilPlayers && !Helpers::isEvil(p) { continue; }
        let Some(room) = Snitch::playerRoomMap.get().get(&p.PlayerId()) else { continue };
        if p.Data().IsDead() { continue; }
        let room = if room == 0 { "open fields".to_string() } else { TranslationController::Instance().GetString(SystemTypes(room as _)).to_string() };
        msg += &format!("- {}, was last seen {room}\n", info::GetRolesString(p, false, false, true));
    }
    chat(to, &msg);
}); }
patch! { MEETING = PlayerControl::M_StartMeeting, (this: PlayerControl, target: NetworkedPlayerInfo); prefix {
    guard(|| meeting_starts(this, target)).ok();
    tor::EventUtility::meetingStartsUpdate();
    Run
} }

patch! { UPDATE = MeetingHud::M_Update, (this: MeetingHud); postfix {
    // Deactivate skip Button if skipping on emergency meetings is disabled
    if map::blockSkippingInEmergencyMeetings.get() && !m::target.get().alive() { stay_shown(this.SkipVoteButton().gameObject(), false); }
    // Remove first kill shield
    if this.state().0 >= MeetingHud_VoteStates::Discussion.0 { map::firstKillPlayer.set(PlayerControl::NULL); }
    show_host(this);
} }
static HOST: MainCell<Cell<(u8, i32)>> = MainCell::new(Cell::new((NOBODY, -1)));
own_fn! { pub fn show_host = call Host::M_Postfix; (meeting: MeetingHud) {
    let Some(host) = GameData::Instance().GetHost().live() else { return };
    let now = (host.PlayerId(), host.DefaultOutfit().ColorId());
    let there = d::ShowHost::Text.get().alive();
    if there && HOST.get() == now { return; }
    HOST.set(now);
    PlayerMaterial::SetColors(now.1, meeting.HostIcon());
    if !there { d::ShowHost::Text.set(meeting.ProceedButton().gameObject().get_in_children(false)); }
    if let Some(t) = d::ShowHost::Text.get().live() { t.set_text(format!("host: {}", host.PlayerName())); }
} }
own_fn! { pub fn Setup = call Host::M_Setup; (meeting: MeetingHud) {
    if AmongUsClient::Instance().NetworkMode() != NetworkModes::OnlineGame { return; }
    let button = meeting.ProceedButton();
    button.transform().set_localPosition(Vector3::new(-2.5, 2.2, 0.0));
    button.get::<SpriteRenderer>().set_enabled(false);
    button.set_enabled(false);
    meeting.HostIcon().gameObject().SetActive(true);
    button.gameObject().SetActive(true);
} }
patch! { OPEN = MeetingHud::M_Start, (this: MeetingHud); postfix { Setup(this); } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_most_votes() {
        assert_eq!(most(&[]), (NOBODY, true));
        assert_eq!(most(&[(3, 2), (SKIPPED, 1)]), (3, false));
        assert_eq!(most(&[(3, 2), (4, 2), (5, 1)]), (3, true));
        assert_eq!(most(&[(3, 1), (4, 1), (5, 2)]), (5, false));
    }
}
