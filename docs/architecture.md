# Architecture

Artificial Will v2 keeps the original game's character and level feel while replacing its hand-rolled C++ engine with bones. The game is one native executable: bones modules own the platform, the simulation, the UI, the gameplay behaviours, and the area loader. The game adds two modules of its own, the session and Will, and its content: areas as data, screens as documents, and one area script.

[roadmap.md](roadmap.md) records how the game got here and what is left.

## System boundary

```mermaid
flowchart LR
    Session["session<br/>menus + flow + areas list"] -->|"area/load + unload"| Areas["bones area<br/>area folders"]
    Session -->|"screens"| GameUi["bones game-ui"]
    Will["Will<br/>body + stats + progression"] -->|"swings + target"| Gameplay["bones gameplay<br/>actors"]
    Areas -->|"actors"| Gameplay
    Areas -->|"map + entities"| GameCore["bones game-core"]
    Gameplay -->|"damage + defeats"| Will
    Script["area script (Luau)"] -.->|"area API"| Areas
    Areas -->|"loaded / rewards / transition"| Will
```

`src/main.rs` composes the kernel: the Lua host, the bones [game engine](../vendor/bones/crates/bones-kernel/bones-module-game-engine/README.md) (simulation, input actions, effects, gameplay, areas, and screens, registered together with `.game_engine(...)`), then the session and Will. Nothing is loaded or unloaded when the player changes areas except the area itself.

- **Session** (`src/session.rs`) owns the menus, display preferences, and the flow between areas. The flow is bones' state stack: `start`, `levels`, `play`, `pause`, `settings`, and `game-over`, each saying what it pauses (`src/session/screens.rs`); the session pushes and pops them and shows the top one's screen. It asks the area module for the list of areas, loads the one the player picks, and follows an area's `area/transition`. It is the only sender the area module accepts loads from.
- **Will** (`src/will.rs`) owns the player. Its stats and progression live for the whole run; its body (sprite and collider) is spawned when an area reports `area/loaded` and is gone with the area. It turns actions into movement, swings (`gameplay/attack`), and interactions (`area/interact`), applies damage and rewards, and shows hits, defeats, and area entries with shake, sparks, a damage flash, and a fade. The flash is a game-defined effect registered with the engine.
- **Controls** (`src/controls.rs`) are the binding table for the bones input-actions part: keys and gamepad inputs for `up`, `down`, `left`, `right`, `attack`, `interact`, `pause`, and `debug`. Will and the session hear `actions/pressed` and `actions/released`, never keys, so rebinding needs no code. `debug` (F3) toggles game-core's collider outlines. A debug build also adds bones' [inspector](../vendor/bones/crates/bones-kernel/bones-module-game-engine/inspector/README.md): F4 describes the entity under the cursor.
- **Areas** are folders in `areas/` read by the bones [area module](../vendor/bones/crates/bones-kernel/bones-module-game-engine/area/README.md): a Tiled map, sprites, prefabs, and placed entities in `area.json`, and an optional `init.lua`.
- **Gameplay** is the bones [gameplay module](../vendor/bones/crates/bones-kernel/bones-module-game-engine/gameplay/README.md): boxes, slimes, and anything else that takes hits or attacks is an actor configured by its area.

Will learns that the world is paused from `states/changed`. The session and Will otherwise talk to each other only through game messages (`src/messages.rs`): session reset, defeat, progress reset, Will's saved area (`game/saved-place`), and Continue (`game/continue`).

## Areas

An area needs no code unless it does something the data cannot say.

- **Grass Field** is the original meadow with three pushable boxes; each breaks in one hit and pays coins.
- **Ruins** is broken stone with fixed rocks and six slimes. A slime chases Will inside its awareness radius, stops at melee range, and deals damage at the strike point of its attack animation; stepping away or hitting it during the wind-up cancels the strike. One slime can briefly dash toward Will. Slimes take two hits and give experience.
- **White Harbour** is a peaceful town. Its script opens a dialogue when Will talks to a resident (E), pays him once when he first talks to the merchant, and sends him to the ruins from the spawn pad. The payment is the area flag `merchant-paid`, so it holds across reloads and sessions. It uses only the area API and game-ui screens.

