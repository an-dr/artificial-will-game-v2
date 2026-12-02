//! The menu's screens as `bones-module-game-ui` documents, and the actions they send.
//!
//! Each screen lives in `screens/<name>.json` and inherits the shared
//! `screens/theme.json`. The documents name actions as strings; this module
//! is the one place those strings are given meaning.

use bones_module_game_ui::{parse_document, record, Document, Record};

use crate::display_preferences::DisplayPreferences;
use crate::level::Level;
use crate::screen::Screen;

const THEME: &str = include_str!("../screens/theme.json");
const START: &str = include_str!("../screens/start.json");
const LEVEL_SELECTION: &str = include_str!("../screens/level-selection.json");
const PAUSE: &str = include_str!("../screens/pause.json");
const SETTINGS: &str = include_str!("../screens/settings.json");
const GAME_OVER: &str = include_str!("../screens/game-over.json");

/// What a menu button asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Start,
    Settings,
    Quit,
    Level(Level),
    Back,
    Resume,
    Levels,
    MainMenu,
    Fullscreen,
    Resolution(usize),
}

impl MenuAction {
    /// The action a document's action string names.
    pub fn parse(action: &str) -> Option<Self> {
        Some(match action {
            "start" => Self::Start,
            "settings" => Self::Settings,
            "quit" => Self::Quit,
            "level:one" => Self::Level(Level::One),
            "level:two" => Self::Level(Level::Two),
            "level:three" => Self::Level(Level::Three),
            "back" => Self::Back,
            "resume" => Self::Resume,
            "levels" => Self::Levels,
            "main-menu" => Self::MainMenu,
            "fullscreen" => Self::Fullscreen,
            other => Self::Resolution(other.strip_prefix("resolution:")?.parse().ok()?),
        })
    }
}

/// The document a screen shows, with the shared theme; `None` during gameplay.
pub fn document(screen: Screen) -> Option<Document> {
    let json = match screen {
        Screen::Start => START,
        Screen::LevelSelection => LEVEL_SELECTION,
        Screen::Pause => PAUSE,
        Screen::Settings => SETTINGS,
        Screen::GameOver => GAME_OVER,
        Screen::Gameplay => return None,
    };
    let theme = parse_document(THEME).expect("screens/theme.json is a valid document");
    let mut doc = parse_document(json).expect("menu screen documents are valid");
    doc.inherit(&theme);
    Some(doc)
}

/// The settings screen's resolution list: one record per mode, the current one marked.
pub fn resolution_records(
    preferences: DisplayPreferences,
    resolutions: &[(u32, u32)],
) -> Vec<Record> {
    resolutions
        .iter()
        .map(|&(width, height)| {
            let current = (width, height) == (preferences.width, preferences.height);
            let marker = if current { "  <" } else { "" };
            record([("label", format!("{width} x {height}{marker}").into())])
        })
        .collect()
}

#[cfg(test)]
mod tests;
