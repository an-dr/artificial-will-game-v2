//! Will's HUD: a `bones-module-game-ui` document bound to the player's stats.

use game_messages::PlayerStats;
use bones_module_game_ui::{parse_document, Document, Ui};

use crate::combat_state::EXPERIENCE_PER_LEVEL;

const HUD: &str = include_str!("../screens/hud.json");

/// The HUD document.
pub fn document() -> Document {
    parse_document(HUD).expect("screens/hud.json is a valid document")
}

/// Sets every value the HUD binds to.
pub fn set_stats(ui: &mut Ui, stats: PlayerStats) {
    let level_floor = stats
        .level
        .saturating_sub(1)
        .saturating_mul(EXPERIENCE_PER_LEVEL);
    let experience_in_level = stats
        .experience
        .saturating_sub(level_floor)
        .min(EXPERIENCE_PER_LEVEL);
    ui.set("player.lives", stats.lives);
    ui.set("player.level", stats.level);
    ui.set("player.xp", stats.experience);
    ui.set("player.xp_in_level", experience_in_level);
    ui.set("player.xp_per_level", EXPERIENCE_PER_LEVEL);
    ui.set("player.coins", stats.coins);
}

#[cfg(test)]
mod tests;
