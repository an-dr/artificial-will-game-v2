use super::*;

#[test]
fn starts_without_a_gameplay_session() {
    let state = MenuState::default();
    assert_eq!(state.screen(), Screen::Start);
    assert_eq!(state.active_area(), None);
}

#[test]
fn selecting_an_area_starts_a_session_and_enters_gameplay() {
    let mut state = MenuState::default();
    state.open_level_selection();
    assert_eq!(
        state.select_area("grass-field"),
        SessionRequest::Start("grass-field".into())
    );
    assert_eq!(state.screen(), Screen::Gameplay);
    assert_eq!(state.active_area(), Some("grass-field"));

    state.pause();
    state.open_level_selection();
    assert_eq!(
        state.select_area("ruins"),
        SessionRequest::Start("ruins".into())
    );
    assert_eq!(state.active_area(), Some("ruins"));
}

#[test]
fn a_script_moves_only_a_live_session() {
    let mut state = MenuState::default();
    assert!(!state.travel("ruins"));
    state.select_area("white-harbour");
    assert!(state.travel("ruins"));
    assert_eq!(state.active_area(), Some("ruins"));
    state.pause();
    assert!(!state.travel("grass-field"));
    assert_eq!(state.active_area(), Some("ruins"));
}

#[test]
fn cancelling_level_selection_returns_to_its_session_context() {
    let mut state = MenuState::default();
    state.open_level_selection();
    assert!(state.cancel_level_selection());
    assert_eq!(state.screen(), Screen::Start);

    state.select_area("grass-field");
    state.pause();
    state.open_level_selection();
    assert!(state.cancel_level_selection());
    assert_eq!(state.screen(), Screen::Pause);
}

#[test]
fn escape_style_pause_and_resume_only_apply_to_live_gameplay() {
    let mut state = MenuState::default();
    assert!(!state.pause());
    state.select_area("grass-field");
    assert!(state.pause());
    assert_eq!(state.screen(), Screen::Pause);
    assert!(!state.pause());
    assert!(state.resume());
    assert_eq!(state.screen(), Screen::Gameplay);
}

#[test]
fn settings_return_to_the_screen_that_opened_them() {
    let mut state = MenuState::default();
    assert!(state.open_settings());
    assert!(state.close_settings());
    assert_eq!(state.screen(), Screen::Start);

    state.select_area("grass-field");
    state.pause();
    assert!(state.open_settings());
    assert!(state.close_settings());
    assert_eq!(state.screen(), Screen::Pause);
}

#[test]
fn returning_home_stops_only_an_active_session() {
    let mut state = MenuState::default();
    assert_eq!(state.return_to_start(), None);
    state.select_area("grass-field");
    assert_eq!(state.return_to_start(), Some(SessionRequest::Stop));
    assert_eq!(state.screen(), Screen::Start);
    assert_eq!(state.active_area(), None);
}

#[test]
fn defeat_opens_game_over_until_returning_home_stops_the_session() {
    let mut state = MenuState::default();
    assert!(!state.show_game_over());

    state.select_area("ruins");
    assert!(state.show_game_over());
    assert_eq!(state.screen(), Screen::GameOver);
    assert_eq!(state.active_area(), Some("ruins"));
    assert!(!state.show_game_over());
    assert_eq!(state.return_to_start(), Some(SessionRequest::Stop));
    assert_eq!(state.screen(), Screen::Start);
    assert_eq!(state.active_area(), None);
}
