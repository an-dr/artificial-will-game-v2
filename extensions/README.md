# extensions

One Cargo workspace containing the WASM extensions (game logic loaded by
[bones](../vendor/bones) at runtime) and their small shared
libraries: `game-messages`, [sprite-sheet](sprite-sheet) (sheet and pack
manifest parsing), [game-assets](game-assets) (the embedded third-party
packs), and [bones-module-game-ui](bones-module-game-ui) (declarative game UI: menus and HUDs as
documents). Sharing a workspace means one `target/`, so building
every extension is one command with a predictable output directory — no
per-extension build step, no copying `.wasm` files into place:

```sh
cargo build --release --target wasm32-wasip2
```

Output: `target/wasm32-wasip2/release/<name>.wasm` for every `cdylib` member
— exactly where the embedded game's development path looks for components.

Adding an extension: create a new crate here (`cdylib`, depends on
`bones-messages` from `../vendor/bones/crates/bones-messages` with its `guest`
feature, implements `bones_messages::guest::Guest`, and exports with
`bones_messages::guest::export!`), assign its
`package.metadata.artificial-will.dist-group` to `core` or `levels`, and add
it to this file's `[workspace] members`. [menu](menu) owns navigation and
session control, [level-one](level-one) owns the first level's game-core
setup plus destructible coin boxes, [level-two](level-two) owns the stone field
and its pursuing, damaging, two-hit slimes, [level-three](level-three) owns
the enemy-free White Harbour coast with its robot residents and spirit
visitors, and [will](will) owns the character,
session progression, combat requests, HUD, and confirmed-hit feedback.
