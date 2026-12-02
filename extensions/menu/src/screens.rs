//! The menu's screens as game-ui documents, and the actions they send.
//!
//! Each screen lives in `screens/<name>.json` and extends the shared
//! `screens/theme.json`, which the menu shows first under the name
//! `theme`. The documents name actions as strings; this module is the one
//! place those strings are given meaning.

use crate::display_preferences::DisplayPreferences;
use crate::level::Level;
use crate::screen::Screen;

/// The shared theme, shown under [`THEME_SCREEN`] for the screens to extend.
pub const THEME: &str = include_str!("../screens/theme.json");

/// The name the theme is shown under; the screens' `extends` names it.
pub const THEME_SCREEN: &str = "theme";

/// The name every menu screen is shown under: one screen at a time.
pub const SCREEN: &str = "menu";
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

/// The document a screen shows; `None` during gameplay.
pub fn document(screen: Screen) -> Option<&'static str> {
    Some(match screen {
        Screen::Start => START,
        Screen::LevelSelection => LEVEL_SELECTION,
        Screen::Pause => PAUSE,
        Screen::Settings => SETTINGS,
        Screen::GameOver => GAME_OVER,
        Screen::Gameplay => return None,
    })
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
