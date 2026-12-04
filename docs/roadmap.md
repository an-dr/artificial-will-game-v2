# Roadmap: native core, data-driven levels

The architecture change after the bones 6 migration, in steps that each landed on their own. [architecture.md](architecture.md) describes the game as it is now; all six steps are done.

## Two goals

This game is built to improve bones at the same time. Every capability that is not specific to Artificial Will is built as part of bones, to bones' own standards, so the next game starts from a more capable engine:

- **Generic parts go into bones:** UI, input routing, the gameplay kit's reusable behaviours, the area loader, and area scripting. They are written as bones modules or bones features, each with a bones ADR, typed messages in `wire-format.json` with conformance vectors, tests, docs, and a bones changelog entry. They contain no game-specific code.
- **The game keeps only its content:** screen documents, the meaning of its actions, maps, entity configuration, and rules that only this game has.
- **Native modules need no bones changes to register.** bones exports the `Module` trait and `Kernel::module` (bones ADR-017), the same path the stock renderer and UI use. A module is still developed inside bones when it is meant for bones.
- **Bones work lands in bones.** It is developed on a bones branch inside `vendor/bones` and merged into bones `main` through a pull request; `vendor/bones` then points at bones `main`.
- **Aim at industry practice.** Each bones capability is designed against how established engines solve the same problem, and the design records that comparison.

## Before

Everything that was game logic was a WASM extension: `menu`, `will`, and one extension per level. The native binary only composed bones modules (window, renderer, audio, game-core). Each level was a program that embedded its own map and contained its own enemy behaviour, so behaviour such as pursuing, attacking slimes lived in level code.

That was the natural shape on bones 4, where extensions were the way to add behaviour. bones 6 lets the application own its executable (bones ADR-055) and treats extensions as optional (bones ADR-040). So the always-present parts no longer needed to be extensions.

## Target

```mermaid
flowchart LR
  subgraph native["game binary (native)"]
    Session["session and flow"]
    UI["game-ui module"]
    Will["Will: rules and progression"]
    Kit["gameplay kit: enemies, pickups, pushables"]
    Loader["area loader"]
  end
  Area["area data: map + entities + config"] --> Loader
  Script["area script (sandboxed)"] -.->|"area API"| Kit
  Session -->|"load / unload"| Loader
  Loader --> Kit
```

| Part | Lives as | Persists across areas |
| --- | --- | --- |
| Session and flow: start, pause, area changes, game over, save | native | yes |
| UI: menus, HUD, dialogs, running [game-ui](../vendor/bones/crates/bones-kernel/bones-module-game-engine/ui/README.md) | native bones module (done) | yes |
| Will's rules, stats, and progression | native | yes |
| Will's body: sprite and collider | spawned into each area by the core | no |
| Gameplay kit: enemy behaviours, pickups, pushables, damage | native, configured by area data | — |
| Area: map, placed entities, configuration | data files | no |
| Area-specific behaviour | an optional sandboxed script | no |

## Why this shape

Established engines split games the same way:

- **A persistent layer compiled into the game** owns flow, saving, UI, and player progression: Unreal's `GameInstance` and HUD, Unity's bootstrap scene and `DontDestroyOnLoad` managers, Godot's autoloads.
- **Levels are assets, not programs.** They are a map plus placed entities and settings, loaded and unloaded or streamed. Level behaviour is a small script on shared gameplay code.
- **The player is split:** state persists, while the in-world body is spawned into each level.
- **Sandboxed code is the mod and content boundary.** Roblox (Luau), WoW addons, Factorio, and Bethesda plugins keep the core native and the extensions sandboxed.

For this project, that means:

- Shared behaviour is written once instead of once per level.
- Most areas need no code: an agent or a designer adds an area by writing data.
- Will and the UI are not torn down on every area change.
- The game-ui module is a bones module, usable by any bones game.

## Steps

Each step leaves the game playable and has its own Spec flow.

