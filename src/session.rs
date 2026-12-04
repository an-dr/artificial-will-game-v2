//! The session: the menu flow and the game's lifecycle as a native module.
//! It moves the game between states on bones' state stack, which pauses the
//! world under the menus, shows each state's menu through game-ui, loads
//! areas through the area module (it controls both), and keeps the display
//! preferences.

mod display_preferences;
mod resolution_options;
mod screens;

use bones_kernel::bus::{Envelope, Handler, Module, ModuleContext, Registry};
use bones_kernel::display::DisplayInfo;
use bones_kernel::exit::ExitRequest;
use bones_kernel::messages::actions::Pressed;
use bones_kernel::messages::area::{ClearFlags, Load, Transition, Unload};
use bones_kernel::messages::game_core::{EntityOp, EntityOpMessage};
use bones_kernel::messages::game_ui::{Action, Hide, Set, Show, Value};
use bones_kernel::messages::gfx::SetDisplay;
use bones_kernel::messages::persistence::{Save, ENDPOINT as PERSISTENCE};
use bones_kernel::messages::states::{Changed, Pop, Push, Reset};
use bones_kernel::messages::{DecodeMessage, Message};
use bones_kernel::read_tick_dt;
use serde::Deserialize;

use crate::bus::Publisher;
use crate::messages::{ContinueSaved, PlayerDefeated, ProgressReset, SavedPlace, SessionReset};
use display_preferences::DisplayPreferences;
use resolution_options::normalize_resolutions;
use screens::{
    area_records, document, pauses, resolution_records, MenuAction, GAME_OVER_STATE, LEVELS_STATE,
    PAUSE_STATE, PLAY_STATE, SCREEN, SETTINGS_STATE, START_STATE, THEME, THEME_SCREEN,
};

/// The session's name on the bus: the owner of the menu screens and the
/// area module's controller.
pub const NAME: &str = "session";

/// One area the area module lists.
#[derive(Debug, Clone, PartialEq, Deserialize)]
struct AreaEntry {
    name: String,
    title: String,
}

/// The values the menu screens bind, as last sent to game-ui.
#[derive(Debug, Clone, PartialEq)]
struct Bound {
    backdrop: bool,
    fullscreen: &'static str,
    resolutions: String,
    areas: String,
    can_continue: bool,
}

pub struct Session {
    bus: Publisher,
    registry: Option<Registry>,
    exit: Option<ExitRequest>,
    display: DisplayInfo,
    started: bool,
    /// The state stack as bones last reported it, one name per line.
    states: String,
    preferences: DisplayPreferences,
    resolutions: Vec<(u32, u32)>,
    areas: Vec<AreaEntry>,
    /// Will's saved area, which Continue loads.
    saved_area: Option<String>,
    /// The document game-ui shows for the menu; `None` while nothing is shown.
    shown: Option<&'static str>,
    /// The values last sent; `None` before the first screen.
    bound: Option<Bound>,
}

impl Session {
    pub fn new() -> Self {
        let preferences = DisplayPreferences::default();
        Self {
            bus: Publisher::new(NAME),
            registry: None,
            exit: None,
            display: DisplayInfo::default(),
            started: false,
            states: String::new(),
            preferences,
            resolutions: vec![(preferences.width, preferences.height)],
            areas: Vec::new(),
            saved_area: None,
            shown: None,
            bound: None,
        }
    }

    fn call(&self, endpoint: &str) -> Option<Vec<u8>> {
        self.registry.as_ref()?.call(NAME, endpoint, &[]).ok()
    }

    /// The first tick: every module is registered, so the saved preferences
    /// and the area list can be read.
    fn start(&mut self) {
        let mut modes = self.display.modes.clone();
        modes.extend(self.display.native);
        self.resolutions = normalize_resolutions(modes);
        let saved = self
            .call(PERSISTENCE)
            .and_then(|bytes| DisplayPreferences::decode(&bytes))
            .filter(|saved| self.resolutions.contains(&(saved.width, saved.height)));
        self.preferences = saved.unwrap_or_default();
        self.apply_display();
        self.refresh_areas();
        self.bus.publish(&Show {
            screen: THEME_SCREEN,
            document: THEME,
        });
        self.reset(START_STATE);
    }

    /// The state on top.
    fn state(&self) -> &str {
        self.states.lines().last().unwrap_or("")
    }

    /// Whether a session runs, under whatever is open over it.
    fn in_session(&self) -> bool {
        self.states.lines().any(|state| state == PLAY_STATE)
    }

