//! Our own composition root, embedding the bones kernel directly rather
//! than running the stock `bones` binary with a `bones.toml`: we know which
//! modules this game needs and bake them in as code.
//!
//! The game is native: the session (menus and lifecycle) and Will (the
//! player's rules and progression) are modules of this binary. Areas are
//! data in `areas/`, loaded by bones' area module, with an optional Luau
//! script each.

mod bus;
mod controls;
mod dash;
mod flash;
mod jump;
mod messages;
mod paths;
mod run;
mod session;
mod will;

use bones_kernel::area::Areas;
use bones_kernel::game_engine::GameEngine;
use bones_kernel::inspector::Inspector;
use bones_kernel::logging::Logger;
use bones_kernel::lua::{LuaHost, Permissions};
use bones_kernel::states::States;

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
    "states/*",
    "inspector",
    "inspector/*",
    "area/load",
    "area/unload",
    "area/clear-flags",
];

fn main() {
    if std::env::args().any(|arg| arg == "--check-areas") {
        std::process::exit(check_areas(&paths::content()));
    }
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

/// `--check-areas`: loads every area the way the game would, without a
/// window, and prints each one's problem. Exits 1 when any area fails.
fn check_areas(content: &paths::Content) -> i32 {
    let engine = game_engine();
    let results = Areas::new(&content.areas)
        .assets(&content.assets)
        .components(engine.component_service())
        .check();
    let mut failed = false;
    for (area, result) in &results {
        match result {
            Ok(()) => println!("ok    {area}"),
            Err(err) => {
                failed = true;
                println!("FAIL  {}: {err}", if area.is_empty() { "?" } else { area });
            }
        }
    }
    if results.is_empty() {
        println!("no areas in {}", content.areas.display());
        return 1;
    }
    i32::from(failed)
}

/// Adds the game's modules to `kernel`, in the order they depend on each
/// other. The end-to-end tests compose the same game without a window.
fn compose(kernel: bones_kernel::Kernel, content: &paths::Content) -> bones_kernel::Kernel {
    let lua = scripts(&content.areas);
    let control = lua.control();
    let mut areas = Areas::new(&content.areas)
        .assets(&content.assets)
        .controller(session::NAME)
        .follow(messages::WILL_ENTITY_ID)
        .scripts(control);
    if cfg!(debug_assertions) {
        // A debug build reloads an area when its files change.
        areas = areas.watch(0.5);
    }
    let mut engine = game_engine();
    if cfg!(debug_assertions) {
        // F4 shows what drives the entity under the cursor.
        engine = engine.inspector(Inspector::new());
    }
    kernel
        // The Lua host first: the area module starts and stops its guests.
        .module(lua)
        // The simulation, the state stack, gameplay behaviours, areas, and
        // the screens the session, Will, and area scripts show over game-ui/*.
        .game_engine(
            engine
                .states(States::new().controller(session::NAME))
                .areas(areas)
                .actions(controls::actions())
                .ui(),
        )
        .module(session::Session::new())
        .module(will::Will::new())
}

fn game_engine() -> GameEngine {
    GameEngine::new()
        .behaviour("dash", || Box::new(dash::Dash::default()))
        .expect("dash is registered once")
        .behaviour("run", || Box::new(run::Run::default()))
        .expect("run is registered once")
        .behaviour("jump", || Box::new(jump::Jump::default()))
        .expect("jump is registered once")
        .effect("flash", || Box::new(flash::Flash::default()))
        .expect("flash is registered once")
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
