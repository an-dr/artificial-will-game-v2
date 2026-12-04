//! White screen flash shown briefly when Will takes damage.

use bones_kernel::effects::{DrawList, Effect};
use bones_kernel::messages::gfx::DrawRect;

#[derive(Default)]
pub struct Flash {
    remaining: f32,
    duration: f32,
}

impl Effect for Flash {
    fn start(&mut self, params: &serde_json::Value) -> Result<(), String> {
        let duration = params
            .get("duration")
            .and_then(|v| v.as_f64())
            .ok_or("flash requires a duration")? as f32;
        if !duration.is_finite() || duration <= 0.0 {
            return Err("flash duration must be positive".into());
        }
        self.duration = duration;
        self.remaining = duration;
        Ok(())
    }

    fn tick(&mut self, dt: f32) -> bool {
        self.remaining = (self.remaining - dt.max(0.0)).max(0.0);
        self.remaining > 0.0
    }

    fn draw(&self, out: &mut DrawList) {
        let alpha = (100.0 * self.remaining / self.duration) as u8;
        out.rectangles.push(DrawRect {
            x: 0,
            y: 0,
            w: 1 << 16,
            h: 1 << 16,
            filled: true,
            color: (255, 255, 255, alpha),
            layer: 200,
            screen_space: true,
        });
    }
}
