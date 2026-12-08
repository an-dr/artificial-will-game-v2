use crate::session::screen::Screen;

/// What a menu transition asks the session to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionRequest {
    /// Start a new session in the named area, replacing any current one.
    Start(String),
    /// End the session and return to the menus.
    Stop,
}

/// Pure navigation state for the game menu and the active session's area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuState {
    screen: Screen,
    settings_return: Screen,
    active_area: Option<String>,
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            screen: Screen::Start,
            settings_return: Screen::Start,
            active_area: None,
        }
    }
}

impl MenuState {
    /// Returns the currently visible menu screen.
    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// The area of the current gameplay session, if any.
    pub fn active_area(&self) -> Option<&str> {
        self.active_area.as_deref()
    }

    /// Opens level selection from the current menu context.
    pub fn open_level_selection(&mut self) {
        self.screen = Screen::LevelSelection;
    }

    /// Starts a new session in `area` and enters gameplay.
    pub fn select_area(&mut self, area: &str) -> SessionRequest {
        self.active_area = Some(area.to_string());
        self.screen = Screen::Gameplay;
        SessionRequest::Start(area.to_string())
    }

    /// Moves the live session to `area`, as an area's script asked; `false`
    /// outside live gameplay.
    pub fn travel(&mut self, area: &str) -> bool {
        if self.screen != Screen::Gameplay || self.active_area.is_none() {
            return false;
        }
        self.active_area = Some(area.to_string());
        true
    }

    /// Opens game over for a live session; `false` means defeat is not applicable.
    pub fn show_game_over(&mut self) -> bool {
        if self.screen != Screen::Gameplay || self.active_area.is_none() {
            return false;
        }
        self.screen = Screen::GameOver;
        true
    }

    /// Returns from level selection; `false` means the transition was unavailable.
    pub fn cancel_level_selection(&mut self) -> bool {
        if self.screen != Screen::LevelSelection {
            return false;
        }
        self.screen = if self.active_area.is_some() {
            Screen::Pause
        } else {
            Screen::Start
        };
        true
    }

    /// Pauses live gameplay; `false` means no live gameplay screen was active.
    pub fn pause(&mut self) -> bool {
        if self.screen != Screen::Gameplay || self.active_area.is_none() {
            return false;
        }
        self.screen = Screen::Pause;
        true
    }

    /// Resumes paused gameplay; `false` means the pause screen was not active.
    pub fn resume(&mut self) -> bool {
        if self.screen != Screen::Pause {
            return false;
        }
        self.screen = Screen::Gameplay;
        true
    }

    /// Opens settings; `false` means the current screen cannot open them.
    pub fn open_settings(&mut self) -> bool {
        if !matches!(self.screen, Screen::Start | Screen::Pause) {
            return false;
        }
        self.settings_return = self.screen;
        self.screen = Screen::Settings;
        true
    }

    /// Opens the controls list; `false` means the current screen cannot open it.
    pub fn open_controls(&mut self) -> bool {
        if !matches!(self.screen, Screen::Start | Screen::Pause) {
            return false;
        }
        self.settings_return = self.screen;
        self.screen = Screen::Controls;
        true
    }

    /// Closes the controls list to its opener; `false` means it was not open.
    pub fn close_controls(&mut self) -> bool {
        if self.screen != Screen::Controls {
            return false;
        }
        self.screen = self.settings_return;
        true
    }

    /// Closes settings to their opener; `false` means settings were not open.
    pub fn close_settings(&mut self) -> bool {
        if self.screen != Screen::Settings {
            return false;
        }
        self.screen = self.settings_return;
        true
    }

    /// Returns home and requests that any active session be stopped.
    pub fn return_to_start(&mut self) -> Option<SessionRequest> {
        let request = self.active_area.take().map(|_| SessionRequest::Stop);
        self.screen = Screen::Start;
        request
    }
}

#[cfg(test)]
mod tests;