    fn push(&self, state: &str) {
        self.bus.publish(&Push {
            pauses: pauses(state),
            name: state,
        });
    }

    fn pop(&self, state: &str) {
        self.bus.publish(&Pop { name: state });
    }

    fn reset(&self, state: &str) {
        self.bus.publish(&Reset {
            pauses: pauses(state),
            name: state,
        });
    }

    fn refresh_areas(&mut self) {
        self.areas = self
            .call("area")
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
    }

    fn apply_display(&self) {
        self.bus.publish(&SetDisplay {
            width: self.preferences.width,
            height: self.preferences.height,
            fullscreen: self.preferences.fullscreen,
        });
    }

    fn save_display(&self) {
        self.bus.publish(&Save {
            bytes: &self.preferences.encode(),
        });
    }

    /// Ends whatever runs and clears the world.
    fn clear_world(&self) {
        self.bus.publish(&Unload);
        self.bus.publish(&EntityOpMessage(EntityOp::Reset));
    }

    /// Starts a new session in `area`, replacing any current one.
    fn start_session(&self, area: &str) {
        self.reset(PLAY_STATE);
        self.clear_world();
        self.bus.publish(&SessionReset);
        self.bus.publish(&Load { area });
    }

    /// Brings game-ui in line with the state on top: its document, and the
    /// values it binds when they changed. Nothing shows in gameplay.
    fn sync_screen(&mut self) {
        let Some(doc) = document(self.state()) else {
            if self.shown.take().is_some() {
                self.bus.publish(&Hide { screen: SCREEN });
            }
            return;
        };
        let bound = Bound {
            backdrop: !self.in_session(),
            fullscreen: if self.preferences.fullscreen {
                "On"
            } else {
                "Off"
            },
            resolutions: resolution_records(self.preferences, &self.resolutions),
            areas: area_records(self.areas.iter().map(|area| area.title.as_str())),
            can_continue: self.continue_area().is_some(),
        };
        let before = self.bound.replace(bound.clone());
        let changed =
            |same: fn(&Bound, &Bound) -> bool| !before.as_ref().is_some_and(|b| same(b, &bound));
        if changed(|a, b| a.backdrop == b.backdrop) {
            self.set_value("menu.backdrop", Value::Bool(bound.backdrop));
        }
        if changed(|a, b| a.fullscreen == b.fullscreen) {
            self.set_value("settings.fullscreen", Value::Text(bound.fullscreen));
        }
        if changed(|a, b| a.resolutions == b.resolutions) {
            self.set_value("settings.resolutions", Value::List(&bound.resolutions));
        }
        if changed(|a, b| a.can_continue == b.can_continue) {
            self.set_value("menu.continue", Value::Bool(bound.can_continue));
        }
        if changed(|a, b| a.areas == b.areas) {
            self.set_value("levels.areas", Value::List(&bound.areas));
        }
        if self.shown != Some(doc) {
            self.bus.publish(&Show {
                screen: SCREEN,
                document: doc,
            });
            self.shown = Some(doc);
        }
    }

    fn set_value(&self, name: &str, value: Value) {
        self.bus.publish(&Set {
            screen: SCREEN,
            name,
            value,
        });
    }

    /// The saved area, if it is still one of the areas.
    fn continue_area(&self) -> Option<String> {
        let area = self.saved_area.as_ref()?;
        self.areas
            .iter()
            .any(|entry| &entry.name == area)
            .then(|| area.clone())
    }

    fn activate(&mut self, action: MenuAction) {
        match action {
            MenuAction::Continue => {
                if let Some(area) = self.continue_area() {
                    self.bus.publish(&ContinueSaved);
                    self.start_session(&area);
                }
            }
            MenuAction::Quit => {
                if let Some(exit) = &self.exit {
                    exit.request();
                }
            }
            MenuAction::Start | MenuAction::Levels => {
                self.refresh_areas();
                self.push(LEVELS_STATE);
            }
            MenuAction::Settings => self.push(SETTINGS_STATE),
            MenuAction::Area(index) => {
                if let Some(area) = self.areas.get(index) {
                    self.start_session(&area.name);
                }
            }
            MenuAction::Back => {
                let state = self.state();
                if state == LEVELS_STATE || state == SETTINGS_STATE {
                    self.pop(state);
                }
            }
            MenuAction::Resume => self.pop(PAUSE_STATE),
            MenuAction::MainMenu => {
                if self.in_session() {
                    self.clear_world();
                }
                self.reset(START_STATE);
            }
            MenuAction::Fullscreen => {
                self.preferences.fullscreen = !self.preferences.fullscreen;
                self.apply_display();
                self.save_display();
            }
            MenuAction::Resolution(index) => {
                if let Some(&(width, height)) = self.resolutions.get(index) {
                    self.preferences.width = width;
                    self.preferences.height = height;
                    self.apply_display();
                    self.save_display();
                }
            }
            MenuAction::ResetProgress => {
                self.bus.publish(&ProgressReset);
                self.bus.publish(&ClearFlags);
            }
        }
    }

