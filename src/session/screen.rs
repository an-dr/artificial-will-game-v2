/// A visible state in the game menu flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Initial title screen.
    Start,
    /// Level chooser shown before or during a session.
    LevelSelection,
    /// Menu-hidden live gameplay.
    Gameplay,
    /// In-session pause menu.
    Pause,
    /// Defeat overlay shown until the player returns to the title screen.
    GameOver,
    /// Display preferences opened from start or pause.
    Settings,
    /// The list of actions and their keys, opened from start or pause.
    Controls,
}
