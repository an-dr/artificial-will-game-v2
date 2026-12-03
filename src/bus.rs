//! What the game's native modules share to talk on the bus.

use bones_kernel::bus::{Bus, Envelope, ModuleContext};
use bones_kernel::messages::{EncodeMessage, Message};

/// Publishes typed messages under one module's name.
#[derive(Clone)]
pub struct Publisher {
    name: &'static str,
    bus: Option<Bus>,
}

impl Publisher {
    pub fn new(name: &'static str) -> Self {
        Self { name, bus: None }
    }

    /// Takes the bus from the module context; call in `Module::init`.
    pub fn connect(&mut self, ctx: &ModuleContext) -> Result<(), String> {
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        Ok(())
    }

    pub fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: M::TOPIC.to_string(),
                sender: self.name.to_string(),
                correlation: None,
                payload: message.encode(),
            });
        }
    }
}
