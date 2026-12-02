//! Will's HUD: a game-ui screen bound to the player's stats.

use game_messages::PlayerStats;

use crate::combat_state::EXPERIENCE_PER_LEVEL;

/// The screen name Will shows the HUD under.
pub const SCREEN: &str = "hud";

/// The HUD document.
pub const DOCUMENT: &str = include_str!("../screens/hud.json");

/// Every value the HUD binds to, by binding name.
pub fn values(stats: PlayerStats) -> [(&'static str, f32); 6] {
    let level_floor = stats
        .level
        .saturating_sub(1)
        .saturating_mul(EXPERIENCE_PER_LEVEL);
    let experience_in_level = stats
        .experience
        .saturating_sub(level_floor)
        .min(EXPERIENCE_PER_LEVEL);
    [
        ("player.lives", stats.lives as f32),
        ("player.level", stats.level as f32),
        ("player.xp", stats.experience as f32),
        ("player.xp_in_level", experience_in_level as f32),
        ("player.xp_per_level", EXPERIENCE_PER_LEVEL as f32),
        ("player.coins", stats.coins as f32),
    ]
}

#[cfg(test)]
mod tests;
