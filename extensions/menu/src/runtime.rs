use bones_messages::guest::bus;
use std::cell::RefCell;

use bones_messages::extension_control::{Load, Unload};
use bones_messages::game_core::{EntityOp, EntityOpMessage};
use bones_messages::gfx::SetDisplay;
use bones_messages::input::KeyDown;
use bones_messages::persistence::{Save, ENDPOINT as PERSISTENCE};
use bones_messages::{DecodeMessage, EncodeMessage, Message};
use game_messages::{PauseChanged, PlayerDefeated, SessionReset};
use bones_module_game_ui::bones::{Screen as UiScreen, SpriteIds};
use bones_module_game_ui::Ui;

use crate::display_preferences::DisplayPreferences;
use crate::level::Level;
use crate::menu_state::MenuState;
use crate::resolution_options::normalize_resolutions;
use crate::screen::Screen;
use crate::screens::{document, resolution_records, MenuAction};
use crate::session_request::SessionRequest;
use bones_messages::guest::bindings::bones::extension::host_api::{
    list_display_modes, log, native_display_mode, request_exit, send, subscribe, DisplayMode,
    Level as LogLevel,
};

/// The menu's glyph atlases; clear of game-core's and Will's sprite ids.
const MENU_SPRITES: SpriteIds = SpriteIds { first: 0x6d65_0000 };

// `State` stays here because it is only the component adapter's thread-local
// storage and has no identity outside this file.
struct State {
    menu: MenuState,
    preferences: DisplayPreferences,
    resolutions: Vec<(u32, u32)>,
    ui: UiScreen,
    /// The screen whose document `ui` shows.
    shown: Option<Screen>,
}

impl Default for State {
    fn default() -> Self {
        let preferences = DisplayPreferences::default();
        Self {
            menu: MenuState::default(),
            preferences,
            resolutions: vec![(preferences.width, preferences.height)],
            ui: UiScreen::new(Ui::new(bones_module_game_ui::Document::default()), MENU_SPRITES),
            shown: None,
        }
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn publish_message<M: EncodeMessage>(message: M) {
    bus::publish(&message);
}

fn set_paused(paused: bool) {
    publish_message(PauseChanged { paused });
    publish_message(EntityOpMessage(EntityOp::SetPaused { paused }));
}

fn reset_game_core() {
    publish_message(SessionReset);
    publish_message(EntityOpMessage(EntityOp::Reset));
}

fn unload(extension: &str) {
    publish_message(Unload { extension });
}

fn load(extension: &str) {
    publish_message(Load { extension });
}

fn replace_session(previous: Option<Level>, next: Level) {
    set_paused(true);
    if previous.is_some() {
        unload("will");
    }
    if let Some(level) = previous {
        unload(level.extension_name());
    }
    reset_game_core();
    load(next.extension_name());
    load("will");
    set_paused(false);
}

fn stop_session(level: Level) {
    set_paused(true);
    unload("will");
    unload(level.extension_name());
    reset_game_core();
}

fn apply_session_request(request: SessionRequest) {
    match request {
        SessionRequest::Replace { previous, next } => replace_session(previous, next),
        SessionRequest::Stop(level) => stop_session(level),
    }
}

fn apply_display(preferences: DisplayPreferences) {
    publish_message(SetDisplay {
        width: preferences.width,
        height: preferences.height,
        fullscreen: preferences.fullscreen,
    });
}

fn save_display(preferences: DisplayPreferences) {
    let bytes = preferences.encode();
    publish_message(Save { bytes: &bytes });
}

fn query_resolutions() -> Vec<(u32, u32)> {
    let mut modes: Vec<_> = list_display_modes()
        .into_iter()
        .map(|DisplayMode { width, height }| (width, height))
        .collect();
    if let Some(DisplayMode { width, height }) = native_display_mode() {
        modes.push((width, height));
    }
    normalize_resolutions(modes)
}

pub fn init() {
    UiScreen::subscribe();
    bus::subscribe::<PlayerDefeated>();
    subscribe("core/tick");

    let resolutions = query_resolutions();
    let loaded = send(PERSISTENCE, &[])
        .ok()
        .and_then(|bytes| DisplayPreferences::decode(&bytes))
        .filter(|saved| resolutions.contains(&(saved.width, saved.height)));
    let preferences = loaded.unwrap_or_default();
    STATE.with(|state| {
        *state.borrow_mut() = State {
            preferences,
            resolutions,
            ..State::default()
        };
    });
    apply_display(preferences);
    log(LogLevel::Info, "menu: game-native startup screen ready");
}

pub fn shutdown() {
    let active = STATE.with(|state| state.borrow().menu.active_level());
    if let Some(level) = active {
        stop_session(level);
    }
}

/// Shows the current screen's document and the values it binds to.
fn sync_screen(state: &mut State) {
    let screen = state.menu.screen();
    if state.shown != Some(screen) {
        if let Some(doc) = document(screen) {
            state.ui.ui_mut().set_document(doc);
        }
        state.shown = Some(screen);
    }
    let backdrop = state.menu.active_level().is_none();
    let fullscreen = if state.preferences.fullscreen {
        "On"
    } else {
        "Off"
    };
    let resolutions = resolution_records(state.preferences, &state.resolutions);
    let ui = state.ui.ui_mut();
    ui.set("menu.backdrop", backdrop);
    ui.set("settings.fullscreen", fullscreen);
    ui.set_list("settings.resolutions", resolutions);
}

pub fn publish_ui() {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        sync_screen(&mut state);
        if state.menu.screen() == Screen::Gameplay {
            UiScreen::clear();
        } else {
            state.ui.publish();
        }
    });
}

