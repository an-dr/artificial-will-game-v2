//! The menu's screens as game-ui documents, and the actions they send.
//!
//! Each screen lives in the repository's `screens/<name>.json` and extends the shared
//! `screens/theme.json`, which the menu shows first under the name
//! `theme`. The documents name actions as strings; this module is the one
//! place those strings are given meaning.

use bones_kernel::messages::states::{PAUSE_EFFECTS, PAUSE_SOUND, PAUSE_WORLD};
use serde_json::json;

use crate::session::display_preferences::DisplayPreferences;

/// The shared theme, shown under [`THEME_SCREEN`] for the screens to extend.
pub const THEME: &str = include_str!("../../screens/theme.json");

/// The name the theme is shown under; the screens' `extends` names it.
pub const THEME_SCREEN: &str = "theme";

/// The name every menu screen is shown under: one screen at a time.
pub const SCREEN: &str = "menu";

/// The game's states. `PLAY` is live gameplay; each other one has a screen.
pub const START_STATE: &str = "start";
pub const LEVELS_STATE: &str = "levels";
pub const PLAY_STATE: &str = "play";
pub const PAUSE_STATE: &str = "pause";
pub const SETTINGS_STATE: &str = "settings";
pub const GAME_OVER_STATE: &str = "game-over";
const START: &str = include_str!("../../screens/start.json");
const LEVEL_SELECTION: &str = include_str!("../../screens/level-selection.json");
const PAUSE: &str = include_str!("../../screens/pause.json");
const SETTINGS: &str = include_str!("../../screens/settings.json");
const GAME_OVER: &str = include_str!("../../screens/game-over.json");

/// What a menu button asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    /// Back to where Will was saved.
    Continue,
    Start,
    Settings,
    Quit,
    /// The area at this index of the level list.
    Area(usize),
    ResetProgress,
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
            "continue" => Self::Continue,
            "start" => Self::Start,
            "settings" => Self::Settings,
            "quit" => Self::Quit,
            "reset-progress" => Self::ResetProgress,
            "back" => Self::Back,
            "resume" => Self::Resume,
            "levels" => Self::Levels,
            "main-menu" => Self::MainMenu,
            "fullscreen" => Self::Fullscreen,
            other => match other.split_once(':')? {
                ("resolution", index) => Self::Resolution(index.parse().ok()?),
                ("area", index) => Self::Area(index.parse().ok()?),
                _ => return None,
            },
        })
    }
}

/// The document a state shows; `None` during gameplay.
pub fn document(state: &str) -> Option<&'static str> {
    Some(match state {
        START_STATE => START,
        LEVELS_STATE => LEVEL_SELECTION,
        PAUSE_STATE => PAUSE,
        SETTINGS_STATE => SETTINGS,
        GAME_OVER_STATE => GAME_OVER,
        _ => return None,
    })
}

/// What a state pauses. The menus hold the world; the pause screen holds
/// effects and sounds too, while game over lets the last hit play out.
pub fn pauses(state: &str) -> u8 {
    match state {
        PLAY_STATE => 0,
        PAUSE_STATE => PAUSE_WORLD | PAUSE_EFFECTS | PAUSE_SOUND,
        _ => PAUSE_WORLD,
    }
}

/// The level list as JSON records, one per area title, in list order.
pub fn area_records<'a>(titles: impl IntoIterator<Item = &'a str>) -> String {
    let records: Vec<_> = titles
        .into_iter()
        .map(|title| json!({ "label": title }))
        .collect();
    serde_json::Value::Array(records).to_string()
}

/// The settings screen's resolution list as JSON records, one per mode,
/// the current one marked.
pub fn resolution_records(preferences: DisplayPreferences, resolutions: &[(u32, u32)]) -> String {
    let records: Vec<String> = resolutions
        .iter()
        .map(|&(width, height)| {
            let current = (width, height) == (preferences.width, preferences.height);
            let marker = if current { "  <" } else { "" };
            format!(r#"{{"label":"{width} x {height}{marker}"}}"#)
        })
        .collect();
    format!("[{}]", records.join(","))
}

#[cfg(test)]
mod tests;
