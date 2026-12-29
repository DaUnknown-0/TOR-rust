//! ChatCommands.cs: commands in the chat, and who may read it.
use tor_rules::prelude::*;

own_fn! { pub fn isLover = call tor::ChatCommands::M_isLover; (player: PlayerControl) -> bool { player.alive() && (player == Lovers::lover1.get() || player == Lovers::lover2.get()) } }
fn named(want: &str, exact: bool) -> Option<PlayerControl> {
    let name = |p: &PlayerControl| p.Data().live().map(|d| d.PlayerName().to_string());
    players().find(|p| name(p).is_some_and(|n| if exact { n == want } else { n.to_lowercase() == want.to_lowercase() }))
}
/// The rest behind a command, whatever its letters are written like.
fn after<'a>(text: &'a str, command: &str) -> Option<&'a str> { text.get(..command.len()).filter(|t| t.eq_ignore_ascii_case(command)).map(|_| &text[command.len()..]) }
fn throw_out(name: &str, ban: bool) -> bool {
    let c = AmongUsClient::Instance();
    let Some(target) = named(name, true).filter(|_| c.CanBan()) else { return false };
    let client = c.GetClient(target.OwnerId());
    if client.0.is_null() { return false; }
    c.KickPlayer(client.Id(), ban);
    true
}
/// Did a command do something with the text?
fn command(chat: ChatController, text: &str) -> bool {
    let (me, client) = (me(), AmongUsClient::Instance());
    let answer = |s: &str| chat.AddChat(me, s, true);
    let mut handled = false;
    if client.GameState() != InnerNetClient_GameStates::Started {
        if let Some(name) = after(text, "/kick ") { handled = throw_out(name, false); }
        else if let Some(name) = after(text, "/ban ") { handled = throw_out(name, true); }
        else if let Some(mode) = after(text, "/gm") {
            let mode = mode.trim().to_lowercase();
            let is = |all: &[&str]| all.iter().any(|a| mode.starts_with(a));
            // else its classic!
            let to = if is(&["prop", "ph"]) { CustomGamemodes::PropHunt } else if is(&["guess", "gm"]) { CustomGamemodes::Guesser } else if is(&["hide", "hn"]) { CustomGamemodes::HideNSeek } else { CustomGamemodes::Classic };
            if client.AmHost() {
                send(CustomRPC::ShareGamemode, |w| w.Write_Byte(to.0 as u8));
                RPCProcedure::shareGamemode(to.0 as u8);
            } else { answer("Nice try, but you have to be the host to use this feature"); }
            handled = true;
        }
    }
    if client.NetworkMode() == NetworkModes::FreePlay {
        if text.eq_ignore_ascii_case("/murder") {
            me.Exiled();
            HudManager::Instance().KillOverlay().ShowKillAnimation(me.Data(), me.Data());
            handled = true;
        } else if let Some(n) = after(text, "/color ") {
            handled = true;
            match n.trim().parse::<i32>() {
                Ok(c) => { me.SetColor(c.clamp(0, Palette::PlayerColors().len() as i32 - 1)); answer("Changed color succesfully"); }
                Err(_) => answer("Unable to parse color id\nUsage: /color {id}"),
            }
        }
    }
    if let Some(name) = after(text, "/tp ").filter(|_| me.Data().IsDead()) {
        if let Some(target) = named(name, false) { me.transform().set_position(target.transform().position()); handled = true; }
    }
    if after(text, "/role").is_some() {
        if let Some(role) = info::main_role(me).filter(|r| !r.same(&d::RoleInfo::impostor.get()) && !r.same(&d::RoleInfo::crewmate.get())) { answer(&crate::readme::GetRoleDescription(role).to_string()); handled = true; }
    }
    handled
}
patch! { SEND = ChatController::M_SendChat, (this: ChatController); prefix { if goes_on(this) { Run } else { Skip } } }
own_fn! { fn goes_on = call "TheOtherRoles.Modules.ChatCommands+SendChatPatch|Prefix|ChatController"; (this: ChatController) -> bool {
    let text = this.freeChatField().Text().to_string();
    if !text.starts_with('/') || !command(this, &text) { return true; }
    this.freeChatField().Clear();
    this.quickChatMenu().Clear();
    false
} }
patch! { OPEN = HudManager::M_Update, (this: HudManager); postfix {
    if this.Chat().isActiveAndEnabled() { return; }
    if AmongUsClient::Instance().NetworkMode() == NetworkModes::FreePlay || Lovers::enableChat.get() && isLover(me()) { this.Chat().SetVisible(true); }
} }
// The Impostors see the Spy and a former team mate in their colour.
patch! { BUBBLE = ChatBubble::M_SetName, (this: ChatBubble, name: Str, dead: bool, voted: bool, color: Color); postfix {
    let me = me();
    if !me.alive() || !me.Data().live().is_some_and(|d| d.Role().live().is_some_and(|r| r.IsImpostor())) { return; }
    let red = [Spy::spy.get(), if Sidekick::wasTeamRed.get() { Sidekick::sidekick.get() } else { PlayerControl::NULL }, if Jackal::wasTeamRed.get() { Jackal::jackal.get() } else { PlayerControl::NULL }];
    if red.iter().all(|p| !p.alive()) { return; }
    if let Some(from) = named(&name.to_string(), true) { if red.contains(&from) { this.NameText().set_color(Palette::ImpostorRed()); } }
} }
patch! { ADD = ChatController::M_AddChat, (this: ChatController, from: PlayerControl, text: Str, censor: bool); prefix {
    if this != HudManager::Instance().Chat() { return Run; }
    let me = me();
    if !me.alive() || MeetingHud::Instance().alive() || LobbyBehaviour::Instance().alive() || me.Data().IsDead() || Lovers::enableChat.get() && isLover(me) || from.PlayerId() == me.PlayerId() { Run } else { Skip }
} }
