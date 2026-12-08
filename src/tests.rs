//! End-to-end: the game as `main` composes it, without a window, driven by
//! key presses and read through the bus and game-ui's text frames.

use std::sync::{Arc, Mutex};

use bones_kernel::bus::{Endpoint, Envelope};
use bones_kernel::messages::area::{Interact, Loaded, Reward, Unloaded};
use bones_kernel::messages::game_core::{Collision, EntityOp, EntityOpMessage, EntityTransform};
use bones_kernel::messages::game_ui::{Frame as GameUiFrame, Hide as GameUiHide};
use bones_kernel::messages::gameplay::{Attack, Damage, Defeated, Direction, Hit};
use bones_kernel::messages::gfx::DrawSprite;
use bones_kernel::messages::input::{KeyDown, KeyUp};
use bones_kernel::messages::renderer::LogicalCanvas;
use bones_kernel::messages::{DecodeMessage, EncodeMessage, Message};

use crate::messages::{PauseChanged, PlayerDefeated, WILL_ENTITY_ID};

/// The area module's first entity id: each area's placements count up from it.
const FIRST_AREA_ENTITY: u32 = 100_000;

struct Game {
    built: bones_kernel::BuiltKernel,
    events: Arc<Mutex<Vec<Envelope>>>,
    saves: std::path::PathBuf,
    _spy: Endpoint,
}

impl Drop for Game {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.saves);
    }
}

