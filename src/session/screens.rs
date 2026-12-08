//! The menu's screens as game-ui documents, and the actions they send.
//!
//! Each screen lives in the repository's `screens/<name>.json` and extends the shared
//! `screens/theme.json`, which the menu shows first under the name
//! `theme`. The documents name actions as strings; this module is the one
//! place those strings are given meaning.

use serde_json::json;

use crate::session::display_preferences::DisplayPreferences;
use crate::session::screen::Screen;

/// The shared theme, shown under [`THEME_SCREEN`] for the screens to extend.
pub const THEME: &str = include_str!("../../screens/theme.json");

/// The name the theme is shown under; the screens' `extends` names it.
pub const THEME_SCREEN: &str = "theme";

/// The name every menu screen is shown under: one screen at a time.
pub const SCREEN: &str = "menu";
const START: &str = include_str!("../../screens/start.json");
const LEVEL_SELECTION: &str = include_str!("../../screens/level-selection.json");
const PAUSE: &str = include_str!("../../screens/pause.json");
const SETTINGS: &str = include_str!("../../screens/settings.json");
const CONTROLS: &str = include_str!("../../screens/controls.json");
const GAME_OVER: &str = include_str!("../../screens/game-over.json");

/// What a menu button asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    /// Back to where Will was saved.
    Continue,
    Start,
    Settings,
    Controls,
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
    /// A volume slider: the bus at this index of [`AUDIO_BUSES`], set to
    /// thousandths of full volume.
    Volume(usize, u16),
}

/// The mixer buses the settings screen shows a slider for, as `audio.<bus>` values.
pub const AUDIO_BUSES: [&str; 3] = ["master", "music", "sfx"];

impl MenuAction {
    /// The action a document's action string names.
    pub fn parse(action: &str) -> Option<Self> {
        Some(match action {
            "continue" => Self::Continue,
            "start" => Self::Start,
            "settings" => Self::Settings,
            "controls" => Self::Controls,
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
                ("volume", rest) => {
                    let (bus, value) = rest.split_once(':')?;
                    let bus = AUDIO_BUSES.iter().position(|name| *name == bus)?;
                    let value: f32 = value.parse().ok()?;
                    Self::Volume(bus, (value.clamp(0.0, 1.0) * 1000.0).round() as u16)
                }
                _ => return None,
            },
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
        Screen::Controls => CONTROLS,
        Screen::GameOver => GAME_OVER,
        Screen::Gameplay => return None,
    })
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
