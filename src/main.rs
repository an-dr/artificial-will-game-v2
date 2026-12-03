//! Our own composition root, embedding the bones kernel directly rather
//! than running the stock `bones` binary with a `bones.toml`: we know which
//! modules this game needs and bake them in as code.
//!
//! The game is native: the session (menus and lifecycle) and Will (the
//! player's rules and progression) are modules of this binary. Areas are
//! data in `areas/`, loaded by bones' area module, with an optional Luau
//! script each.

mod bus;
mod messages;
mod paths;
mod session;
mod will;

use bones_kernel::area::Areas;
use bones_kernel::game_engine::GameEngine;
use bones_kernel::logging::Logger;
use bones_kernel::lua::{LuaHost, Permissions};

/// What an area script may not touch: the engine's world and window, saves,
/// and the game's own lifecycle. Scripts act through the area API
/// (`area/*`) and may show screens through `game-ui/*`.
const SCRIPT_DENIED: &[&str] = &[
    "game-core/*",
    "gameplay/*",
    "gfx/*",
    "renderer/*",
    "window/*",
    "persistence",
    "persistence/*",
    "extension-control/*",
    "game/*",
    "area/load",
    "area/unload",
];

fn main() {
    if let Err(err) = run() {
        eprintln!("fatal: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    // `.window` brings its renderer with it (bones 6).
    let kernel = bones_kernel::Kernel::new().window("Artificial Will", 800, 600);
    compose(kernel, &paths::content())
        // BONES_OFFSCREEN renders into memory (headless screenshots);
        // BONES_DEVTOOLS_PORT opens the devtools channel for inspection.
        .offscreen_from_env("BONES_OFFSCREEN")
        .devtools_from_env("BONES_DEVTOOLS_PORT")
        .run()
        .map_err(|err| err.to_string())
}

/// Adds the game's modules to `kernel`, in the order they depend on each
/// other. The end-to-end tests compose the same game without a window.
fn compose(kernel: bones_kernel::Kernel, content: &paths::Content) -> bones_kernel::Kernel {
    let lua = scripts(&content.areas);
    let control = lua.control();
    kernel
        // The Lua host first: the area module starts and stops its guests.
        .module(lua)
        // The simulation, gameplay behaviours, areas, and the screens the
        // session, Will, and area scripts show over game-ui/*.
        .game_engine(
            GameEngine::new()
                .areas(
                    Areas::new(&content.areas)
                        .assets(&content.assets)
                        .controller(session::NAME)
                        .follow(messages::WILL_ENTITY_ID)
                        .scripts(control),
                )
                .ui(),
        )
        .module(session::Session::new())
        .module(will::Will::new())
}

/// The Lua host for area scripts: each area folder with an `init.lua` is a
/// guest, started only while its area is loaded, and kept to the area API.
fn scripts(areas: &std::path::Path) -> LuaHost {
    let mut host = LuaHost::new(Logger::default())
        .guests_dir(areas)
        .startup(Vec::<String>::new());
    let folders = std::fs::read_dir(areas).into_iter().flatten().flatten();
    for name in folders.filter_map(|entry| entry.file_name().into_string().ok()) {
        host = host.permissions(name, Permissions::deny(SCRIPT_DENIED.iter().copied()));
    }
    host
}

#[cfg(test)]
mod tests;