    /// An area's script asks for another area: the session travels there,
    /// keeping Will's stats.
    fn travel(&mut self, area: &str) {
        if self.areas.iter().all(|entry| entry.name != area) {
            self.refresh_areas();
        }
        if self.areas.iter().any(|entry| entry.name == area) && self.state() == PLAY_STATE {
            self.bus.publish(&Load { area });
        }
    }
}

/// The menu action a game-ui action names, when it is from the session's own screen.
fn menu_action(sender: &str, payload: &[u8]) -> Option<Result<MenuAction, String>> {
    let action = Action::decode(payload).ok()?;
    if sender != "game-ui" || action.owner != NAME || action.screen != SCREEN {
        return None;
    }
    Some(MenuAction::parse(action.action).ok_or_else(|| action.action.to_owned()))
}

impl Module for Session {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus.connect(ctx)?;
        self.registry = ctx.get_service::<Registry>().cloned();
        self.exit = ctx.get_service::<ExitRequest>().cloned();
        self.display = ctx
            .get_service::<DisplayInfo>()
            .cloned()
            .unwrap_or_default();
        for topic in [
            Action::TOPIC,
            Pressed::TOPIC,
            Changed::TOPIC,
            PlayerDefeated::TOPIC,
            SavedPlace::TOPIC,
            Transition::TOPIC,
            "core/tick",
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

impl Handler for Session {
    fn handle(&mut self, envelope: &Envelope) {
        if read_tick_dt(envelope).is_some() {
            if !std::mem::replace(&mut self.started, true) {
                self.start();
            }
            self.sync_screen();
            return;
        }
        let payload = envelope.payload.as_slice();
        let sender = envelope.sender.as_str();
        match envelope.topic.as_str() {
            Action::TOPIC => match menu_action(sender, payload) {
                Some(Ok(action)) => self.activate(action),
                Some(Err(unknown)) => eprintln!("session: unknown action `{unknown}`"),
                None => {}
            },
            Pressed::TOPIC if sender == "actions" => {
                let pause =
                    Pressed::decode(payload).is_ok_and(|p| p.action == crate::controls::PAUSE);
                if pause && self.state() == PLAY_STATE {
                    self.push(PAUSE_STATE);
                }
            }
            Changed::TOPIC if sender == "states" => {
                if let Ok(changed) = Changed::decode(payload) {
                    self.states = changed.stack.to_string();
                }
            }
            SavedPlace::TOPIC if sender == crate::will::NAME => {
                if let Ok(saved) = SavedPlace::decode(payload) {
                    self.saved_area = (!saved.area.is_empty()).then(|| saved.area.to_string());
                }
            }
            PlayerDefeated::TOPIC if sender == crate::will::NAME => {
                if self.state() == PLAY_STATE {
                    self.push(GAME_OVER_STATE);
                }
            }
            Transition::TOPIC => {
                if let Ok(transition) = Transition::decode(payload) {
                    self.travel(transition.area);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bones_kernel::messages::EncodeMessage;

    #[test]
    fn only_game_ui_actions_for_the_menu_screen_are_taken() {
        let action = |owner, screen, action| {
            Action {
                owner,
                screen,
                action,
            }
            .encode()
        };
        assert_eq!(
            menu_action("game-ui", &action(NAME, SCREEN, "start")),
            Some(Ok(MenuAction::Start))
        );
        assert_eq!(
            menu_action("game-ui", &action(NAME, SCREEN, "dance")),
            Some(Err("dance".to_owned()))
        );
        assert_eq!(
            menu_action("game-ui", &action("will", SCREEN, "start")),
            None
        );
        assert_eq!(
            menu_action("game-ui", &action(NAME, "theme", "start")),
            None
        );
        assert_eq!(menu_action("rogue", &action(NAME, SCREEN, "start")), None);
    }
}
