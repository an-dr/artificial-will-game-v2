# Session and areas

How the menus, a play session, and areas fit together at run time. [architecture.md](../architecture.md) has the system view.

## Ownership

| Owner                              | Responsibility                                                                                         |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------ |
| session (native, `src/session.rs`) | Moving between states, display preferences, the area list, loading areas, and following transitions    |
| Will (native, `src/will.rs`)       | Will's body in each area, input, swings, interactions, damage, rewards, the HUD, and saved progression |
| bones area module                  | Reading an area folder, its map and entities, its actors, and its script                               |
| bones gameplay module              | Actor behaviour: chasing, attacks, hits, defeats                                                       |
| bones state stack                  | The states the game is in and what they pause                                                          |
| bones game-core                    | Simulation, rendering, and world reset                                                                 |

Only the session may load or unload areas (`Areas::controller`) and change states (`States::controller`).

## States and screens

The flow is a stack of states. The session pushes `settings` or `levels` over whatever is open and pops it to go back, so returning needs no memory of where it came from; starting a session or going home replaces the whole stack. Each state except `play` has a screen, and the session shows the top one's.

```mermaid
stateDiagram-v2
    [*] --> Start
    Start --> Settings
    Start --> LevelSelection: Start
    LevelSelection --> Gameplay: an area
    Gameplay --> Gameplay: area transition
    Gameplay --> Pause: Escape
    Gameplay --> GameOver: last life lost
    GameOver --> Start: Enter
    Pause --> Gameplay: Resume
    Pause --> Settings
    Pause --> LevelSelection
    Pause --> Start: Main Menu
    Settings --> Start: Back from startup
    Settings --> Pause: Back from pause
```

| State                | Pauses                                              |
| -------------------- | --------------------------------------------------- |
| `play`               | nothing                                             |
| `pause`              | the world, effects, and sound                       |
| `start`, `game-over` | the world; the last hit plays out under game over   |
| `levels`, `settings` | the world, beside whatever the states under them do |

Each screen is a game-ui document in `screens/`, extending `theme.json`. Level selection lists the areas the area module reports, in their `order`, as `levels.areas`; its buttons send `area:<index>`. Settings sends `fullscreen`, `resolution:<index>`, and `reset-progress`. Escape during gameplay, when no screen shows, is read by the session and opens pause.

## Session transitions

- **Start** (from level selection): reset the stack to `play`, unload the current area, reset game-core, publish `game/session-reset` (Will refills its lives), load the area.
- **Area loaded:** Will spawns its body at the area's spawn point, names itself the gameplay target, and shows the HUD.
- **Transition** (an area's `area/transition`): the session loads the named area while the session continues; lives, coins, and experience stay.
- **Stop** (Main Menu, or Enter on game over): unload the area, reset game-core, reset the stack to `start`. Will hides the HUD when the area unloads.
- **Defeat:** Will publishes `game/player-defeated`; the session pushes `game-over` without unloading, so the world stays visible.
- **Reset progress:** the session publishes `game/progress-reset` for Will and `area/clear-flags` for the areas.

The stack pauses game-core, gameplay, and effects itself; Will hears `states/changed` and, when the world pauses, saves its place and lets go of held keys.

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
