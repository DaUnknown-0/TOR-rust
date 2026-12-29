//! Before the lobby: its size (DynamicLobbies.cs), the game modes of The Other Roles (CreateOptionsPickerPatch.cs), back into a lobby with a key
//! (LobbyScreenPatch.cs).
use tor_rules::prelude::*;
use d::DynamicLobbies::LobbyLimit;
use d::TORMapOptions::gameMode;

/// What the server is told. The real limit is `LobbyLimit`, so that it can change later.
const SERVER: i32 = 15;
fn free_chat() { DataManager::Settings().Multiplayer().set_ChatMode(QuickChatModes::FreeChatOrQuickChat); }

patch! { SIZE = ChatController::M_SendChat, (this: ChatController); prefix {
    let c = AmongUsClient::Instance();
    let typed = this.freeChatField().Text().to_string();
    if c.GameState() == InnerNetClient_GameStates::Started || !typed.to_lowercase().starts_with("/size ") || !c.AmHost() || !c.CanBan() { return Run; }
    let say = |s: String| this.AddChat(me(), s, true);
    // the original takes 0 for a text that is no number, and nobody can join any more
    match typed.get(6..).and_then(|n| n.trim().parse::<i32>().ok()) {
        None => say("Invalid Size\nUsage: /size {amount}".into()),
        Some(n) => {
            let n = n.clamp(4, 15);
            LobbyLimit.set(n);
            let all = GameOptionsManager::Instance();
            if n != all.currentNormalGameOptions().MaxPlayers() {
                all.currentNormalGameOptions().set_MaxPlayers(n);
                GameStartManager::Instance().set_LastPlayerCount(n);
                me().RpcSyncSettings(all.gameOptionsFactory().ToBytes(all.currentGameOptions(), false));
                say(format!("Lobby Size changed to {n} players"));
            } else { say(format!("Lobby Size is already {n}")); }
        }
    }
    this.freeChatField().Clear();
    this.quickChatMenu().Clear();
    Skip
} }
patch! { HOSTS = InnerNetClient::M_HostGame, (this: InnerNetClient, settings: IGameOptions, filter: Obj);
    prefix {
        let o = GameOptionsManager::Instance().currentNormalGameOptions();
        LobbyLimit.set(if o.0.is_null() { SERVER } else { o.MaxPlayers() });
        settings.SetInt(Int32OptionNames::MaxPlayers, SERVER);
        free_chat();
        Run
    }
    postfix { settings.SetInt(Int32OptionNames::MaxPlayers, LobbyLimit.get()); }
}
patch! { JOINS = InnerNetClient::M_JoinGame, (this: InnerNetClient);
    prefix { free_chat(); Run }
    postfix { LAST.set(this.GameId()); }
}
/// Nobody more than the limit: the host sends them away.
pub fn too_many(c: AmongUsClient, client: ClientData) -> bool {
    if LobbyLimit.get() >= c.allClients().len() as i32 { return false; }
    if c.AmHost() {
        let w = MessageWriter::Get(SendOption::Reliable);
        w.StartMessage(4);
        w.Write_Int32(c.GameId());
        w.WritePacked(client.Id());
        w.Write_Byte(DisconnectReasons::GameFull.0 as u8);
        w.EndMessage();
        c.SendOrDisconnect(w);
        w.Recycle();
    }
    true
}

// ---------------------------------------------------------------------------------------------- the game modes

