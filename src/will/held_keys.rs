use crate::controls;

const MOVE_SPEED: f32 = 160.0;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HeldKeys {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl HeldKeys {
    /// Records a movement action starting or stopping; others are ignored.
    pub fn set(&mut self, action: &str, is_down: bool) {
        match action {
            controls::UP => self.up = is_down,
            controls::DOWN => self.down = is_down,
            controls::LEFT => self.left = is_down,
            controls::RIGHT => self.right = is_down,
            _ => {}
        }
    }

    pub fn velocity(&self) -> (f32, f32) {
        let x = (self.right as i32 - self.left as i32) as f32 * MOVE_SPEED;
        let y = (self.down as i32 - self.up as i32) as f32 * MOVE_SPEED;
        (x, y)
    }
}

#[cfg(test)]
mod tests;
