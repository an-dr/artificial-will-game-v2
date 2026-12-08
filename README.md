# artificial-will-game-v2

[![Powered by bones](https://img.shields.io/badge/powered%20by-bones-e8e2d4?labelColor=2b2b2b)](https://github.com/an-dr/bones) [![AI Level 3](https://ai-level.dev/badge/standard/3.svg)](https://ai-level.dev/level-3)

A 2D top-down game about Will, a TV-head robot, fighting his way through grass fields and overgrown ruins and wandering a peaceful harbour town.

![Will on the white-stone plaza of White Harbour, with the Merchant and Gardener robots, flower pots, houses, and trees around him](docs/README/white-harbour.png)

## Why

This is a from-scratch reimplementation of [artificial-will-game](https://github.com/an-dr/artificial-will-game). The original runs on a hand-rolled C++/SDL2/EnTT engine; v2 runs on [bones](https://github.com/an-dr/bones): one native executable composed of bones modules, with areas written as data and scripted in Luau where the data is not enough.

## Installation

```sh
git clone --recurse-submodules https://github.com/an-dr/artificial-will-game-v2
cd artificial-will-game-v2
```

[rust-toolchain.toml](rust-toolchain.toml) pins the Rust version; rustup installs it on the first `cargo` command.

If the repository is already cloned, fetch the submodules with `git submodule update --init --recursive`.

Bones builds SDL3 from source, so it also needs a C toolchain and CMake; see [the bones README](vendor/bones/README.md). If CMake cannot find a generator, use the platform's compiler environment and set `CMAKE_GENERATOR=Ninja`, or point it at another installed generator.

On a machine with little memory, the linker can run out of it while building bones (`LNK1102` on Windows). Limit parallel jobs with `CARGO_BUILD_JOBS=2`.

## Quickstart

```sh
cargo run --release
```

Pick **Start** in the menu, then an area, to play. Once Will has been somewhere, **Continue** returns him to where he last stood.

## Controls

- Mouse or arrow keys/WASD navigate menus; Enter or Space activates the selected item.
- WASD, arrow keys, the D-pad, or the left stick move Will at 160 pixels per second on each axis.
- Hold Left Shift or the gamepad's left shoulder while moving to run.
- Space or gamepad South (A) jumps.
- J, K, or gamepad West (X) swings once in the facing direction and hits only the nearest box or slime in that lane.
- E or gamepad North (Y) talks to the resident Will faces, or uses the spawn pad.
- Escape or Start pauses play; press it again to resume.
- F3 shows collider outlines.

The bindings are one table in [src/controls.rs](src/controls.rs); **Controls** in the start and pause menus lists them.

## Features

- Will has idle, walk, attack, and hurt animations for each of four directions, all from one sprite sheet. He keeps moving during an attack, but his facing stays fixed until its four frames finish.
- Three lives per session, a short invulnerability window after damage, and a HUD with lives, level, total XP, level progress, and coins.
- The Grass Field keeps the original grass map with pushable boxes; each box breaks in one hit and drops a fixed coin reward.
- The Ruins are an overgrown ruin with broken-stone ground, rock obstacles, and six slimes. Slimes chase Will inside their awareness radius, stop short of contact, and deal damage only when their visible attack reaches its strike frame. The wind-up can be escaped or interrupted; touching a slime alone is harmless.
- Slimes take two hits and give one XP each; every three XP raises Will's level. Coins, XP, and where Will stands are saved between runs; Settings → Reset progress clears them. Lives refill with every new session.
- Hits shake the camera and throw sparks; damage to Will briefly flashes the screen white, and each area opens out of black.
- White Harbour is a coastal town with no enemies: sand, a promenade plaza, sea, white houses, a lighthouse, a pier, and an animated spawn pad. Four robot residents (Merchant, Gardener, Radio, Scrap) stand in Will's way; six translucent spirit visitors, people and animals, let him walk through them. Talking to a resident opens a dialogue, the Merchant pays a first-time visitor once, ever, and the spawn pad carries Will to the Ruins.
- Losing the last life pauses the world on a game-over screen; Enter returns to the main screen.
- Each area loops its own music, and jumps, swings, hits, coins, defeats, and talking have sounds. Settings has Master, Music, and Effects volume sliders, kept between runs.
- A minimap in the top-right corner shows the area around Will, and the camera leads a little ahead of where he walks.
- Gold coins float in the Grass Field and the Ruins; each one is collected once, ever.

## Checking areas

```sh
cargo run --release -- --check-areas
```

loads every area in `areas/` without a window and prints each one's problem; it exits 1 if any fails. A debug build (`cargo run`) reloads the area you are in when one of its files changes.

## Configuration

The game reads two environment variables, both for inspecting or automating it:

- `BONES_OFFSCREEN=1` renders into memory with no visible window.
- `BONES_DEVTOOLS_PORT=<port>` opens the bones devtools channel on `127.0.0.1:<port>`: recorded messages, logs, `GET /screenshot`, `GET /frame`, pausing and stepping, and `POST /publish` to inject input. See [the devtools README](vendor/bones/crates/bones-kernel/bones-module-devtools/README.md).

Display preferences (fullscreen, resolution) and volumes are set in the in-game Settings menu and saved between runs.

The sounds in `assets/sounds/` and the coin in `assets/sprites/` are synthesised by the `generate.py` beside them; run it to change and rewrite them.

## Documentation

- [docs/concept/](docs/concept/README.md): the game concept — pitch, world and lore, gameplay, and characters. The game grows from it; read it first.
- [docs/architecture.md](docs/architecture.md): system boundaries, the native modules, areas, and assets and packaging.
- [docs/design/session-and-areas.md](docs/design/session-and-areas.md): screens, session transitions, saved data, and the shipped layout.
- [docs/roadmap.md](docs/roadmap.md): how the architecture moved to a native core with data-driven areas, and what is left.
- [TECHDEBT.md](TECHDEBT.md): known compromises, such as sprite-sheet re-cutting, and the bones upgrades that remove them.

## Repository map

- `src/` and `Cargo.toml`: the game binary `artificial-will`. `src/main.rs` composes the bones kernel (one path dependency, `bones-kernel`) with the game's two native modules, `session` (menus and flow) and `will` (the player). Its `[workspace]` excludes `vendor/bones`, because `vendor/bones/crates/bones-messages` is a self-isolated workspace nested inside this repository.
- `areas/`: one folder per area, read at run time by the bones area module. `area.json` names the Tiled map, sprites, prefabs, and placed entities; `init.lua` is an optional script on the versioned area API. See [the area module README](vendor/bones/crates/bones-kernel/bones-module-game-engine/area/README.md).
- `screens/`: the menu and HUD documents for the bones game-ui module.
- `assets/`: our own art in `william/`, `box.png`, and `robot_game_assets/` (procedural placeholder biomes and characters), and licensed packs in `third-party/<pack>/`. Each pack sits byte-for-byte under `upstream/` with our `pack.json` beside it, which records author, source, and license and gives every asset the game uses a stable id.
- `xtask/`: a Rust program that assembles a self-contained `dist/`.
- `vendor/bones/`: the engine, a git submodule. Patches to it are committed inside that checkout and pushed upstream deliberately.

## Development

```sh
cargo test
```

The tests include end-to-end runs of the whole composition, headless: menus, combat, the White Harbour script, and progression across sessions.

`cargo run` reads `areas/` and `assets/` from the repository, so an edited area shows the next time it is entered. For a standalone folder, to hand a build to someone or to test the shipped layout, run:

```sh
cargo xtask dist
```

It builds the game in release mode and writes `dist/artificial-will(.exe)` with `dist/areas/` and `dist/assets/` beside it. Copy `dist/` anywhere and run it as is. An area folder written for the same area API can be added to `dist/areas/` and appears in level selection.

## License

GNU General Public License v3.0; see [LICENSE](LICENSE). Third-party art keeps its own license, recorded in each `assets/third-party/<pack>/pack.json`.

## Status

In active development.
