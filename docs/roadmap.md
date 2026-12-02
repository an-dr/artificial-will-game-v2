# Roadmap: native core, data-driven levels

Where the architecture goes after the bones 6 migration. [architecture.md](architecture.md) describes the game as it is; this page describes the change still to make, in steps that can each land on their own.

## Two goals

This game is built to improve bones at the same time. Every capability that is not specific to Artificial Will is built as part of bones, to bones' own standards, so the next game starts from a more capable engine:

- **Generic parts go into bones:** UI, input routing, the gameplay kit's reusable behaviours, the area loader, and area scripting. They are written as bones modules or bones features, each with a bones ADR, typed messages in `wire-format.json` with conformance vectors, tests, docs, and a bones changelog entry. They contain no game-specific code.
- **The game keeps only its content:** screen documents, the meaning of its actions, maps, entity configuration, and rules that only this game has.
- **Native modules need no bones changes to register.** bones exports the `Module` trait and `Kernel::module` (bones ADR-017), the same path the stock renderer and UI use. A module is still developed inside bones when it is meant for bones.
- **Bones work stays vendored until upstreaming is decided.** It lives on the vendored bones branch `feature/game-ui` and in this repository's history. Nothing goes upstream before the project owner decides.
- **Aim at industry practice.** Each bones capability is designed against how established engines solve the same problem, and the design records that comparison.

## Today

Everything that is game logic is a WASM extension: `menu`, `will`, and one extension per level. The native binary only composes bones modules (window, renderer, audio, game-core). Each level is a program that embeds its own map and contains its own enemy behaviour, so behaviour such as pursuing, attacking slimes lives in level code.

That was the natural shape on bones 4, where extensions were the way to add behaviour. bones 6 lets the application own its executable (bones ADR-055) and treats extensions as optional (bones ADR-040). So the always-present parts no longer need to be extensions.

## Target

```mermaid
flowchart LR
  subgraph native["game binary (native)"]
    Session["session and flow"]
    UI["bones-module-game-ui module"]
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
| UI: menus, HUD, dialogs, running [game-ui](../extensions/bones-module-game-ui/README.md) | native bones module | yes |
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
- `bones-module-game-ui` becomes a native bones module, usable by any bones game.

## Steps

Each step leaves the game playable and has its own Spec flow.

1. **Native UI module in bones.** Turn `bones-module-game-ui` from a library compiled into each guest into a native module, developed inside the vendored bones as `crates/bones-module-game-ui` and registered by the game with `Kernel::module`. In more detail:
   - **One owner for all UI.** The module owns screens, fonts, the glyph atlas, focus, and input. Screens form a stack, and input goes to the top screen that takes input, which replaces the hand-picked layers of today's menu and HUD.
   - **Bus contract.** `game-ui/show` (a screen id, a layer, and a JSON document), `hide`, `set` (values and lists), `action` (to the owner), and `frame` (the layout dump, unchanged). `set` and `action` are typed bones messages; only the document body is JSON.
   - **Ownership.** The sender that shows a screen owns it and alone receives its actions. The module removes a guest's screens when the guest unloads.
   - **Drawing.** First find out whether a native module can draw in screen space through the renderer's service (bones ADR-031). If so, the module draws that way, and the `screen_space` field on `gfx/draw-sprite` may be replaced. Choose whichever is the better engine design, and fix the stretched screen-space text on windows with a different aspect ratio at the same time.
   - **Guests.** Menu and Will drop their dependency on the crate. They send documents and values, and handle action strings.
   - **Done when** the menu and HUD render through the module, the `game-ui/frame` tests still pass, and bones `cargo xtask test` is green.
2. **Native session and Will.** Move the menu's flow and Will's rules into native modules. The session owns the extension manager and loads only areas. Will's stats survive area changes; its body is spawned per area. Done when level changes no longer load or unload `will`.
3. **Gameplay kit.** Move the slime behaviour, pushable boxes, coin rewards, and damage into native behaviours configured by parameters. The reusable behaviours go into bones; anything specific to this game stays here. Done when level two's slimes are configured, not coded.
4. **Data-driven areas.** Define the area format (the TMX map plus an entity and config file), add a native area loader to bones, and convert the three levels. Done when level one and White Harbour ship without code.
5. **Area scripts.** Choose WASM or Luau for area-specific behaviour and define the small, stable area API that scripts use: spawn, despawn, rewards, transitions, UI requests. Done when one area uses a script for something the kit does not cover.
6. **Upstream.** When the project owner decides, land the vendored bones work in bones and point `vendor/bones` at a bones release again. Earlier steps can be upstreamed one at a time.

Step 2 needs 1; 4 needs 3; 5 needs 4; step 6 can follow any step.

## Open decisions

These are the project owner's to make. Each should be settled before the step that depends on it.

| Decision | Options | Needed by |
| --- | --- | --- |
| Screen-space drawing | Keep the `screen_space` field on `gfx/draw-sprite`, or draw through a renderer service from native modules | step 1 |
| When to upstream | After each step, or once several bones capabilities are proven by the game | step 6 |
| Hot reload for core parts | Accept losing it for menu and Will (areas keep it), or keep a dev-only WASM build of them | step 2 |
| What an area can contain | Data only, or data plus scripts that may also request UI (shops, dialogue) | step 4 |
| Area script language | WASM (any language, compiled) or Luau (bones 6 `lua` guests: text, hot-reloaded, the Roblox model) | step 5 |
| Third-party areas | Ship areas as separate files without rebuilding the game, which needs a stable, versioned area API | step 5 |
| Cross-session progression | Stays out of scope, or becomes possible once Will's state is native | step 2 |

## What carries over

- The `bones-module-game-ui` document model, the screen documents, and their tests. Only the adapter changes from guest to native.
- The game's message types in `game-messages`, as the bus contract between core and areas.
- The asset layout and `game-assets` packs, and the TMX maps.
- The `game-ui/frame` topic as the way tests and agents read the screen.
