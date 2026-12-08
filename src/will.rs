//! Will: the player character as a native module. Will's rules, stats, and
//! progression live here across areas; its body is spawned into each area
//! the area module loads, at the area's spawn point.

mod character;
mod combat_state;
mod damage_reaction;
mod held_keys;
mod hud;
mod player_mode;
mod player_state;
mod save_record;

use std::collections::BTreeMap;

use bones_kernel::bus::{Envelope, Handler, Module, ModuleContext, Registry};
use bones_kernel::messages::actions::{Pressed, Released};
use bones_kernel::messages::area::{Interact, Loaded, Reward, Unloaded};
use bones_kernel::messages::effects::{Fade, Particles, Play};
use bones_kernel::messages::game::Event as GameEvent;
use bones_kernel::messages::game_core::{EntityOp, EntityOpMessage, EntityTransform};
use bones_kernel::messages::game_ui::{Hide, Set, Show, Value};
use bones_kernel::messages::gameplay::{Damage, Defeated, Target};
use bones_kernel::messages::gfx::{ClearDrawBatch, DrawCircle};
use bones_kernel::messages::persistence::{Save, ENDPOINT as PERSISTENCE};
use bones_kernel::messages::{DecodeMessage, Message};
use bones_kernel::read_tick_dt;

use crate::bus::Publisher;
use crate::controls;
use crate::messages::{
    ContinueSaved, PauseChanged, PlayerDefeated, ProgressReset, SavedPlace, SessionReset,
    WILL_ENTITY_ID,
};
use combat_state::{CombatState, DamageOutcome, Progress, Stats};
use damage_reaction::DamageReaction;
use held_keys::HeldKeys;
use player_state::PlayerState;
use save_record::{Place, SaveRecord};

/// Will's name on the bus, and the owner of its save file and HUD.
pub const NAME: &str = "will";

/// How far Will reaches when interacting (`E`).
const INTERACT_REACH: f32 = 72.0;

pub struct Will {
    bus: Publisher,
    registry: Option<Registry>,
    held: HeldKeys,
    running: bool,
    last_run_input: Option<(bool, f32, f32)>,
    jump_height: f32,
    /// Whether collider outlines are drawn.
    debug: bool,
    /// The loaded area's name.
    area: Option<String>,
    /// Where Will was saved, for Continue.
    place: Option<Place>,
    /// The next load puts Will at `place`.
    resume: bool,
    player: PlayerState,
    combat: CombatState,
    reaction: DamageReaction,
    paused: bool,
    /// Whether Will's body is in an area.
    in_world: bool,
    sprites_loaded: bool,
    progress_loaded: bool,
    /// The stats the HUD last showed; `None` while the HUD is hidden.
    hud_shown: Option<Stats>,
}

impl Will {
    pub fn new() -> Self {
        Self {
            bus: Publisher::new(NAME),
            registry: None,
            held: HeldKeys::default(),
            running: false,
            last_run_input: None,
            jump_height: 0.0,
            debug: false,
            area: None,
            place: None,
            resume: false,
            player: PlayerState::default(),
            combat: CombatState::default(),
            reaction: DamageReaction::default(),
            paused: false,
            in_world: false,
            sprites_loaded: false,
            progress_loaded: false,
            hud_shown: None,
        }
    }

    fn op(&self, op: EntityOp) {
        self.bus.publish(&EntityOpMessage(op));
    }

    /// Reads the saved progression once, on the first tick, when every
    /// module is registered.
    fn load_progress(&mut self) {
        if std::mem::replace(&mut self.progress_loaded, true) {
            return;
        }
        let saved = self
            .registry
            .as_ref()
            .and_then(|registry| registry.call(NAME, PERSISTENCE, &[]).ok())
            .and_then(|bytes| SaveRecord::decode(&bytes));
        if let Some(record) = saved {
            self.combat.restore(record.progress);
            self.place = record.place;
        }
        self.announce_place();
    }

    fn save_progress(&self) {
        let record = SaveRecord {
            progress: self.combat.progress(),
            place: self.place.clone(),
        };
        self.bus.publish(&Save {
            bytes: &record.encode(),
        });
        self.announce_place();
    }

    fn announce_place(&self) {
        self.bus.publish(&SavedPlace {
            area: self.place.as_ref().map_or("", |place| place.area.as_str()),
        });
    }

    /// Remembers where Will stands, for Continue, and saves.
    fn save_place(&mut self) {
        if let (true, Some(area)) = (self.in_world, &self.area) {
            let (x, y) = self.combat.position();
            self.place = Some(Place {
                area: area.clone(),
                x,
                y,
            });
            self.save_progress();
        }
    }