/// Our modes stand behind the two of the game (1 normal, 2 hide and seek).
const MODES: [(u8, CustomGamemodes, &str); 3] = [(3, CustomGamemodes::Guesser, "TOR Guesser"), (4, CustomGamemodes::HideNSeek, "TOR Hide N Seek"), (5, CustomGamemodes::PropHunt, "TOR Prop Hunt")];
fn show_mode(p: CreateOptionsPicker) { if let Some(m) = MODES.iter().find(|m| m.1 == gameMode.get()) { p.GameModeText().set_text(m.2); } }
patch! { MODE = CreateOptionsPicker::M_SetGameMode, (this: CreateOptionsPicker, mode: GameModes); prefix {
    if mode.0 <= GameModes::HideNSeek.0 { gameMode.set(CustomGamemodes::Classic); return Run; }
    let wanted = mode.0;
    this.SetGameMode(GameModes::Normal);
    if let Some(m) = MODES.iter().find(|m| m.0 == wanted) { gameMode.set(m.1); }
    show_mode(this);
    Skip
} }
patch! { MODE_TEXT = CreateOptionsPicker::M_Refresh, (this: CreateOptionsPicker); postfix { show_mode(this); } }
/// ObjectPoolBehavior.Get: one of the buttons that wait, or a new one.
fn take(pool: ObjectPoolBehavior) -> PoolableBehavior {
    let idle = pool.inactiveChildren();
    let b = if idle.is_empty() { instantiate(pool.Prefab(), pool.transform()) } else { let b = idle.get(idle.len() - 1); idle.remove_at(idle.len() - 1); b };
    pool.activeChildren().add(b);
    b.gameObject().SetActive(true);
    b.Reset();
    b
}
patch! { MODE_MENU = GameModeMenu::M_OnEnable, (this: GameModeMenu); prefix {
    let now = gameMode.get();
    let chosen = if now == CustomGamemodes::Classic { this.Parent().GetTargetOptions().GameMode().0 } else { MODES.iter().find(|m| m.1 == now).map_or(0, |m| m.0) };
    let buttons = this.controllerSelectable();
    buttons.clear();
    for i in 1..=5 {
        let b = take(this.ButtonPool()).cast::<ChatLanguageButton>();
        b.transform().set_localPosition(Vector3::new(0.0, 2.0 - (i - 1) as f32 * 0.5, 0.0));
        b.Text().set_text(match MODES.iter().find(|m| m.0 == i) {
            Some(m) => Str::new(m.2),
            None => TranslationController::Instance().GetString_StringNames_Array(GameModesHelpers::ModeToName().get(GameModes(i)).unwrap(), Arr::NULL),
        });
        let click = b.Button();
        click.OnClick().RemoveAllListeners();
        click.OnClick().AddListener(unity_action(move || this.ChooseOption(GameModes(i))));
        b.SetSelected(i == chosen);
        buttons.add(click.up());
        if i == chosen { this.set_defaultButtonSelected(click.up()); }
    }
    ControllerManager::Instance().OpenOverlayMenu_String_UiElement_UiElement_List_Boolean(this.name(), this.BackButton(), this.defaultButtonSelected(), buttons, false);
    Skip
} }

// ---------------------------------------------------------------------------------------------- back into a lobby

/// The lobby that was joined last.
static LAST: MainCell<Cell<i32>> = MainCell::new(Cell::new(0));
/// The clipboard is asked twice a second: Windows makes a new text every time.
struct Codes { text: Cell<TextMeshPro>, at: Cell<f32>, clipboard: RefCell<String>, shown: RefCell<String> }
static CODES: MainCell<Codes> = MainCell::new(Codes { text: Cell::new(TextMeshPro::NULL), at: Cell::new(0.0), clipboard: RefCell::new(String::new()), shown: RefCell::new(String::new()) });
fn code_in(s: &str) -> String { if s.len() == 6 && s.bytes().all(|b| b.is_ascii_alphabetic()) { s.into() } else { String::new() } }
patch! { ONLINE = MMOnlineManager::M_Start, (this: MMOnlineManager); postfix {
    if CODES.text.get().alive() { return; }
    let g = GameObject::named("lobbycode");
    let t = g.add::<TextMeshPro>();
    t.set_fontSize(2.5);
    g.transform().set_localPosition(Vector3::new(10.3, -3.9, 0.0));
    g.SetActive(true);
    CODES.text.set(t);
    CODES.shown.borrow_mut().clear();
} }
patch! { ONLINE_FRAME = MMOnlineManager::M_Update, (this: MMOnlineManager); postfix {
    let (left, right) = (Input::GetKeyDown(KeyCode::LeftShift), Input::GetKeyDown(KeyCode::RightShift));
    let now = engine::unscaled_time();
    if now >= CODES.at.get() || right || now + 1.0 < CODES.at.get() {
        CODES.at.set(now + 0.5);
        let s = tor::text(GUIUtility::systemCopyBuffer());
        CODES.clipboard.replace(code_in(&s));
    }
    let clipboard = CODES.clipboard.borrow().clone();
    let last = LAST.get();
    let c = AmongUsClient::Instance();
    if last != 0 && left { this.StartCoroutine_IEnumerator(c.CoJoinOnlineGameFromCode(last)); }
    else if right && !clipboard.is_empty() { this.StartCoroutine_IEnumerator(c.CoJoinOnlineGameFromCode(GameCode::GameNameToInt(&*clipboard))); }
    let Some(t) = CODES.text.get().live() else { return };
    let hidden = DataManager::Settings().Gameplay().StreamerMode();
    let show = |code: String| if hidden { "****".to_string() } else { code };
    let mut s = String::new();
    if last != 0 && last != 32 {
        let code = GameCode::IntToGameName(last).to_string();
        if !code.is_empty() { s = format!("Prev Lobby: {}   [LShift]", show(code)); }
    }
    if !clipboard.is_empty() { s += &format!("\nClipboard: {}  [RShift]", show(clipboard.to_uppercase())); }
    if *CODES.shown.borrow() != s { t.set_text(&s); CODES.shown.replace(s); }
} }
