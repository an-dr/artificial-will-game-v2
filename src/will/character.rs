use bones_kernel::area::sheet::SpriteSheet;
use bones_kernel::messages::game_core::{
    BodyKind, EntityOp, EntityOpMessage, PhysicsWorlds, Shape, SpritePresentation,
};
use bones_kernel::messages::gfx::LoadSprite;

use crate::bus::Publisher;
use crate::messages::WILL_ENTITY_ID;
use crate::will::player_state::PlayerState;

const SHEET_JSON: &str = include_str!("../../assets/william/tv_robot_sheet.json");
const SHEET_PNG: &[u8] = include_bytes!("../../assets/william/tv_robot_sheet.png");

/// Every animation Will plays; each is one row of the sheet.
#[cfg(test)]
const ANIMATIONS: [&str; 16] = [
    "idle_down",
    "idle_up",
    "idle_left",
    "idle_right",
    "walk_down",
    "walk_up",
    "walk_left",
    "walk_right",
    "attack_down",
    "attack_up",
    "attack_left",
    "attack_right",
    "hurt_down",
    "hurt_up",
    "hurt_left",
    "hurt_right",
];
/// The whole sheet is one sprite; each animation plays from its own row.
const SHEET_SPRITE_ID: u32 = 50;
/// The sheet's own 96 px frame, so pixels stay crisp; the robot is 64 px tall.
const DRAW_SIZE: u32 = 96;
const COLLIDER_HALF_W: f32 = 20.0;
const COLLIDER_HALF_H: f32 = 28.0;
/// The frame point the sheet's feet would be moved to for a centred sprite
/// to stand on the collider's bottom edge; the sprite's pivot puts them
/// there without moving pixels.
const FEET_TARGET: (i32, i32) = (48, 48 + COLLIDER_HALF_H as i32 * 96 / DRAW_SIZE as i32);

/// Parsed once: every animation change reads it.
fn sheet() -> &'static SpriteSheet {
    static SHEET: std::sync::OnceLock<SpriteSheet> = std::sync::OnceLock::new();
    SHEET.get_or_init(|| SpriteSheet::parse(SHEET_JSON).expect("William's sprite sheet parses"))
}

/// Loads the sheet; once per run is enough.
pub fn load_sprites(bus: &Publisher) {
    bus.publish(&LoadSprite {
        id: SHEET_SPRITE_ID,
        png_bytes: SHEET_PNG,
    });
}

fn presentation(state: &PlayerState) -> SpritePresentation {
    let animation = state.animation();
    sheet()
        .presentation(animation, SHEET_SPRITE_ID, [DRAW_SIZE, DRAW_SIZE])
        .unwrap_or_else(|error| panic!("William `{animation}`: {error}"))
}

/// Where the current animation plays in the sheet, with the feet as pivot.
fn source_op(state: &PlayerState) -> EntityOp {
    let animation = state.animation();
    let source = sheet()
        .source(animation, Some(FEET_TARGET))
        .unwrap_or_else(|error| panic!("William `{animation}`: {error}"))
        .unwrap_or_else(|| panic!("William `{animation}` is not one row of frames"));
    EntityOp::SetSpriteSource {
        entity_id: WILL_ENTITY_ID,
        source_x: source.x,
        source_y: source.y,
        pivot_x: source.pivot.0,
        pivot_y: source.pivot.1,
    }
}

fn spawn_op(state: &PlayerState, (x, y): (f32, f32)) -> EntityOp {
    let presentation = presentation(state);
    EntityOp::Spawn {
        entity_id: WILL_ENTITY_ID,
        x,
        y,
        sprite: Some(presentation.sprite),
        square_color: (0, 0, 0, 0),
        shape: Shape::Rect,
        collider_half_w: COLLIDER_HALF_W,
        collider_half_h: COLLIDER_HALF_H,
        body_kind: BodyKind::Frictionless,
        worlds: PhysicsWorlds::RETRO,
    }
}

/// Puts Will's body into the world at `at`, replacing any earlier body.
pub fn spawn(bus: &Publisher, state: &PlayerState, at: (f32, f32)) {
    bus.publish(&EntityOpMessage(EntityOp::Despawn {
        entity_id: WILL_ENTITY_ID,
    }));
    bus.publish(&EntityOpMessage(spawn_op(state, at)));
    publish_presentation(bus, state);
}

pub fn publish_presentation(bus: &Publisher, state: &PlayerState) {
    bus.publish(&EntityOpMessage(EntityOp::SetSprite {
        entity_id: WILL_ENTITY_ID,
        presentation: presentation(state),
    }));
    bus.publish(&EntityOpMessage(source_op(state)));
}

#[cfg(test)]
mod tests;