fn activate(action: MenuAction) {
    if action == MenuAction::Quit {
        request_exit();
        return;
    }
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let screen = state.menu.screen();
        match action {
            MenuAction::Start | MenuAction::Levels => state.menu.open_level_selection(),
            MenuAction::Settings => {
                state.menu.open_settings();
            }
            MenuAction::Level(level) => {
                let request = state.menu.select_level(level);
                apply_session_request(request);
            }
            MenuAction::Back if screen == Screen::Settings => {
                state.menu.close_settings();
            }
            MenuAction::Back => {
                state.menu.cancel_level_selection();
            }
            MenuAction::Resume => {
                if state.menu.resume() {
                    set_paused(false);
                }
            }
            MenuAction::MainMenu => {
                if let Some(request) = state.menu.return_to_start() {
                    apply_session_request(request);
                }
            }
            MenuAction::Fullscreen => {
                state.preferences.fullscreen = !state.preferences.fullscreen;
                apply_display(state.preferences);
                save_display(state.preferences);
            }
            MenuAction::Resolution(index) => {
                if let Some(&(width, height)) = state.resolutions.get(index) {
                    state.preferences.width = width;
                    state.preferences.height = height;
                    apply_display(state.preferences);
                    save_display(state.preferences);
                }
            }
            MenuAction::Quit => {}
        }
    });
}

/// Escape during gameplay is the one key the menu reads while no screen shows.
fn pause_from_gameplay() {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.menu.pause() {
            set_paused(true);
        }
    });
}

/// Feeds input to the shown screen and returns the actions it sent.
fn route_input(topic: &str, sender: &str, payload: &[u8]) -> Vec<String> {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.ui.track_sizes(topic, sender, payload) {
            return Vec::new();
        }
        if state.menu.screen() == Screen::Gameplay {
            let escape = topic == KeyDown::TOPIC
                && KeyDown::decode(payload).is_ok_and(|key| key.key == "Escape");
            if escape {
                drop(state);
                pause_from_gameplay();
            }
            return Vec::new();
        }
        sync_screen(&mut state);
        state.ui.handle(topic, sender, payload);
        state.ui.take_actions()
    })
}

fn accept_defeat(menu: &mut MenuState, sender: &str, payload: &[u8]) -> bool {
    if sender != "will" || PlayerDefeated::decode(payload).is_err() {
        return false;
    }
    menu.show_game_over()
}

pub fn handle_message(topic: &str, sender: &str, payload: &[u8]) {
    if topic == PlayerDefeated::TOPIC {
        let accepted =
            STATE.with(|state| accept_defeat(&mut state.borrow_mut().menu, sender, payload));
        if accepted {
            set_paused(true);
        }
        return;
    }
    for action in route_input(topic, sender, payload) {
        match MenuAction::parse(&action) {
            Some(action) => activate(action),
            None => log(LogLevel::Warn, &format!("menu: unknown action `{action}`")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_valid_defeat_from_will_opens_game_over() {
        let mut menu = MenuState::default();
        menu.select_level(Level::One);

        assert!(!accept_defeat(&mut menu, "rogue", &[]));
        assert!(!accept_defeat(&mut menu, "will", &[0]));
        assert!(accept_defeat(&mut menu, "will", &PlayerDefeated.encode()));
        assert_eq!(menu.screen(), Screen::GameOver);
        assert_eq!(menu.active_level(), Some(Level::One));
    }
}
