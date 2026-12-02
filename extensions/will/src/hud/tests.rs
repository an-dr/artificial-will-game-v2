use bones_module_game_ui::Ui;

use super::*;

fn dump(stats: PlayerStats) -> String {
    let mut ui = Ui::from_json(DOCUMENT).expect("screens/hud.json is a valid document");
    for (name, value) in values(stats) {
        ui.set(name, value);
    }
    assert!(ui.diagnostics().is_empty(), "{:?}", ui.diagnostics());
    ui.layout_dump(800, 600)
}

#[test]
fn hud_is_a_compact_screen_space_status_strip() {
    let dump = dump(PlayerStats {
        lives: 2,
        experience: 4,
        level: 2,
        coins: 7,
    });
    for text in ["\"LIVES 2\"", "\"LV 2\"", "\"XP 4\"", "\"COINS 7\""] {
        assert!(dump.contains(text), "{text} missing from\n{dump}");
    }
    let strip = dump.lines().find(|l| l.contains("#hud")).unwrap();
    assert!(strip.ends_with("@14,14 438x54"), "{strip}");
}

#[test]
fn experience_bar_tracks_progress_inside_the_current_level() {
    let dump = dump(PlayerStats {
        lives: 3,
        experience: 5,
        level: 2,
        coins: 0,
    });
    // Level 2 starts at 3 XP, so 5 XP is 2 of the 3 the level needs.
    assert!(dump.contains("bar #xp-bar [67%]"), "{dump}");
}

#[test]
fn hud_labels_fit_inside_the_strip() {
    let dump = dump(PlayerStats {
        lives: 3,
        experience: 99,
        level: 34,
        coins: 999,
    });
    let coins = dump.lines().find(|l| l.contains("#coins")).unwrap();
    let at = coins.rsplit_once('@').unwrap().1;
    let (pos, size) = at.split_once(' ').unwrap();
    let x: i32 = pos.split_once(',').unwrap().0.parse().unwrap();
    let w: i32 = size.split_once('x').unwrap().0.parse().unwrap();
    assert!(x + w <= 14 + 438 - 14, "{coins}");
}
