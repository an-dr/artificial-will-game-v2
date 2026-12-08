use bones_kernel::game_ui::{parse_document, Document, Record, Ui, Value};

use super::*;

/// A screen's document with the theme applied, as the module resolves `extends`.
fn resolved(screen: Screen) -> Document {
    let mut doc = parse_document(document(screen).expect("a visible screen has a document"))
        .expect("menu screen documents are valid");
    assert_eq!(doc.extends.as_deref(), Some(THEME_SCREEN), "{screen:?}");
    doc.inherit(&parse_document(THEME).expect("screens/theme.json is valid"));
    doc
}

/// The resolution records as the module receives them.
fn records(json: &str) -> Vec<Record> {
    let rows: Vec<serde_json::Map<String, serde_json::Value>> = serde_json::from_str(json).unwrap();
    rows.into_iter()
        .map(|row| {
            row.into_iter()
                .map(|(k, v)| (k, Value::Text(v.as_str().unwrap().to_owned())))
                .collect()
        })
        .collect()
}

const VISIBLE: [Screen; 6] = [
    Screen::Start,
    Screen::LevelSelection,
    Screen::Pause,
    Screen::Settings,
    Screen::Controls,
    Screen::GameOver,
];

fn ui_for(screen: Screen) -> Ui {
    let mut ui = Ui::new(resolved(screen));
    ui.set("menu.backdrop", true);
    ui.set("menu.continue", false);
    ui.set("settings.fullscreen", "Off");
    for bus in ["master", "music", "sfx"] {
        ui.set(format!("audio.{bus}"), 0.8);
    }
    ui.set_list(
        "levels.areas",
        records(&area_records(["Grass Field", "Ruins", "White Harbour"])),
    );
    ui.set_list(
        "settings.resolutions",
        records(&resolution_records(
            DisplayPreferences::default(),
            &[(800, 600), (1920, 1080)],
        )),
    );
    ui
}

fn buttons(dump: &str) -> Vec<&str> {
    dump.lines()
        .filter(|l| l.trim_start().starts_with("button"))
        .collect()
}

#[test]
fn every_screen_loads_without_diagnostics() {
    for screen in VISIBLE {
        let problems = ui_for(screen).diagnostics();
        assert!(problems.is_empty(), "{screen:?}: {problems:?}");
    }
    assert!(document(Screen::Gameplay).is_none());
}

#[test]
fn every_screen_has_its_buttons_inside_the_canvas() {
    for (screen, expected) in [
        (Screen::Start, 4),
        (Screen::LevelSelection, 4),
        (Screen::Pause, 6),
        (Screen::Settings, 5),
        (Screen::Controls, 1),
        (Screen::GameOver, 1),
    ] {
        let dump = ui_for(screen).layout_dump(960, 540);
        let found = buttons(&dump);
        assert_eq!(found.len(), expected, "{screen:?}\n{dump}");
        for line in found {
            let at = line.rsplit_once('@').unwrap().1;
            let (pos, size) = at.split_once(' ').unwrap();
            let (x, y) = pos.split_once(',').unwrap();
            let (w, h) = size.split_once('x').unwrap();
            let (x, y): (i32, i32) = (x.parse().unwrap(), y.parse().unwrap());
            let (w, h): (i32, i32) = (w.parse().unwrap(), h.parse().unwrap());
            assert!(
                x >= 0 && y >= 0 && x + w <= 960 && y + h <= 540,
                "{screen:?}: {line}"
            );
        }
    }
}

#[test]
fn every_button_action_is_understood() {
    for screen in VISIBLE {
        let dump = ui_for(screen).layout_dump(960, 540);
        for line in buttons(&dump) {
            let action = line
                .split("[action=")
                .nth(1)
                .and_then(|rest| rest.split(']').next())
                .unwrap_or_else(|| panic!("button without action: {line}"));
            assert!(MenuAction::parse(action).is_some(), "{screen:?}: {action}");
        }
    }
}

#[test]
fn escape_maps_to_each_screens_way_back() {
    for (screen, back) in [
        (Screen::Start, None),
        (Screen::LevelSelection, Some("back")),
        (Screen::Pause, Some("resume")),
        (Screen::Settings, Some("back")),
        (Screen::Controls, Some("back")),
        (Screen::GameOver, None),
    ] {
        assert_eq!(resolved(screen).back.as_deref(), back, "{screen:?}");
    }
}

#[test]
fn settings_marks_the_current_resolution_and_sends_its_index() {
    let mut ui = ui_for(Screen::Settings);
    let dump = ui.layout_dump(960, 540);
    assert!(
        dump.contains(r#""800 x 600  <" [action=resolution:0]"#),
        "{dump}"
    );
    assert!(
        dump.contains(r#""1920 x 1080" [action=resolution:1]"#),
        "{dump}"
    );
    assert!(dump.contains(r#""Fullscreen: Off""#), "{dump}");
}

#[test]
fn actions_parse_and_reject_unknown_strings() {
    assert_eq!(MenuAction::parse("area:2"), Some(MenuAction::Area(2)));
    assert_eq!(
        MenuAction::parse("reset-progress"),
        Some(MenuAction::ResetProgress)
    );
    assert_eq!(MenuAction::parse("area:"), None);
    assert_eq!(MenuAction::parse("level:one"), None);
    assert_eq!(
        MenuAction::parse("resolution:12"),
        Some(MenuAction::Resolution(12))
    );
    assert_eq!(MenuAction::parse("resolution:x"), None);
    assert_eq!(MenuAction::parse("dance"), None);
}

#[test]
fn the_level_list_shows_every_area_title_and_sends_its_index() {
    let dump = ui_for(Screen::LevelSelection).layout_dump(960, 540);
    assert!(dump.contains(r#""Grass Field" [action=area:0]"#), "{dump}");
    assert!(
        dump.contains(r#""White Harbour" [action=area:2]"#),
        "{dump}"
    );
    assert_eq!(
        area_records([r#"A "quoted" one"#]),
        r#"[{"label":"A \"quoted\" one"}]"#
    );
}

#[test]
fn menu_screens_draw_above_the_hud() {
    // Will's HUD draws on layer 235; menus cover it.
    for screen in VISIBLE {
        assert_eq!(resolved(screen).layer, 250, "{screen:?}");
    }
}

#[test]
fn a_volume_slider_names_its_bus_and_level() {
    assert_eq!(
        MenuAction::parse("volume:music:0.25"),
        Some(MenuAction::Volume(1, 250))
    );
    assert_eq!(MenuAction::parse("volume:voice:0.5"), None);
}
