use bones_kernel::messages::gameplay::{Attack, Direction};

pub const STARTING_LIVES: u8 = 3;
pub const EXPERIENCE_PER_LEVEL: u32 = 3;
pub const DAMAGE_INVULNERABILITY_SECONDS: f32 = 0.8;
pub const ATTACK_REACH: f32 = 56.0;
pub const ATTACK_HALF_WIDTH: f32 = 24.0;
pub const ATTACK_DAMAGE: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageOutcome {
    Ignored,
    Applied,
    Defeated,
}

/// What the HUD shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub lives: u8,
    pub experience: u32,
    pub level: u32,
    pub coins: u32,
}

/// What carries across sessions: experience, and so the level, and coins.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress {
    pub experience: u32,
    pub coins: u32,
}

impl Progress {
    /// A strict record: a version byte, then both counts little-endian.
    const VERSION: u8 = 1;

    /// Version 1, which [`super::save_record::SaveRecord`] still reads.
    #[cfg(test)]
    pub fn encode(self) -> Vec<u8> {
        let mut bytes = vec![Self::VERSION];
        bytes.extend(self.experience.to_le_bytes());
        bytes.extend(self.coins.to_le_bytes());
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let [Self::VERSION, rest @ ..] = bytes else {
            return None;
        };
        let rest: &[u8; 8] = rest.try_into().ok()?;
        let (experience, coins) = rest.split_at(4);
        Some(Self {
            experience: u32::from_le_bytes(experience.try_into().ok()?),
            coins: u32::from_le_bytes(coins.try_into().ok()?),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CombatState {
    position_x: f32,
    position_y: f32,
    lives: u8,
    progress: Progress,
    invulnerability_remaining: f32,
    next_attack_sequence: u32,
    defeated: bool,
}

impl Default for CombatState {
    fn default() -> Self {
        Self {
            position_x: 0.0,
            position_y: 0.0,
            lives: STARTING_LIVES,
            progress: Progress::default(),
            invulnerability_remaining: 0.0,
            next_attack_sequence: 1,
            defeated: false,
        }
    }
}

impl CombatState {
    pub fn position(&self) -> (f32, f32) {
        (self.position_x, self.position_y)
    }

    /// A new session: full lives, nothing pending; progression stays.
    pub fn new_session(&mut self) {
        *self = Self {
            progress: self.progress,
            next_attack_sequence: self.next_attack_sequence,
            ..Self::default()
        };
    }

    pub fn progress(&self) -> Progress {
        self.progress
    }

    pub fn restore(&mut self, progress: Progress) {
        self.progress = progress;
    }

    pub fn tick(&mut self, dt: f32) {
        self.invulnerability_remaining = (self.invulnerability_remaining - dt.max(0.0)).max(0.0);
    }

    pub fn update_position(&mut self, x: f32, y: f32) {
        if x.is_finite() && y.is_finite() {
            self.position_x = x;
            self.position_y = y;
        }
    }

    /// A swing from the latest position game-core reported.
    pub fn attack(&mut self, direction: Direction) -> Attack {
        let attack = Attack {
            sequence: self.next_attack_sequence,
            x: self.position_x,
            y: self.position_y,
            direction,
            reach: ATTACK_REACH,
            half_width: ATTACK_HALF_WIDTH,
            damage: ATTACK_DAMAGE,
        };
        self.next_attack_sequence = self.next_attack_sequence.wrapping_add(1);
        attack
    }

    pub fn damage(&mut self, amount: u8) -> DamageOutcome {
        if amount == 0 || self.defeated || self.invulnerability_remaining > 0.0 {
            return DamageOutcome::Ignored;
        }

        self.lives = self.lives.saturating_sub(amount);
        if self.lives == 0 {
            self.defeated = true;
            DamageOutcome::Defeated
        } else {
            self.invulnerability_remaining = DAMAGE_INVULNERABILITY_SECONDS;
            DamageOutcome::Applied
        }
    }

    /// Adds a reward of a kind Will keeps (`experience`, `coins`); returns
    /// whether anything changed.
    pub fn grant(&mut self, kind: &str, amount: u32) -> bool {
        if self.defeated || amount == 0 {
            return false;
        }
        let count = match kind {
            "experience" => &mut self.progress.experience,
            "coins" => &mut self.progress.coins,
            _ => return false,
        };
        let before = *count;
        *count = count.saturating_add(amount);
        *count != before
    }

    pub fn stats(&self) -> Stats {
        Stats {
            lives: self.lives,
            experience: self.progress.experience,
            level: 1 + self.progress.experience / EXPERIENCE_PER_LEVEL,
            coins: self.progress.coins,
        }
    }
}

#[cfg(test)]
mod tests;
