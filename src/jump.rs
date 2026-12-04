//! Top-down jump timing; the animation itself carries the vertical rise.

use bones_kernel::gameplay::{Behaviour, BehaviourCtx};
use bones_kernel::messages::game::Event;

#[derive(Default)]
pub struct Jump {
    duration: f32,
    elapsed: Option<f32>,
    original_filter: Option<serde_json::Value>,
    airborne: bool,
}

impl Behaviour for Jump {
    fn configure(&mut self, value: &serde_json::Value) -> Result<(), String> {
        self.duration = value
            .get("duration")
            .and_then(|v| v.as_f64())
            .ok_or("jump requires duration")? as f32;
        if !self.duration.is_finite() || self.duration <= 0.0 {
            return Err("jump duration must be positive".into());
        }
        Ok(())
    }

    fn on_event(&mut self, entity: u32, event: &Event<'_>, ctx: &mut BehaviourCtx<'_>) {
        if event.entity == entity && event.name == "will.jump.request" && self.elapsed.is_none() {
            self.original_filter = ctx.components.and_then(|service| {
                service
                    .read()
                    .ok()
                    .and_then(|store| store.get(entity, "collision").cloned())
            });
            self.airborne = false;
            self.elapsed = Some(0.0);
            ctx.emit("will.jump.started", entity, serde_json::json!({}));
        } else if event.entity == entity
            && event.name == "will.jump.cancel"
            && self.elapsed.take().is_some()
        {
            self.restore_filter(ctx);
            ctx.emit("will.jump.ended", entity, serde_json::json!({}));
        }
    }

    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        let Some(elapsed) = self.elapsed else { return };
        let elapsed = elapsed + dt.max(0.0);
        let airborne = elapsed >= self.duration / 6.0 && elapsed < self.duration * 5.0 / 6.0;
        if airborne && !self.airborne {
            let original = self
                .original_filter
                .clone()
                .unwrap_or_else(|| serde_json::json!({"layer": 1, "mask": u32::MAX}));
            let layer = original.get("layer").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
            let mask = original
                .get("mask")
                .and_then(|v| v.as_u64())
                .unwrap_or(u32::MAX as u64) as u32;
            ctx.set_component(
                "collision",
                &serde_json::json!({"layer": layer, "mask": mask & !2_u32}),
            );
            self.airborne = true;
        } else if !airborne && self.airborne {
            self.restore_filter(ctx);
        }
        if elapsed >= self.duration {
            self.elapsed = None;
            ctx.emit("will.jump.ended", entity, serde_json::json!({}));
        } else {
            self.elapsed = Some(elapsed);
            let height = (std::f32::consts::PI * elapsed / self.duration).sin();
            ctx.emit(
                "will.jump.height",
                entity,
                serde_json::json!({"height": height}),
            );
        }
    }
}

impl Jump {
    fn restore_filter(&mut self, ctx: &mut BehaviourCtx<'_>) {
        if self.airborne {
            let filter = self
                .original_filter
                .clone()
                .unwrap_or_else(|| serde_json::json!({"layer": 1, "mask": u32::MAX}));
            ctx.set_component("collision", &filter);
            self.airborne = false;
        }
    }
}