    /// Plays the current area's sound of this name; an area without it stays silent.
    fn sound(&self, name: &str) {
        let data = format!("{{\"sound\":\"{name}\"}}");
        self.bus.publish(&GameEvent {
            name: "sound.play",
            entity: WILL_ENTITY_ID,
            data: &data,
        });
    }

    fn grant(&mut self, kind: &str, amount: u32) {
        if self.in_world {
            self.sound("coin");
        }
        if self.combat.grant(kind, amount) {
            self.save_progress();
        }
    }

    /// Shows the HUD while Will is in an area, sending only changed values.
    fn sync_hud(&mut self) {
        if !self.in_world {
            if self.hud_shown.take().is_some() {
                self.bus.publish(&Hide {
                    screen: hud::SCREEN,
                });
            }
            return;
        }
        let stats = self.combat.stats();
        let previous = self.hud_shown.replace(stats);
        if previous == Some(stats) {
            return;
        }
        let before = previous.map(hud::values);
        for (index, (name, value)) in hud::values(stats).into_iter().enumerate() {
            if before.is_some_and(|b| b[index].1 == value) {
                continue;
            }
            self.bus.publish(&Set {
                screen: hud::SCREEN,
                name,
                value: Value::Number(value),
            });
        }
        if previous.is_none() {
            self.bus.publish(&Show {
                screen: hud::SCREEN,
                document: hud::DOCUMENT,
            });
        }
    }

    fn enter_area(&mut self, at: (f32, f32)) {
        if !std::mem::replace(&mut self.sprites_loaded, true) {
            character::load_sprites(&self.bus);
        }
        self.held = HeldKeys::default();
        self.running = false;
        self.last_run_input = None;
        self.jump_height = 0.0;
        self.player = PlayerState::default();
        self.reaction = DamageReaction::default();
        self.combat.update_position(at.0, at.1);
        character::spawn(&self.bus, &self.player, at);
        self.op(EntityOp::SetComponent {
            entity_id: WILL_ENTITY_ID,
            name: "run".into(),
            json: "{\"multiplier\":1.5}".into(),
        });
        self.op(EntityOp::SetComponent {
            entity_id: WILL_ENTITY_ID,
            name: "jump".into(),
            json: "{\"duration\":0.5}".into(),
        });
        // Each area opens out of black.
        for (a, duration) in [(255, 0.0), (0, 0.5)] {
            self.bus.publish(&Fade {
                r: 0,
                g: 0,
                b: 0,
                a,
                duration,
            });
        }
        self.bus.publish(&Target {
            entity_id: WILL_ENTITY_ID,
        });
        self.in_world = true;
    }

    fn leave_area(&mut self) {
        self.save_place();
        self.bus.publish(&ClearDrawBatch);
        self.area = None;
        if std::mem::replace(&mut self.in_world, false) {
            self.op(EntityOp::Despawn {
                entity_id: WILL_ENTITY_ID,
            });
        }
    }

    fn controls_active(&self) -> bool {
        self.in_world && !self.paused && !self.reaction.active()
    }

    fn pressed(&mut self, action: &str) {
        if action == controls::DEBUG {
            self.debug = !self.debug;
            self.op(EntityOp::SetDebugHitboxes {
                enabled: self.debug,
            });
            return;
        }
        if !self.controls_active() {
            return;
        }
        match action {
            controls::RUN => self.running = true,
            controls::JUMP if self.player.can_jump() => self.bus.publish(&GameEvent {
                name: "will.jump.request",
                entity: WILL_ENTITY_ID,
                data: "{}",
            }),
            controls::ATTACK => {
                if self.player.press_attack() {
                    self.sound("swing");
                    let direction = self.player.attack_direction();
                    character::publish_presentation(&self.bus, &self.player);
                    let attack = self.combat.attack(direction);
                    self.bus.publish(&attack);
                }
            }
            controls::INTERACT => {
                self.sound("talk");
                let (x, y) = self.combat.position();
                self.bus.publish(&Interact {
                    x,
                    y,
                    reach: INTERACT_REACH,
                });
            }
            _ => self.held.set(action, true),
        }
        let (vx, vy) = self.held.velocity();
        self.update_run_input(vx, vy, false);
    }

    fn released(&mut self, action: &str) {
        if !self.controls_active() {
            return;
        }
        match action {
            controls::RUN => self.running = false,
            controls::ATTACK => self.player.release_attack(),
            _ => self.held.set(action, false),
        }
        let (vx, vy) = self.held.velocity();
        self.update_run_input(vx, vy, false);
    }

