# Architecture

Artificial Will v2 keeps the original game's level and character behavior
while replacing its hand-rolled C++ engine with bones. Native modules own
platform access and reusable 2D facilities; separate WASM components own the
level and character rules.

The planned move to a native always-loaded core with data-driven levels is in
[roadmap.md](roadmap.md).

## System boundary

```mermaid
flowchart LR
    Platform["bones platform<br/>window + input + tick"] -->|"input/* + core/tick"| Menu
    Platform -->|"input/* + core/tick"| Will
    Menu["menu.wasm<br/>navigation + settings + sessions"] -->|"load / unload"| Manager["bones extension manager"]
    Menu -->|"screen-space gfx + display"| Renderer
    Menu -->|"pause / reset commands"| GameCore
    Menu -->|"pause / session-reset signals"| Will
    Manager --> Level["selected level.wasm<br/>TMX + entities + camera setup"]
    Manager --> Will
    Level["selected level.wasm<br/>TMX + entities + camera setup"] -->|"typed game-core operations"| GameCore
    GameCore -->|"authoritative transforms + contacts"| Level
    GameCore -->|"authoritative Will transform"| Will
    Will["will.wasm<br/>character + combat + progression + HUD"] -->|"typed game-core operations"| GameCore
    Will -->|"attack request"| Level
    Level -->|"damage + hit + reward"| Will
    Will -->|"defeat"| Menu
    Will -->|"screen-space HUD"| Renderer
    GameCore["bones game-core<br/>ECS + retro physics + tilemap + camera"] -->|"gfx batches"| Renderer
    Renderer["bones renderer"] --> Window["SDL3 window"]
    Platform --> Renderer
```

The root `game` binary embeds the bones runner, renderer, and game-core
modules. It starts only `menu`; the menu is the sole authorized runtime
extension controller and loads the selected level plus `will` after selection.
Returning home unloads both and resets game-core, while Escape pauses the
native simulation and Will's own behavior without destroying the session.
Each gameplay component embeds its own TMX or image bytes, so runtime behavior
does not depend on a working directory or loose asset paths.

## Engine and game ownership

Bones owns entity storage, the retro physics world, tilemap rendering, sprite
animation timing, scaled and mirrored presentation, and clamped smooth camera
follow. The port added the generally reusable `SetSprite`, camera-smoothing,
and four/eight-direction `ObjectFacing` capabilities to bones; presentation
wire compatibility and behavior are documented in the engine's ADR-023.

Each level component owns its TMX, tileset, entities, camera setup, and target
health through game-core operations. Level One preserves the original grass
field and pushable boxes; boxes track their authoritative moved positions,
break in one hit, and award deterministic coins. Level Two supplies mixed
grass and broken-stone ruins, illustrated fixed rock obstacles, and
idle-animated slime colliders. Slimes proactively pursue Will inside a bounded
awareness radius, stop at melee range, and deal damage once at the strike point
of a visible attack animation rather than on contact. Escaping the strike range
or hurting the slime during wind-up cancels that impact; a cooldown separates
attacks. Slimes take two hits and award XP only on death. Dead entities leave
targeting, motion, and attack behavior before their idempotent game-core
despawn is published.

The `will` component owns character assets and spawning, held controls, the
idle/walk/attack/hurt state machine, three session lives, damage invulnerability,
coins, XP, derived level, and defeat signaling. It builds each melee request
from game-core's latest authoritative Will transform; the active level selects
at most one nearest target in the directional lane and confirms the result.
Will shows a compact HUD as a game-ui screen bound to its stats. Damage alternates the character sprite's tint between red and
white while knockback runs; enemy damage feedback stays within each enemy's
own Hurt animation instead of adding detached world-space markers. Its
bindings are isolated from pure state modules, and it uses bones
`ObjectFacing` in cardinal mode to preserve v1 presentation behavior.
Switching animation or tint changes presentation in place and never replaces
Will's transform or collider.

The persistent `menu` component owns start, pause, settings, and level-selection
screens as game-ui documents and gives their actions meaning; navigation
state and the screen flow stay in the menu. It queries display modes from the native host,
applies resolution and fullscreen changes through typed renderer messages,
and stores a strict versioned preference record through bones persistence.
It also consumes Will's authenticated defeat event, pauses the world behind a
game-over screen, and waits for Enter. Returning to the main screen then uses
the normal transactional session teardown: pause, unload Will and the level,
and reset game-core.

