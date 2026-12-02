# menu

The persistent navigation WASM component for Artificial Will. It owns startup,
pause, game-over, settings, and level-selection state while gameplay
extensions are loaded and unloaded around it.

Display preferences use a small versioned binary record. Invalid or unsupported
saved data falls back to 800×600 windowed mode.

Each screen is a [game-ui](../../vendor/bones/crates/bones-kernel/bones-module-game-ui/README.md) document in
[screens/](screens), all extending [screens/theme.json](screens/theme.json).
The menu shows them over `game-ui/*`; the module lays them out, draws them, and turns the mouse,
arrow/WASD keys, gamepad, Enter/Space, and Escape into actions; this extension
gives the actions meaning (`src/screens.rs`), sets the values the screens
show, and owns the screen flow. Escape during gameplay opens the pause menu.

Build from the parent extension workspace:

```sh
cargo build --release --target wasm32-wasip2
```
