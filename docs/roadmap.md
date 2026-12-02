# Roadmap: native core, data-driven levels

Where the architecture goes after the bones 6 migration. [architecture.md](architecture.md) describes the game as it is; this page describes the change still to make, in steps that can each land on their own.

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
- `bones-module-game-ui` becomes a native bones module, which is the form it needs for upstreaming.

## Steps

Each step leaves the game playable and has its own Spec flow.

1. **Upstream the bones patch and `bones-module-game-ui`.** For now both stay in this repository: the `screen_space` patch on `gfx/draw-sprite` lives on the vendored bones branch `feature/game-ui`, and the crate already carries the `bones-module-*` name bones uses for modules. When the time comes, land the patch and move the crate into bones unchanged. Done when `vendor/bones` points at a bones release again.
2. **Native UI module.** Run `bones-module-game-ui` as a native module that owns screens and input. Guests and native code ask it to show documents and receive actions over the bus. That is the cross-language UI contract ADR-001 postponed, and it now has two users. Done when the menu and HUD render through the module and the `game-ui/frame` tests still pass.
3. **Native session and Will.** Move the menu's flow and Will's rules into native modules. The session owns the extension manager and loads only areas. Will's stats survive area changes; its body is spawned per area. Done when level changes no longer load or unload `will`.
4. **Gameplay kit.** Move the slime behaviour, pushable boxes, coin rewards, and damage into native behaviours configured by parameters. Done when level two's slimes are configured, not coded.
5. **Data-driven areas.** Define the area format (the TMX map plus an entity and config file), add a native area loader, and convert the three levels. Done when level one and White Harbour ship without code.
6. **Area scripts.** Choose WASM or Luau for area-specific behaviour and define the small, stable area API that scripts use: spawn, despawn, rewards, transitions, UI requests. Done when one area uses a script for something the kit does not cover.

Steps 1 and 2 can go in either order; 3 needs 2; 5 needs 4; 6 needs 5.

## Open decisions

These are the project owner's to make. Each should be settled before the step that depends on it.

| Decision | Options | Needed by |
| --- | --- | --- |
| Hot reload for core parts | Accept losing it for menu and Will (areas keep it), or keep a dev-only WASM build of them | step 3 |
| What an area can contain | Data only, or data plus scripts that may also request UI (shops, dialogue) | step 5 |
| Area script language | WASM (any language, compiled) or Luau (bones 6 `lua` guests: text, hot-reloaded, the Roblox model) | step 6 |
| Third-party areas | Ship areas as separate files without rebuilding the game, which needs a stable, versioned area API | step 6 |
| Cross-session progression | Stays out of scope, or becomes possible once Will's state is native | step 3 |

## What carries over

- The `bones-module-game-ui` document model, the screen documents, and their tests. Only the adapter changes from guest to native.
- The game's message types in `game-messages`, as the bus contract between core and areas.
- The asset layout and `game-assets` packs, and the TMX maps.
- The `game-ui/frame` topic as the way tests and agents read the screen.