    fn damaged(&mut self, damage: Damage) {
        let outcome = self.combat.damage(damage.amount);
        if outcome == DamageOutcome::Ignored {
            return;
        }
        self.sound("hurt");
        self.held = HeldKeys::default();
        self.running = false;
        if self.player.jumping() {
            self.bus.publish(&GameEvent {
                name: "will.jump.cancel",
                entity: WILL_ENTITY_ID,
                data: "{}",
            });
            self.bus.publish(&ClearDrawBatch);
        }
        let facing = self.player.attack_direction();
        self.player.start_damage();
        let source = (damage.source_x.is_finite() && damage.source_y.is_finite())
            .then_some((damage.source_x, damage.source_y));
        self.reaction.start(self.combat.position(), source, facing);
        self.bus.publish(&Play {
            name: "flash",
            id: 1,
            params: "{\"duration\":0.12}",
        });
        character::publish_presentation(&self.bus, &self.player);
        self.op(EntityOp::SetSpriteTint {
            entity_id: WILL_ENTITY_ID,
            tint: self.reaction.tint(),
        });
        self.op(EntityOp::ShakeCamera {
            amplitude: 5.0,
            duration: 0.25,
        });
        let (x, y) = self.combat.position();
        self.bus.publish(&burst(x, y, (255, 120, 90)));
        if outcome == DamageOutcome::Defeated {
            self.bus.publish(&PlayerDefeated);
        }
    }

    fn tick(&mut self, dt: f32) {
        self.load_progress();
        if self.in_world && !self.paused {
            self.step(dt);
        }
        self.sync_hud();
    }

    fn step(&mut self, dt: f32) {
        let reacting = self.reaction.active();
        let (vx, vy) = if reacting {
            self.reaction.velocity_for_tick(dt)
        } else {
            self.held.velocity()
        };
        self.update_run_input(vx, vy, reacting);
        self.op(EntityOp::SetVelocity {
            entity_id: WILL_ENTITY_ID,
            vx,
            vy,
        });
        let presentation_changed = if reacting {
            let previous = self.reaction.tint();
            let recovered = self.reaction.tick(dt);
            let tint = self.reaction.tint();
            if tint != previous {
                self.op(EntityOp::SetSpriteTint {
                    entity_id: WILL_ENTITY_ID,
                    tint,
                });
            }
            recovered && self.player.recover_from_damage()
        } else {
            self.player.tick(dt, vx, vy)
        };
        if presentation_changed {
            character::publish_presentation(&self.bus, &self.player);
        }
        self.combat.tick(dt);
        if self.player.jumping() {
            let (x, y) = self.combat.position();
            self.bus.publish(&DrawCircle {
                x: x.round() as i32,
                y: (y + 22.0).round() as i32,
                radius: (18.0 - 6.0 * self.jump_height).round() as u32,
                filled: true,
                color: (0, 0, 0, (110.0 - 50.0 * self.jump_height) as u8),
                layer: 0,
            });
        }
    }

    fn update_run_input(&mut self, vx: f32, vy: f32, reacting: bool) {
        let current = (self.running && !reacting, vx, vy);
        if self.last_run_input == Some(current) {
            return;
        }
        self.last_run_input = Some(current);
        self.op(EntityOp::SetComponent {
            entity_id: WILL_ENTITY_ID,
            name: "run_input".into(),
            json: serde_json::json!({"active": current.0, "vx": vx, "vy": vy}).to_string(),
        });
    }
}

