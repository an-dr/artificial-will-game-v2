# ADR-001: Game UI as declarative data

## Problem

bones 6 removed the `bones_module_game_ui` helper the menu and HUD were drawn with. Its replacement in bones, the ADR-048 widget tree, is egui-based application UI. It looks like a desktop app, not a game. The helper itself was hand-placed geometry: every screen computed its own rectangles, and values were baked into draw calls. We want game UI that an agent or a person can write quickly for any game, and that can later move into bones.

## Decision

Game UI is a retained, declarative document: a tree of layout containers and widgets with a theme, named value bindings, and action names. It is authored as JSON, checked against a schema generated from the model, or built as the same model in Rust. The `game-ui` crate lays it out with taffy (flexbox), measures and rasterises text with fontdue, handles focus and input, and produces an engine-agnostic draw list. A thin bones adapter turns that list into screen-space `gfx/*` and turns `input/*` into UI input. Game code only sets values and handles actions. The crate starts as a Rust guest library in `extensions/bones-module-game-ui` and contains nothing specific to this game.

## Rationale

- Shipped game UI in mainstream engines is retained, data-described, and bound to game state (Godot `Control` scenes, Unity UI Toolkit, Unreal UMG, RmlUi). Immediate-mode UI stays in tools and debug overlays.
- Data documents are what agents write most reliably, and a schema plus a headless `layout_dump` lets them check their own work without running the game.
- Separating the model from its front end means a layout language, or a native bones module, can replace the JSON/Rust front end later without changing screens or game code.
- A guest library has no wire contract to freeze. A cross-language bus contract waits for a second consumer.

## Rejected alternatives

- **Copy the removed `bones_module_game_ui` helper:** keeps hand-placed geometry and has no binding or data form.
- **bones' egui widget tree (ADR-048):** application look and behaviour, not game UI.
- **A full third-party UI framework:** RmlUi is a native C++ runtime outside the plain-cargo build; Slint is licensed and shaped for apps; Noesis and Coherent are commercial; bevy_ui is bound to Bevy's ECS.
- **A game-UI extension with its own bus contract now:** language-neutral, but it freezes a protocol with a single user and adds a message hop for every frame.
