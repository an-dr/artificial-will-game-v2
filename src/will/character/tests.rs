use super::*;

#[test]
fn the_shipped_sheet_parses_with_feet_at_the_frame_bottom_centre() {
    let sheet = sheet();
    assert_eq!(sheet.image, "tv_robot_sheet.png");
    assert_eq!(sheet.frame_size, [96, 96]);
    assert_eq!(sheet.origin_feet, Some([48, 78]));
}

#[test]
fn will_is_pushable_out_of_fixed_level_obstacles() {
    let op = spawn_op(&PlayerState::default(), (464.0, 400.0));
    assert!(matches!(
        op,
        EntityOp::Spawn {
            entity_id: WILL_ENTITY_ID,
            x,
            y,
            body_kind: BodyKind::Frictionless,
            ..
        } if (x, y) == (464.0, 400.0)
    ));
}

#[test]
fn every_state_animation_plays_from_one_row_of_the_sheet() {
    use crate::will::player_state::ATTACK_DURATION_SECONDS;
    let sheet = SpriteSheet::parse(SHEET_JSON).unwrap();
    for name in ANIMATIONS {
        let source = sheet.source(name, Some(FEET_TARGET)).unwrap();
        assert!(source.is_some(), "`{name}` is one row of frames");
    }
    let attack = sheet.animation("attack_down").unwrap();
    let frames = sheet.rects("attack_down").unwrap().len() as u32;
    assert!((attack.duration(frames) - ATTACK_DURATION_SECONDS).abs() < 1e-6);
}

#[test]
fn will_is_drawn_at_the_sheet_frame_size_with_the_feet_on_the_collider() {
    let presentation = presentation(&PlayerState::default());
    assert_eq!(presentation.sprite.sprite_id, SHEET_SPRITE_ID);
    assert_eq!((presentation.draw_w, presentation.draw_h), (96, 96));
    assert!(presentation.looping);
    let EntityOp::SetSpriteSource {
        pivot_x, pivot_y, ..
    } = source_op(&PlayerState::default())
    else {
        panic!("a source op");
    };
    // Feet at (48, 78) of the frame land 28 px (the collider's half
    // height) below the entity's centre: the pivot is 28 px above them.
    assert_eq!((pivot_x, pivot_y), (48.0, 50.0));
}