1. **Native UI module in bones.** Done: `bones-game-engine-ui` is a native module in the vendored bones, behind the kernel's `game-ui` feature, registered in `src/main.rs` ([architecture](architecture.md#game-ui)).
   - Screens form a stack by layer; input goes to the top screen that has a button or a Back action.
   - Owners use typed `game-ui/show`, `hide`, `set`, and `action`; only documents and list values are JSON. The module removes an extension's screens when it stops.
   - A theme-only document, shown under a name, is the owner's shared theme; other documents name it with `extends`.
   - It draws through the renderer's `draw-target`, which bones now lets several modules share. The `screen_space` patch on `gfx/draw-sprite` is gone.
   - The UI keeps the canvas's scale and fills the window, so text no longer stretches on another aspect ratio.
   - Without a window it still takes input and publishes `game-ui/frame`, so headless tests drive the menus.
   - Left open: images in documents, fonts beyond the embedded one, and text rasterised at the window's scale.
2. **Native session and Will.** Done: `src/session.rs` and `src/will.rs` are native modules. The session loads only areas, through the area module; Will's stats live for the run and its body is spawned when an area loads. No WASM extension is left, so the game links no WASM runtime.
3. **Gameplay kit.** Done: `bones-game-engine-gameplay` (bones ADR-057) gives entities health, rewards, chasing, and a wind-up melee attack from configuration. The ruins' slimes and the grass field's boxes are configured in their `area.json`.
4. **Data-driven areas.** Done: `bones-game-engine-area` (bones ADR-058) loads area folders: a Tiled map, sprites, prefabs, and placed entities in `area.json`. The three levels are `areas/grass-field`, `areas/ruins`, and `areas/white-harbour`; the game's sprite-sheet reader moved into the module as `area::sheet`.
5. **Area scripts.** Done: an area's optional `init.lua` runs on the bones Lua host while the area is loaded. The area API is the versioned `area/*` topics: spawn, despawn, rewards, transitions, interactions, and defeats; UI goes through game-ui. White Harbour's script runs dialogues, a one-time reward, and the trip to the ruins.
6. **Upstream.** Done: steps 1–5 and the game engine composition (bones ADR-059) landed in bones `main` through bones pull request #11, and `vendor/bones` points at it.
7. **Engine gaps.** Done as one iteration (bones ADR-060):
   - input actions with rebinding: Will and the session hear actions (`src/controls.rs`), and a gamepad plays;
   - sprites from one sheet with a pivot (`SetSpriteSource`), and tile sampling that stays inside each tile;
   - fades, particles, and camera shake on hits, defeats, and area changes;
   - sounds and music from `area.json`;
   - actors with several targets, grid pathfinding around fixed bodies, ranged shots, patrols, fleeing, and spawners;
   - area triggers and doors, pickups, and drops;
   - per-area flags saved through persistence: the merchant pays once across sessions; Will saves its area and position, and the start screen offers Continue;
   - images on game screens;
   - `--check-areas`, and live area reload in debug builds; F3 shows colliders.
   - Left open: hit-stop, text input, scrolling, crisp text at the window's scale, UI animation, and a built-in string table.

8. **An extensible engine.** Next. Make the game engine open for extension, so jumping, running, new effects, custom components, events, widgets, and game states are added in this repository without editing bones. The phased plan, written so another person or agent can take it over, is bones' [roadmap-game-engine-extensibility.md](../vendor/bones/docs/roadmap-game-engine-extensibility.md). Phase A (components, behaviour and effect plugins, generic events, tick phases) comes first; its proof is `dash`, `jump`, `run`, and a `flash` effect written here.

Step 2 needs 1; 4 needs 3; 5 needs 4; step 6 can follow any step; step 7 needs 6; step 8 needs 7.

## Decisions

| Decision | Chosen |
| --- | --- |
| Hot reload for core parts | Given up for the session and Will, which are native. Areas and their scripts are read again each time they are entered. |
| What an area can contain | Data plus an optional script, which may show game-ui screens |
| Area script language | Luau, on the bones 6 Lua host |
| Third-party areas | In scope: `area.json` declares the area API version it needs, and a shipped build reads `areas/` beside the executable |
| Cross-session progression | In scope: Will saves coins, experience, and where it stands; areas save their flags; Settings → Reset progress clears Will's record |
| When to upstream | Once the game had proven every step: all at once, through bones pull request #11 |

## What carried over

- The game-ui document model, the screen documents, and their tests.
- The asset layout, the third-party pack manifests, and the TMX maps.
- The `game-ui/frame` topic as the way tests and agents read the screen.
