use super::*;

#[test]
fn each_movement_action_drives_at_the_original_speed() {
    for (key, expected) in [
        ("up", (0.0, -160.0)),
        ("down", (0.0, 160.0)),
        ("left", (-160.0, 0.0)),
        ("right", (160.0, 0.0)),
    ] {
        let mut held = HeldKeys::default();
        held.set(key, true);
        assert_eq!(held.velocity(), expected);
    }
}

#[test]
fn opposing_keys_cancel_and_releasing_one_restores_the_other() {
    let mut held = HeldKeys::default();
    held.set("left", true);
    held.set("right", true);
    assert_eq!(held.velocity(), (0.0, 0.0));

    held.set("right", false);
    assert_eq!(held.velocity(), (-160.0, 0.0));
}

#[test]
fn diagonal_movement_is_not_normalized() {
    let mut held = HeldKeys::default();
    held.set("up", true);
    held.set("right", true);
    assert_eq!(held.velocity(), (160.0, -160.0));
}

#[test]
fn other_actions_do_not_change_movement() {
    let mut held = HeldKeys::default();
    held.set("attack", true);
    assert_eq!(held.velocity(), (0.0, 0.0));
}
