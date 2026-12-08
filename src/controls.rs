//! The game's controls: named actions and the keys and gamepad inputs bound
//! to them. Will and the session hear `actions/pressed` and
//! `actions/released` and never read keys, so rebinding needs no code.

/// Action names, as `actions/*` carries them.
pub const UP: &str = "up";
pub const DOWN: &str = "down";
pub const LEFT: &str = "left";
pub const RIGHT: &str = "right";
pub const ATTACK: &str = "attack";
/// Held while running.
pub const RUN: &str = "run";
/// Starts a jump.
pub const JUMP: &str = "jump";
pub const INTERACT: &str = "interact";
pub const PAUSE: &str = "pause";
/// Toggles the collider outlines.
pub const DEBUG: &str = "debug";

/// The default bindings, in the input-actions JSON format.
pub const BINDINGS: &str = r#"{
    "up": ["W", "Up", "pad:DPadUp", "axis:LeftY:-"],
    "down": ["S", "Down", "pad:DPadDown", "axis:LeftY:+"],
    "left": ["A", "Left", "pad:DPadLeft", "axis:LeftX:-"],
    "right": ["D", "Right", "pad:DPadRight", "axis:LeftX:+"],
    "attack": ["J", "K", "pad:West"],
    "run": ["Left Shift", "pad:LeftShoulder"],
    "jump": ["Space", "pad:South"],
    "interact": ["E", "pad:North"],
    "pause": ["Escape", "pad:Start"],
    "debug": ["F3"]
}"#;

/// The input-actions module with the default bindings.
pub fn actions() -> bones_kernel::input_actions::InputActions {
    bones_kernel::input_actions::InputActions::new(BINDINGS).expect("the default bindings parse")
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_default_bindings_parse_and_name_every_action() {
        let table = bones_kernel::input_actions::Bindings::parse(super::BINDINGS).unwrap();
        for action in [
            super::UP,
            super::DOWN,
            super::LEFT,
            super::RIGHT,
            super::ATTACK,
            super::RUN,
            super::JUMP,
            super::INTERACT,
            super::PAUSE,
            super::DEBUG,
        ] {
            assert!(table.contains_key(action), "{action}");
        }
    }
}
