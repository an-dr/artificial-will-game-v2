//! A short directed dash used by a Ruins slime.

use bones_kernel::gameplay::{Behaviour, BehaviourCtx, VelocityProposal};

#[derive(Default)]
pub struct Dash {
    speed: f32,
    range: f32,
    duration: f32,
    cooldown: f32,
    remaining: f32,
    wait: f32,
    direction: (f32, f32),
}

impl Behaviour for Dash {
    fn configure(&mut self, value: &serde_json::Value) -> Result<(), String> {
        let number = |name| -> Result<f32, String> {
            let result = value
                .get(name)
                .and_then(|v| v.as_f64())
                .ok_or_else(|| format!("dash requires {name}"))? as f32;
            if !result.is_finite() || result <= 0.0 {
                return Err(format!("dash {name} must be positive"));
            }
            Ok(result)
        };
        self.speed = number("speed")?;
        self.range = number("range")?;
        self.duration = number("duration")?;
        self.cooldown = number("cooldown")?;
        Ok(())
    }

    fn tick(&mut self, _: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        self.wait = (self.wait - dt.max(0.0)).max(0.0);
        if self.remaining <= 0.0 && self.wait <= 0.0 {
            if let (Some((x, y)), Some((_, (tx, ty)))) = (ctx.position, ctx.target) {
                let (dx, dy) = (tx - x, ty - y);
                let distance = dx.hypot(dy);
                if distance > 75.0 && distance < self.range {
                    self.direction = (dx / distance, dy / distance);
                    self.remaining = self.duration;
                    self.wait = self.cooldown + self.duration;
                }
            }
        }
        if self.remaining > 0.0 {
            ctx.propose_velocity(VelocityProposal {
                priority: 10,
                vx: self.direction.0 * self.speed,
                vy: self.direction.1 * self.speed,
            });
            self.remaining = (self.remaining - dt.max(0.0)).max(0.0);
        }
    }
}