## Game UI

Menus and the HUD are written as data, not drawing code, and run in the bones
[game-ui module](../vendor/bones/crates/bones-kernel/bones-module-game-ui/README.md)
that `src/main.rs` registers.

- **Screens are documents.** Each screen is a JSON document: a tree of
  flexbox containers and widgets with a theme, values bound by name, and
  actions as strings. The menu's screens extend `screens/theme.json`, which
  it shows once as `theme`; Will's HUD is `screens/hud.json`.
- **Owners talk to the module over the bus.** The menu and Will show
  documents with `game-ui/show`, set the values they bind with
  `game-ui/set`, and give meaning to the `game-ui/action` strings their
  buttons send. They link no UI code.
- **One owner for all screens.** The module stacks screens by layer, so the
  menus cover the HUD, and gives keyboard, mouse, and gamepad input to the
  top screen only. It removes an extension's screens when the extension stops.
- **Drawn above the scene.** The module draws through the renderer's
  shared draw-target. The UI keeps the logical canvas's scale and fills the
  window.
- **Readable without pixels.** Every change publishes the layout of all
  screens on `game-ui/frame`, which end-to-end tests and agents read. The
  module also runs headless.

Why this shape:

- Bones' own `ui` module is egui, built for application UI in the desktop's
  look; game menus and HUDs need focus navigation, gamepad input, and a
  game's own styling.
- Screens written as data can be added and checked without drawing code,
  by people and agents, the way established engines author game UI.
- An earlier version compiled the UI into each extension as a library. Each
  guest then kept its own fonts and atlases, layering was by convention, and
  nothing arbitrated input, so the UI became one module.
- The module is generic and lives in the vendored bones (`feature/game-ui`
  branch), so the next bones game starts with it.

Known limits: a key takes a few frames to change a screen (game-ui routes
it, the owner acts, game-ui shows the next screen); images in documents are
not drawn yet.

## Fidelity to v1

Level one is a 16×16 Tiled map using the original 64-pixel grass tiles and the
same six non-default cells. Will and the three pushable boxes retain their
original drawn sizes, hitboxes, and starting positions. Movement remains 160
pixels per second on each axis without diagonal normalization.

Will chooses facing from the dominant movement axis, mirrors the side sheet
only when facing right, and uses the original five-frame 8 fps idle/walk
animations. Space starts the original two-frame visual attack on a press edge;
movement continues and facing freezes until it finishes. Combat, lives,
session progression, destructible rewards, hostile slime pursuit, and the HUD
are deliberate v2 gameplay additions layered on that original presentation;
audio, equipment, shops, randomized loot, ranged attacks, and persistent
cross-session progression remain out of scope.

## Assets and packaging

The repository-level `assets/` directory separates our art from licensed
third-party packs. `assets/william/` holds Will's TV-robot sprite sheet (PNG
plus its JSON frame description and the generator script) and `assets/box.png`
is our own. Each third-party pack lives in
`assets/third-party/<pack>/`: `upstream/` keeps the pack exactly as
downloaded, and the sibling `pack.json` records its name, author, source, and
license and gives every asset the game uses a stable id, with frame data for
animated sheets. The `game-assets` crate embeds those manifests and only the
files they name; levels ask it for assets by id, never by upstream path.

Sheets are read by the `sprite-sheet` crate, which parses the frame
description and cuts each animation into the single-row strip bones can play.
It is shaped to move into `vendor/bones/shared/` once bones draws source
rectangles itself; `TECHDEBT.md` records that upgrade.

`cargo build` also builds the WASM workspace. `cargo xtask dist` selects the
workspace's current `cdylib` targets and validated distribution groups from
Cargo metadata. It produces the executable with
`extensions/core/menu.wasm`, `extensions/core/will.wasm`,
`extensions/levels/level_one.wasm`, and
`extensions/levels/level_two.wasm`, preventing removed, stale, or ungrouped
artifacts from leaking into a distribution or unrelated executable
directories from entering extension discovery.