Area files are read on every load, so an edit to an area or its script shows the next time the area is entered, without rebuilding. A debug build goes further: the area module watches the loaded area's folder and reloads it, script included, when a file changes. `artificial-will --check-areas` loads every area without a window and prints each one's problem; it exits 1 if any fails.

Areas can also play sounds and music, mark trigger regions and doors, hold pickups, drop prefabs on defeat, and spawn enemies over time; actors path around fixed bodies and can shoot, patrol, or flee. The [area](../vendor/bones/crates/bones-kernel/bones-module-game-engine/area/README.md) and [gameplay](../vendor/bones/crates/bones-kernel/bones-module-game-engine/gameplay/README.md) READMEs describe the formats. The three areas do not use these yet.

The area API is versioned (`bones_messages::area::API_VERSION`); every `area.json` declares the version it needs. An area written for this API can be dropped into `areas/` of a shipped build, and it appears in level selection.

## Will's rules

- Three lives per session and a short invulnerability after damage, with knockback away from the attacker and a red-and-white tint while it runs.
- A swing reaches 56 units ahead in the facing direction and strikes at most the nearest actor in that lane; the gameplay module resolves it.
- Rewards are counts by kind. Will keeps `coins` and `experience`; every three experience is a level.
- **Progression carries across sessions.** Coins, experience, and where Will last stood are saved through bones persistence as a strict versioned record (`src/will/save_record.rs`, version 2; version 1 still loads) and restored at start. Will saves its place when it leaves an area and when the game pauses. While a saved area exists, the start screen offers **Continue**, which loads that area and puts Will back where it was. Lives reset with every session. Settings → Reset progress clears the record, the place, and every area's flags (`area/clear-flags`).
- The HUD is a game-ui screen bound to Will's stats, shown only while Will is in an area.

## Game UI

Menus, the HUD, and area dialogues are JSON documents shown through the bones [game-ui module](../vendor/bones/crates/bones-kernel/bones-module-game-engine/ui/README.md).

- The session's screens extend `screens/theme.json`, which it shows once as `theme`; Will's HUD is `screens/hud.json`; White Harbour's script builds its dialogue in Lua.
- Owners show documents with `game-ui/show`, set values with `game-ui/set`, and give meaning to the `game-ui/action` strings buttons send. They link no UI code.
- The module stacks screens by layer, gives input to the top screen, and publishes the layout on `game-ui/frame`, which end-to-end tests read.

Why: bones' egui `ui` module is for application UI; game menus need focus navigation, gamepad input, and the game's own look. Screens as data can be written and checked by people and agents without drawing code.

Known limits: a key takes a few frames to change a screen. Documents can show images an owner sends with `game-ui/image`; the game sends none yet.

## Fidelity to v1

The Grass Field is the original 16×16 Tiled map with the original 64-pixel grass tiles and the same six non-default cells. Will and the three boxes keep their drawn sizes, hitboxes, and starting positions. Movement is 160 pixels per second on each axis without diagonal normalization. Will faces the dominant movement axis, mirrors the side sheet only when facing right, and uses five-frame 8 fps idle and walk animations; Space starts a two-frame attack, during which movement continues and facing freezes.

Combat, lives, rewards, slimes, the HUD, progression, and White Harbour are v2 additions. Audio, equipment, shops, randomized loot, and ranged attacks are out of scope.

## Assets and packaging

`assets/` separates our art from licensed packs. `assets/william/` holds Will's sprite sheet, which `src/will/character.rs` embeds; `assets/box.png` and `assets/robot_game_assets/` are ours. Each third-party pack lives in `assets/third-party/<pack>/`: `upstream/` is the pack as downloaded, and `pack.json` records its author, source, and license and names the assets the game uses with frame data. Areas name assets as `assets:<path>`, or by pack and id.

Screen documents are compiled into the executable. Areas and assets are read at run time: from the repository in a dev build, and from the folders beside the executable in a build made by `cargo xtask dist`, which copies `areas/` and `assets/` next to it.
