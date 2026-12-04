//! Will's optional movement multiplier.

use bones_kernel::gameplay::{Behaviour, BehaviourCtx, VelocityProposal};

#[derive(Default)]
pub struct Run {
    multiplier: f32,
}

impl Behaviour for Run {
    fn configure(&mut self, value: &serde_json::Value) -> Result<(), String> {
        self.multiplier = value
            .get("multiplier")
            .and_then(|v| v.as_f64())
            .ok_or("run requires multiplier")? as f32;
        if !self.multiplier.is_finite() || self.multiplier < 1.0 {
            return Err("run multiplier must be at least one".into());
        }
        Ok(())
    }

    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, _: f32) {
        let Some(service) = ctx.components else {
            return;
        };
        let store = service.read().expect("component store lock poisoned");
        let Some(input) = store.get(entity, "run_input") else {
            return;
        };
        if input.get("active").and_then(|v| v.as_bool()) != Some(true) {
            return;
        }
        let Some(vx) = input.get("vx").and_then(|v| v.as_f64()) else {
            return;
        };
        let Some(vy) = input.get("vy").and_then(|v| v.as_f64()) else {
            return;
        };
        ctx.propose_velocity(VelocityProposal {
            priority: 10,
            vx: vx as f32 * self.multiplier,
            vy: vy as f32 * self.multiplier,
        });
    }
}