impl Module for Will {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus.connect(ctx)?;
        self.registry = ctx.get_service::<Registry>().cloned();
        for topic in [
            Pressed::TOPIC,
            Released::TOPIC,
            PauseChanged::TOPIC,
            SessionReset::TOPIC,
            ProgressReset::TOPIC,
            EntityTransform::TOPIC,
            GameEvent::TOPIC,
            Damage::TOPIC,
            Defeated::TOPIC,
            Reward::TOPIC,
            Loaded::TOPIC,
            Unloaded::TOPIC,
            ContinueSaved::TOPIC,
            "core/tick",
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

/// A small burst of sparks of one colour, for hits and defeats.
fn burst(x: f32, y: f32, (r, g, b): (u8, u8, u8)) -> Particles {
    Particles {
        x,
        y,
        count: 14,
        speed: 90.0,
        life: 0.45,
        size: 4.0,
        r,
        g,
        b,
        a: 255,
    }
}

/// The counts in `gameplay/defeated`'s rewards object.
fn rewards(json: &str) -> BTreeMap<String, u32> {
    serde_json::from_str(json).unwrap_or_default()
}

impl Handler for Will {
    fn handle(&mut self, envelope: &Envelope) {
        if let Some(dt) = read_tick_dt(envelope) {
            self.tick(dt);
            return;
        }
        let payload = envelope.payload.as_slice();
        let sender = envelope.sender.as_str();
        match envelope.topic.as_str() {
            GameEvent::TOPIC if sender == "gameplay" => {
                if let Ok(event) = GameEvent::decode(payload) {
                    if event.entity == WILL_ENTITY_ID {
                        match event.name {
                            "will.jump.started" if self.player.start_jump() => {
                                self.sound("jump");
                                character::publish_presentation(&self.bus, &self.player)
                            }
                            "will.jump.height" => {
                                if let Ok(data) =
                                    serde_json::from_str::<serde_json::Value>(event.data)
                                {
                                    self.jump_height = data
                                        .get("height")
                                        .and_then(|v| v.as_f64())
                                        .unwrap_or(0.0)
                                        .clamp(0.0, 1.0)
                                        as f32;
                                }
                            }
                            "will.jump.ended" => {
                                self.jump_height = 0.0;
                                self.bus.publish(&ClearDrawBatch);
                                if self.player.finish_jump() {
                                    character::publish_presentation(&self.bus, &self.player);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            Pressed::TOPIC if sender == "actions" => {
                if let Ok(pressed) = Pressed::decode(payload) {
                    self.pressed(pressed.action);
                }
            }
            Released::TOPIC if sender == "actions" => {
                if let Ok(released) = Released::decode(payload) {
                    self.released(released.action);
                }
            }
            PauseChanged::TOPIC if sender == crate::session::NAME => {
                if let Ok(pause) = PauseChanged::decode(payload) {
                    self.paused = pause.paused;
                    if pause.paused {
                        self.save_place();
                        self.held = HeldKeys::default();
                        self.running = false;
                        if self.in_world {
                            self.update_run_input(0.0, 0.0, false);
                        }
                    }
                }
            }
            SessionReset::TOPIC if sender == crate::session::NAME => {
                self.combat.new_session();
                self.paused = false;
            }
            ProgressReset::TOPIC if sender == crate::session::NAME => {
                self.combat.restore(Progress::default());
                self.place = None;
                self.save_progress();
            }
            EntityTransform::TOPIC if sender == "game-core" => {
                if let Ok(transform) = EntityTransform::decode(payload) {
                    if transform.entity_id == WILL_ENTITY_ID {
                        self.combat.update_position(transform.x, transform.y);
                    }
                }
            }
            Damage::TOPIC if sender == "gameplay" => {
                if let Ok(damage) = Damage::decode(payload) {
                    if damage.target == WILL_ENTITY_ID && self.in_world {
                        self.damaged(damage);
                    }
                }
            }
            Defeated::TOPIC if sender == "gameplay" => {
                if let Ok(defeated) = Defeated::decode(payload) {
                    if self.in_world {
                        self.sound("defeat");
                        self.bus
                            .publish(&burst(defeated.x, defeated.y, (150, 230, 140)));
                    }
                    for (kind, amount) in rewards(defeated.rewards) {
                        self.grant(&kind, amount);
                    }
                }
            }
            Reward::TOPIC if self.in_world => {
                if let Ok(reward) = Reward::decode(payload) {
                    self.grant(reward.kind, reward.amount);
                }
            }
            Loaded::TOPIC if sender == "area" => {
                if let Ok(loaded) = Loaded::decode(payload) {
                    let saved = self
                        .place
                        .as_ref()
                        .filter(|place| {
                            std::mem::take(&mut self.resume) && place.area == loaded.area
                        })
                        .map(|place| (place.x, place.y));
                    self.area = Some(loaded.area.to_string());
                    self.enter_area(saved.unwrap_or((loaded.spawn_x, loaded.spawn_y)));
                }
            }
            Unloaded::TOPIC if sender == "area" => self.leave_area(),
            ContinueSaved::TOPIC if sender == crate::session::NAME => self.resume = true,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defeat_rewards_read_counts_and_ignore_anything_else() {
        let counts = rewards(r#"{"coins": 2, "experience": 1}"#);
        assert_eq!(counts["coins"], 2);
        assert_eq!(counts["experience"], 1);
        assert!(rewards("not json").is_empty());
        assert!(rewards(r#"{"coins": -1}"#).is_empty());
    }
}
