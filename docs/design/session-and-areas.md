# Session and areas

How the menus, a play session, and areas fit together at run time. [architecture.md](../architecture.md) has the system view.

## Ownership

| Owner | Responsibility |
| --- | --- |
| session (native, `src/session.rs`) | Screen state, navigation, display preferences, the area list, pause, game over, loading areas, and following transitions |
| Will (native, `src/will.rs`) | Will's body in each area, input, swings, interactions, damage, rewards, the HUD, and saved progression |
| bones area module | Reading an area folder, its map and entities, its actors, and its script |
| bones gameplay module | Actor behaviour: chasing, attacks, hits, defeats |
| bones game-core | Simulation, rendering, pause, and world reset |

Only the session may load or unload areas (`Areas::controller`).

## Screens

```mermaid
stateDiagram-v2
    [*] --> Start
    Start --> Settings
    Start --> Controls
    Controls --> Start: Back from startup
    Start --> LevelSelection: Start
    LevelSelection --> Gameplay: an area
    Gameplay --> Gameplay: area transition
    Gameplay --> Pause: Escape
    Gameplay --> GameOver: last life lost
    GameOver --> Start: Enter
    Pause --> Gameplay: Resume
    Pause --> Settings
    Pause --> Controls
    Pause --> LevelSelection
    Pause --> Start: Main Menu
    Settings --> Start: Back from startup
    Settings --> Pause: Back from pause
```

Each screen is a game-ui document in `screens/`, extending `theme.json`. Level selection lists the areas the area module reports, in their `order`, as `levels.areas`; its buttons send `area:<index>`. Settings sends `fullscreen`, `resolution:<index>`, `volume:<bus>:<level>` from its Master, Music, and Effects sliders, and `reset-progress`; the session turns a volume into `audio/set-bus` and shows the mixer's `audio/bus` reports as `audio.<bus>`, so the audio module, which keeps the volumes between runs, stays the one owner. Controls lists the bindings and only goes Back. Escape during gameplay, when no screen shows, is read by the session and opens pause.

## Session transitions

- **Start** (from level selection): pause, unload the current area, reset game-core, publish `game/session-reset` (Will refills its lives), load the area, unpause.
- **Area loaded:** Will spawns its body at the area's spawn point, names itself the gameplay target, and shows the HUD.
- **Transition** (an area's `area/transition`): the session loads the named area while the session continues; lives, coins, and experience stay.
- **Stop** (Main Menu, or Enter on game over): pause, unload the area, reset game-core. Will hides the HUD when the area unloads.
- **Defeat:** Will publishes `game/player-defeated`; the session pauses behind the game-over screen without unloading, so the world stays visible.

Pause publishes `game/pause-changed` for Will, `SetPaused` for game-core, and `gameplay/pause` for actors.

Holding Left Shift or the gamepad's left shoulder while moving makes Will run. The game supplies the run behavior; the engine invokes it from the player's named component.

J or gamepad East starts Will's six-frame jump. Its rise is in the sprite frames: the logical body stays on the ground, and a shadow changes size as Will rises and lands. While airborne, Will ignores collision layer 2, reserved for low obstacles and holes; other collisions remain active. Attacks cannot begin during a jump.

## Saved data

Both records go through bones persistence, one file per module.

- The session stores display preferences: a versioned record of resolution and fullscreen. A missing, corrupt, or unsupported record falls back to defaults.
- Will stores progression: a versioned record of experience and coins, restored at start and cleared by Reset progress.

## Distribution

```text
dist/
├── artificial-will[.exe]
├── areas/
│   ├── grass-field/
│   ├── ruins/
│   └── white-harbour/
└── assets/
```

The executable reads `areas/` and `assets/` beside itself when `areas/` exists there, and the repository's folders otherwise.