impl Game {
    /// The game with its saves in a fresh folder named after `label`.
    fn start(label: &str, canvas: (u32, u32)) -> Self {
        let saves = std::env::temp_dir().join(format!(
            "artificial-will-{label}-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&saves);
        Self::start_with_saves(saves, canvas)
    }

    fn start_with_saves(saves: std::path::PathBuf, canvas: (u32, u32)) -> Self {
        let kernel = bones_kernel::Kernel::new().saves_dir(saves.clone());
        let built = crate::compose(kernel, &crate::paths::content())
            .build()
            .unwrap();
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&events);
        let spy = built
            .runner
            .bus()
            .register("e2e-test", move |event: &Envelope| {
                sink.lock().unwrap().push(event.clone());
            });
        for topic in [
            "game/*",
            "game-core/*",
            "gfx/*",
            "game-ui/*",
            "gameplay/*",
            "effects/*",
            "area/*",
            "audio/*",
        ] {
            spy.subscribe(topic);
        }
        let mut game = Self {
            built,
            events,
            saves,
            _spy: spy,
        };
        game.publish(
            "renderer",
            LogicalCanvas {
                width: canvas.0,
                height: canvas.1,
            },
        );
        game.pump(3);
        game
    }

    fn pump(&mut self, frames: usize) {
        for _ in 0..frames {
            self.built.step(1.0 / 60.0);
        }
    }

    fn publish<M: Message + EncodeMessage>(&mut self, sender: &str, message: M) {
        self.built.runner.bus().publish(Envelope {
            topic: M::TOPIC.to_owned(),
            sender: sender.to_owned(),
            correlation: None,
            payload: message.encode(),
        });
    }

    /// A key press. A menu key takes three hops: game-ui routes it, the
    /// owner acts on the action, and game-ui shows the screen that follows.
    fn press(&mut self, key: &'static str) {
        self.publish("platform", KeyDown { key });
        self.publish("platform", KeyUp { key });
        self.pump(4);
    }

    /// Holds a key down for `ticks` ticks, then lets it go.
    fn press_and_hold(&mut self, key: &'static str, ticks: usize) {
        self.publish("platform", KeyDown { key });
        self.pump(ticks);
        self.publish("platform", KeyUp { key });
        self.pump(2);
    }

    /// Where game-core last reported Will.
    fn will_position(&self) -> (f32, f32) {
        self.heard::<EntityTransform>("game-core")
            .iter()
            .rev()
            .filter_map(|payload| EntityTransform::decode(payload).ok())
            .find(|transform| transform.entity_id == 1)
            .map(|transform| (transform.x, transform.y))
            .expect("game-core reports Will")
    }

    /// Forgets every captured message but the latest game-ui frame: game-ui
    /// sends a frame only when something changes, so the screens stay readable.
    fn clear(&self) {
        let mut events = self.events.lock().unwrap();
        let frame = events
            .iter()
            .rev()
            .find(|event| event.sender == "game-ui" && event.topic == GameUiFrame::TOPIC)
            .cloned();
        events.clear();
        events.extend(frame);
    }

    /// Every captured message on `M`'s topic from `sender`, decoded.
    fn heard<M>(&self, sender: &str) -> Vec<Vec<u8>>
    where
        M: Message,
    {
        self.events
            .lock()
            .unwrap()
            .iter()
            .filter(|event| event.sender == sender && event.topic == M::TOPIC)
            .map(|event| event.payload.clone())
            .collect()
    }

    fn ops(&self, sender: &str) -> Vec<EntityOp> {
        self.heard::<EntityOpMessage>(sender)
            .iter()
            .filter_map(|payload| EntityOpMessage::decode(payload).ok())
            .map(|message| message.0)
            .collect()
    }

    /// The screens `owner` shows, from the latest game-ui frame.
    fn screen(&self, owner: &str) -> String {
        let events = self.events.lock().unwrap();
        let Some(event) = events
            .iter()
            .rev()
            .find(|event| event.sender == "game-ui" && event.topic == GameUiFrame::TOPIC)
        else {
            return String::new();
        };
        let text = GameUiFrame::decode(&event.payload).unwrap().text.to_owned();
        let header = format!("screen {owner}/");
        let mut mine = String::new();
        let mut inside = false;
        for line in text.lines() {
            if line.starts_with("screen ") {
                inside = line.starts_with(&header);
            }
            if inside {
                mine.push_str(line);
                mine.push('\n');
            }
        }
        mine
    }

    fn assert_menu_title(&mut self, title: &str) {
        self.pump(4);
        let menu = self.screen("session");
        assert!(
            menu.contains(&format!("label {title:?}")),
            "expected menu title {title:?} in\n{menu}"
        );
    }

    fn loaded_area(&self) -> Option<String> {
        self.heard::<Loaded>("area")
            .last()
            .map(|payload| Loaded::decode(payload).unwrap().area.to_owned())
    }

    /// Opens level selection from the start screen and picks the area at `index`.
    fn enter_area(&mut self, index: usize) {
        self.pump(2);
        if self.screen("session").contains("button \"Continue\"") {
            self.press("Down");
        }
        self.press("Return");
        self.assert_menu_title("SELECT LEVEL");
        for _ in 0..index {
            self.press("Down");
        }
        self.press("Return");
        self.pump(4);
    }

    /// Pause, then the pause screen's "Main Menu" button.
    fn return_to_menu(&mut self) {
        self.press("Escape");
        self.assert_menu_title("SYSTEM PAUSED");
        for _ in 0..4 {
            self.press("Down");
        }
        self.press("Return");
        self.assert_menu_title("ARTIFICIAL WILL");
    }

    fn hud(&self) -> String {
        self.screen("will")
    }
}

/// Whether `frame` holds a node that covers the whole `width`×`height` canvas.
fn covers_canvas(frame: &str, width: u32, height: u32) -> bool {
    frame
        .lines()
        .any(|line| line.ends_with(&format!("@0,0 {width}x{height}")))
}

fn will_spawned(ops: &[EntityOp]) -> bool {
    ops.iter().any(|op| {
        matches!(
            op,
            EntityOp::Spawn {
                entity_id: WILL_ENTITY_ID,
                ..
            }
        )
    })
}

#[test]
fn the_menu_starts_areas_and_will_enters_each_without_being_reloaded() {
    let mut game = Game::start("menu", (800, 600));
    game.assert_menu_title("ARTIFICIAL WILL");
    let levels = {
        game.press("Return");
        game.assert_menu_title("SELECT LEVEL");
        game.screen("session")
    };
    for title in ["Grass Field", "Overgrown Ruins", "White Harbour"] {
        assert!(levels.contains(&format!("{title:?}")), "{title}:\n{levels}");
    }
    game.press("Return");
    game.pump(4);
    assert_eq!(game.loaded_area().as_deref(), Some("grass-field"));
    assert!(
        will_spawned(&game.ops("will")),
        "Will's body enters the area"
    );
    assert!(game.hud().contains("\"LIVES 3\""), "{}", game.hud());
    assert!(
        game.heard::<GameUiHide>("session")
            .iter()
            .any(|payload| { GameUiHide::decode(payload).is_ok_and(|hide| hide.screen == "menu") }),
        "the menu hides in gameplay"
    );

    game.clear();
    game.return_to_menu();
    assert_eq!(game.heard::<Unloaded>("area").len(), 1);
    assert!(game.hud().is_empty(), "the HUD leaves with the area");

    game.clear();
    game.enter_area(1);
    assert_eq!(game.loaded_area().as_deref(), Some("ruins"));
    assert!(will_spawned(&game.ops("will")));
    game.pump(2);
    let drawn: Vec<u32> = game
        .heard::<DrawSprite>("game-core")
        .iter()
        .filter_map(|payload| DrawSprite::decode(payload).ok())
        .map(|sprite| sprite.id)
        .collect();
    assert!(
        drawn.iter().any(|id| *id > 10_000),
        "the area's sprites are drawn"
    );
    assert!(game.built.registry.call("test", "will", &[]).is_ok());
    assert!(
        game.events
            .lock()
            .unwrap()
            .iter()
            .all(|event| !event.topic.starts_with("extension-control/")),
        "no extension is loaded or unloaded"
    );
}

#[test]
fn swings_rewards_damage_and_game_over_flow_through_the_kit() {
    let mut game = Game::start("combat", (960, 540));
    game.enter_area(0);
    game.clear();

    game.press("Space");
    assert!(game
        .heard::<Attack>("will")
        .iter()
        .any(|payload| Attack::decode(payload).is_ok()));
    // Will's own swing breaks box-2 (2 coins) beside the spawn; judge only the next one.
    game.pump(30);
    game.clear();

    // box-1 stands at (242, 442) with a 1-coin reward.
    game.publish(
        "will",
        Attack {
            sequence: 100,
            x: 180.0,
            y: 442.0,
            direction: Direction::Right,
            reach: 80.0,
            half_width: 24.0,
            damage: 1,
        },
    );
    game.pump(6);
    let hit = game.heard::<Hit>("gameplay");
    assert_eq!(Hit::decode(&hit[0]).unwrap().entity_id, FIRST_AREA_ENTITY);
    let defeated = game.heard::<Defeated>("gameplay");
    assert_eq!(
        Defeated::decode(&defeated[0]).unwrap().rewards,
        r#"{"coins":1}"#
    );
    assert!(game.ops("area").contains(&EntityOp::Despawn {
        entity_id: FIRST_AREA_ENTITY
    }));
    assert!(game.hud().contains("\"COINS 3\""), "{}", game.hud());

    game.return_to_menu();
    game.enter_area(1);
    game.clear();
    // slime-1 stands at (480, 288), after the ruins' fifteen rocks.
    let slime = FIRST_AREA_ENTITY + 15;
    let swing = |game: &mut Game, sequence| {
        game.publish(
            "will",
            Attack {
                sequence,
                x: 420.0,
                y: 288.0,
                direction: Direction::Right,
                reach: 80.0,
                half_width: 24.0,
                damage: 1,
            },
        );
        game.pump(4);
    };
    swing(&mut game, 200);
    assert!(game
        .heard::<Hit>("gameplay")
        .iter()
        .any(|payload| Hit::decode(payload).unwrap().entity_id == slime));
    assert!(
        game.ops("area").iter().any(|op| matches!(
            op,
            EntityOp::SetSprite { entity_id, presentation }
                if *entity_id == slime && presentation.sprite.frame_count == 5
        )),
        "the hurt animation plays"
    );
    game.clear();
    swing(&mut game, 201);
    game.pump(4);
    assert!(
        game.ops("area")
            .contains(&EntityOp::RemoveCollider { entity_id: slime }),
        "the dying slime loses its collider"
    );
    assert!(
        game.ops("area").iter().any(|op| matches!(
            op,
            EntityOp::SetSprite { entity_id, presentation }
                if *entity_id == slime && presentation.sprite.frame_count == 10
        )),
        "the death animation plays"
    );
    assert!(game.hud().contains("\"XP 1\""), "{}", game.hud());
    assert!(
        game.hud().contains("\"COINS 3\""),
        "coins carry over: {}",
        game.hud()
    );

    game.clear();
    game.publish(
        "gameplay",
        Damage {
            target: WILL_ENTITY_ID,
            amount: 1,
            source_x: 464.0,
            source_y: 600.0,
        },
    );
    game.pump(4);
    let will_ops = game.ops("will");
    assert!(
        will_ops.iter().any(|op| matches!(
            op,
            EntityOp::SetVelocity { entity_id: WILL_ENTITY_ID, vx, vy }
                if vx.abs() < 0.001 && *vy < -200.0
        )),
        "knockback away from the attacker"
    );
    assert!(will_ops.contains(&EntityOp::SetSpriteTint {
        entity_id: WILL_ENTITY_ID,
        tint: (255, 48, 58, 255)
    }));
    assert!(game.hud().contains("\"LIVES 2\""), "{}", game.hud());

    game.pump(60);
    game.clear();
    game.publish(
        "gameplay",
        Damage {
            target: WILL_ENTITY_ID,
            amount: 3,
            source_x: 480.0,
            source_y: 576.0,
        },
    );
    game.pump(8);
    assert_eq!(game.heard::<PlayerDefeated>("will").len(), 1);
    assert!(game
        .heard::<PauseChanged>("session")
        .iter()
        .any(|payload| PauseChanged::decode(payload).unwrap().paused));
    let game_over = game.screen("session");
    assert!(
        game_over.contains("button \"PRESS ENTER TO MAIN MENU\" [action=main-menu] focused"),
        "{game_over}"
    );
    assert!(covers_canvas(&game_over, 960, 540), "{game_over}");

    game.press("Return");
    game.assert_menu_title("ARTIFICIAL WILL");
    assert!(covers_canvas(&game.screen("session"), 960, 540));
}

#[test]
fn slime_contact_is_harmless_and_a_timed_attack_deals_damage() {
    let mut game = Game::start("slime-attack", (800, 600));
    game.enter_area(1);
    game.clear();
    game.publish(
        "game-core",
        Collision {
            entity_id_a: WILL_ENTITY_ID,
            entity_id_b: FIRST_AREA_ENTITY + 16,
        },
    );
    game.pump(2);
    assert!(game.heard::<Damage>("gameplay").is_empty());

    game.pump(120);
    let attacks = game.ops("area").into_iter().any(|op| {
        matches!(op, EntityOp::SetSprite { presentation, .. }
            if presentation.sprite.frame_count >= 9 && !presentation.looping)
    });
    assert!(attacks, "a slime winds up an attack");
    let damage = game.heard::<Damage>("gameplay");
    assert!(!damage.is_empty(), "a slime's attack lands");
    let flashes = game.heard::<bones_kernel::messages::effects::Play>("will");
    assert!(
        flashes.iter().any(
            |payload| bones_kernel::messages::effects::Play::decode(payload)
                .is_ok_and(|play| play.name == "flash")
        ),
        "damage starts the registered flash"
    );
    assert!(game.hud().contains("\"LIVES 2\""), "{}", game.hud());
}

#[test]
fn white_harbours_script_talks_rewards_and_travels() {
    let mut game = Game::start("harbour", (960, 540));
    game.enter_area(2);
    assert_eq!(game.loaded_area().as_deref(), Some("white-harbour"));
    game.pump(4);
    let drawn = game.heard::<DrawSprite>("game-core").len();
    assert!(drawn > 30, "the harbour's tiles, props, and cast are drawn");

    game.clear();
    // The merchant stands at (360, 360).
    game.publish(
        "will",
        Interact {
            x: 360.0,
            y: 380.0,
            reach: 72.0,
        },
    );
    game.pump(6);
    let dialogue = game.screen("white-harbour");
    assert!(dialogue.contains("Welcome to White Harbour"), "{dialogue}");
    let reward = game.heard::<Reward>("white-harbour");
    assert_eq!(Reward::decode(&reward[0]).unwrap().amount, 5);
    assert!(game.hud().contains("\"COINS 5\""), "{}", game.hud());
    game.press("Return");
    game.pump(2);
    assert!(game.screen("white-harbour").is_empty(), "Goodbye closes it");

    // The merchant pays once.
    game.publish(
        "will",
        Interact {
            x: 360.0,
            y: 380.0,
            reach: 72.0,
        },
    );
    game.pump(6);
    game.press("Return");
    assert_eq!(game.heard::<Reward>("white-harbour").len(), 1);

    // The spawn pad's beam carries Will to the ruins, coins and all.
    game.clear();
    game.publish(
        "will",
        Interact {
            x: 900.0,
            y: 480.0,
            reach: 72.0,
        },
    );
    game.pump(6);
    assert!(game.screen("white-harbour").contains("Travel"));
    game.press("Return");
    game.pump(6);
    assert_eq!(game.loaded_area().as_deref(), Some("ruins"));
    assert!(will_spawned(&game.ops("will")));
    assert!(game.hud().contains("\"COINS 5\""), "{}", game.hud());
}

#[test]
fn progression_carries_across_sessions_until_reset() {
    let saves = std::env::temp_dir().join(format!(
        "artificial-will-progress-test-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&saves);
    {
        let mut game = Game::start_with_saves(saves.clone(), (800, 600));
        game.enter_area(0);
        game.publish(
            "e2e",
            Reward {
                amount: 7,
                kind: "coins",
            },
        );
        game.pump(3);
        assert!(game.hud().contains("\"COINS 7\""), "{}", game.hud());
        game.saves = std::env::temp_dir().join("artificial-will-keep");
    }
    let mut game = Game::start_with_saves(saves, (800, 600));
    game.enter_area(0);
    assert!(game.hud().contains("\"COINS 7\""), "{}", game.hud());

    game.return_to_menu();
    // Settings: below Continue and Start on the start screen; Reset
    // progress is below Fullscreen and the resolutions.
    assert!(game.screen("session").contains("button \"Continue\""));
    game.press("Down");
    game.press("Down");
    game.press("Return");
    game.assert_menu_title("SETTINGS");
    let settings = game.screen("session");
    let buttons = settings
        .lines()
        .filter(|l| {
            let l = l.trim_start();
            l.starts_with("button") || l.starts_with("slider")
        })
        .count();
    for _ in 0..buttons - 2 {
        game.press("Down");
    }
    game.press("Return");
    game.press("Escape");
    game.pump(2);
    assert!(
        !game.screen("session").contains("button \"Continue\""),
        "a reset forgets the saved place"
    );
    game.enter_area(0);
    assert!(game.hud().contains("\"COINS 0\""), "{}", game.hud());
}

#[test]
fn will_jumps_with_a_shadow_and_lands() {
    let mut game = Game::start("jump", (800, 600));
    game.enter_area(0);
    game.clear();
    game.press("J");
    assert!(game.ops("will").iter().any(|op| matches!(
        op,
        EntityOp::SetSpriteSource {
            entity_id: 1,
            source_y: 1728,
            ..
        }
    )));
    assert!(!game
        .heard::<bones_kernel::messages::gfx::DrawCircle>("will")
        .is_empty());
    game.pump(6);
    assert!(game.ops("gameplay").iter().any(|op| matches!(op, EntityOp::SetComponent { entity_id: 1, name, json } if name == "collision" && serde_json::from_str::<serde_json::Value>(json).unwrap()["mask"] == u32::MAX - 2)));
    game.pump(40);
    assert!(game.ops("gameplay").iter().any(|op| matches!(op, EntityOp::SetComponent { entity_id: 1, name, json } if name == "collision" && serde_json::from_str::<serde_json::Value>(json).unwrap()["mask"] == u32::MAX)));
    assert!(!game
        .heard::<bones_kernel::messages::gfx::ClearDrawBatch>("will")
        .is_empty());
}

#[test]
fn will_plays_the_areas_sounds_for_jumps_swings_and_talk() {
    use bones_kernel::messages::audio::{PlayMusic, PlaySound};
    let mut game = Game::start("sounds", (800, 600));
    game.enter_area(0);
    assert!(
        !game.heard::<PlayMusic>("area").is_empty(),
        "the area loops its music"
    );
    for key in ["J", "Space", "E"] {
        game.pump(60);
        game.clear();
        game.press(key);
        game.pump(2);
        assert!(
            !game.heard::<PlaySound>("area").is_empty(),
            "{key} plays a sound"
        );
    }
}

#[test]
fn will_runs_while_run_action_is_held() {
    let mut game = Game::start("run", (800, 600));
    game.enter_area(0);
    game.clear();
    game.publish("platform", KeyDown { key: "D" });
    game.publish("platform", KeyDown { key: "Left Shift" });
    game.pump(6);
    assert!(game.ops("gameplay").iter().any(|op| matches!(op, EntityOp::SetVelocity { entity_id: 1, vx, .. } if (*vx - 240.0).abs() < 0.01)));
    game.clear();
    game.publish("platform", KeyUp { key: "Left Shift" });
    game.pump(6);
    assert!(!game.ops("gameplay").iter().any(|op| matches!(op, EntityOp::SetVelocity { entity_id: 1, vx, .. } if (*vx - 240.0).abs() < 0.01)), "{:?}", game.ops("gameplay"));
}

#[test]
fn ruins_slime_uses_game_defined_dash() {
    let mut game = Game::start("dash", (800, 600));
    game.enter_area(1);
    game.clear();
    let slime = FIRST_AREA_ENTITY + 18;
    game.publish(
        "game-core",
        EntityTransform {
            entity_id: slime,
            x: 800.0,
            y: 512.0,
        },
    );
    game.publish(
        "game-core",
        EntityTransform {
            entity_id: 1,
            x: 680.0,
            y: 512.0,
        },
    );
    game.pump(1);
    assert!(game.ops("gameplay").iter().any(|op| matches!(op, EntityOp::SetVelocity { entity_id, vx, vy } if *entity_id == slime && vx.hypot(*vy) > 200.0)));
}

#[test]
fn continue_returns_will_to_where_it_was_saved() {
    let mut game = Game::start("continue", (800, 600));
    game.enter_area(1);
    // Will walks a little to the right, then the player leaves.
    game.pump(2);
    let (start, _) = game.will_position();
    game.press_and_hold("D", 30);
    game.pump(4);
    let (x, _) = game.will_position();
    assert!(x - start > 40.0, "walked from {start} to {x}");
    game.return_to_menu();
    assert!(game
        .screen("session")
        .contains("button \"Continue\" [action=continue] focused"));
    game.clear();
    game.press("Return");
    game.pump(6);
    assert_eq!(game.loaded_area().as_deref(), Some("ruins"));
    let spawned_at = game.ops("will").into_iter().find_map(|op| match op {
        EntityOp::Spawn {
            entity_id: 1, x, ..
        } => Some(x),
        _ => None,
    });
    let spawned_at = spawned_at.expect("Will spawns");
    assert!(
        (spawned_at - x).abs() < 4.0,
        "spawned at {spawned_at}, saved at {x}"
    );
}

#[test]
fn the_merchant_pays_once_across_sessions() {
    let saves = std::env::temp_dir().join(format!(
        "artificial-will-merchant-test-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&saves);
    let talk = |game: &mut Game| {
        game.publish(
            "will",
            Interact {
                x: 360.0,
                y: 380.0,
                reach: 72.0,
            },
        );
        game.pump(6);
        let dialogue = game.screen("white-harbour");
        game.press("Return");
        dialogue
    };
    {
        let mut game = Game::start_with_saves(saves.clone(), (800, 600));
        game.enter_area(2);
        game.pump(4);
        talk(&mut game);
        assert_eq!(game.heard::<Reward>("white-harbour").len(), 1);
        game.saves = std::env::temp_dir().join("artificial-will-keep");
    }
    let mut game = Game::start_with_saves(saves, (800, 600));
    game.enter_area(2);
    game.pump(4);
    game.clear();
    assert!(talk(&mut game).contains("Welcome"));
    assert!(
        game.heard::<Reward>("white-harbour").is_empty(),
        "the saved flag holds"
    );
    assert!(game.hud().contains("\"COINS 5\""), "{}", game.hud());
}
