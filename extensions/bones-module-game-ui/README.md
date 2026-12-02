# bones-module-game-ui

Declarative game UI for bones: menus, HUDs, and dialogs described as data, laid out with flexbox, drawn in screen space through `gfx/*`, and driven by keyboard, mouse, or gamepad.

A screen is a **document**: a tree of nodes in JSON, or the same tree built in Rust. The game sets named **values** (`player.lives = 3`) and receives **actions** (`"start"`, `"level:2"`). It never writes coordinates and never draws.

This crate is built inside Artificial Will and shaped to move into bones. Nothing in it knows about this game.

## Quick start

```rust
use bones_module_game_ui::{Ui, Input, Key};

const PAUSE: &str = r##"{
  "root": {
    "type": "column", "align_items": "center", "justify": "center",
    "width": "100%", "height": "100%", "gap": 12,
    "children": [
      { "type": "label", "text": "PAUSED", "size": 40 },
      { "type": "button", "text": "Resume", "action": "resume" },
      { "type": "button", "text": "Quit", "action": "quit" }
    ]
  }
}"##;

let mut ui = Ui::from_json(PAUSE)?;        // errors name the JSON path at fault
ui.input(Input::Key(Key::Down));           // focus moves to "Quit"
ui.input(Input::Key(Key::Confirm));
assert_eq!(ui.take_actions(), ["quit"]);
let frame = ui.paint(800, 600);            // draw list for the adapter
```

In a bones extension, the [adapter](#bones-adapter) feeds `input/*` in and publishes `gfx/*` out, so an extension only loads documents, sets values, and handles actions.

## Document

```json
{
  "theme": { "...": "optional, see Theme" },
  "styles": { "name": { "...": "reusable style fields" } },
  "back": "action sent by Escape / gamepad B, optional",
  "layer": 200,
  "root": { "type": "column", "children": [] }
}
```

- `root` is laid out against the whole canvas. A document without one is theme-only, for sharing (see [Theme](#theme)).
- `layer` is the `gfx` layer everything is drawn on (default `200`). Nodes are painted in tree order within it, so a child always draws over its parent.
- `back` names the action that Back (`Escape`, gamepad B) sends from anywhere on the screen.

The JSON Schema for documents is `bones_module_game_ui::schema_json()`. Write it to a file and point an editor or validator at it.

## Nodes

Every node has `"type"` and any of the [common fields](#common-fields).

| Type | Fields | What it is |
| --- | --- | --- |
| `column` | `children` | Children top to bottom |
| `row` | `children` | Children left to right |
| `stack` | `children` | Children on top of each other, each filling the stack. Use for backgrounds and overlays. |
| `label` | `text` | Text. Supports [bindings](#bindings). |
| `button` | `text`, `action`, `disabled` | Focusable; sends `action` when activated |
| `bar` | `value`, `max`, `fill` | Progress or health bar; `fill` is the filled part's colour |
| `image` | `image`, `src` | A registered image (`ui.register_image`), optionally a source rectangle `[x, y, w, h]` |
| `spacer` | — | Empty space. Give it `grow: 1` to push siblings apart. |
| `list` | `items`, `template`, `direction` | Repeats `template` for every record of the list value `items` (`"column"` or `"row"`) |

### Common fields

Layout follows CSS flexbox (implemented by [taffy](https://github.com/DioxusLabs/taffy)). Sizes are pixels in the logical canvas, a percentage string (`"50%"`), or `"auto"`.

| Field | Values | Default |
| --- | --- | --- |
| `id` | string; names the node in `layout_dump` and for `ui.focus(id)` | — |
| `class` | name of an entry in `styles`, applied before the node's own fields | — |
| `visible` | `true`, `false`, or a binding name holding a bool | `true` |
| `width`, `height`, `min_width`, `min_height`, `max_width`, `max_height` | size | `auto` |
| `padding`, `margin` | `n`, `[vertical, horizontal]`, or `[top, right, bottom, left]` | `0` |
| `gap` | pixels between children | `0` |
| `grow`, `shrink` | flex factors | `0`, `1` |
| `align_items` | `start`, `center`, `end`, `stretch` | `stretch` |
| `align_self` | same, for this node in its parent | parent's |
| `justify` | `start`, `center`, `end`, `space_between`, `space_around`, `space_evenly` | `start` |
| `position` | `relative`, `absolute` (taken out of the flow, placed by `left`/`top`/`right`/`bottom`) | `relative` |
| `left`, `top`, `right`, `bottom` | size | — |
| `background` | colour | none |
| `border_color`, `border_width` | colour, pixels | none, `0` |
| `color` | text colour | theme `text` |
| `size` | text size in pixels | theme `text_size` |
| `font` | name of a loaded font | `default` |
| `text_align` | `left`, `center`, `right` | `left` (`center` in buttons) |
| `focused`, `pressed`, `disabled_style` | object with `background`, `border_color`, `border_width`, `color`; replaces those fields in that state | — |

Colours are `"#rrggbb"`, `"#rrggbbaa"`, or the name of a theme colour.

## Theme

```json
"theme": {
  "colors": { "panel": "#081018e0", "accent": "#68dae8", "text": "#ffffff" },
  "text_size": 18,
  "button": { "background": "panel", "padding": [8, 16], "focused": { "background": "accent" } }
}
```

- `colors` names colours used anywhere in the document.
- `text` and `text_size` are the defaults for every text.
- `button`, `label`, and `bar` are default styles for every node of that type, applied before `class` and the node's own fields.
- Screens share a theme through a theme-only document: `doc.inherit(&theme)` takes the colours, settings, and `styles` the screen does not set itself.
- `ui.set_document(doc)` swaps screens on the same `Ui`; values, fonts, and images stay, and focus returns to the first button.

## Bindings

The game sets values; the document refers to them by name.

```rust
ui.set("player.lives", 3);
ui.set("player.xp", 40.0);
ui.set("menu.can_resume", false);
ui.set_list("settings.resolutions", vec![
    bones_module_game_ui::record([("label", "1280 x 720".into()), ("current", true.into())]),
]);
```

| Where | Syntax | Example |
| --- | --- | --- |
| Text (`text`) | `{name}` inside the string; `{{` and `}}` for literal braces | `"LIVES {player.lives}"` |
| Numbers (`value`, `max`) | a number, or a binding name | `"value": "player.xp", "max": 100` |
| Bools (`visible`, `disabled`) | `true`, `false`, or a binding name | `"visible": "menu.can_resume"` |
| Actions (`action`) | `{name}` inside the string | `"action": "resolution:{index}"` |
| Inside a `list` template | `{item.field}` and `{index}` | `"text": "{item.label}"` |

- A value can be set at any time; the next `paint` shows it.
- A binding the game never set renders as empty text, `0`, or `false`, and `ui.diagnostics()` names it.

## Actions and input

```rust
ui.input(Input::Key(Key::Up));                  // Up, Down, Left, Right, Confirm, Back
ui.input(Input::PointerMove { x: 120, y: 80 });
ui.input(Input::PointerDown { x: 120, y: 80 });
ui.input(Input::PointerUp { x: 120, y: 80 });
for action in ui.take_actions() { /* match on the action string */ }
```

- Direction keys move focus to the nearest enabled, visible button in that direction. Hovering a button focuses it.
- Confirm activates the focused button. A click activates the button that is under the pointer at both press and release.
- Back sends the document's `back` action.
- The first button gets focus when a document loads. `ui.focus("id")` moves focus explicitly. Focus survives `set` and `set_list`.
- Coordinates are in the logical canvas, the same space as `gfx/*` and `input/mouse-*`.

## Fonts and images

- A default font is embedded ([Hack](fonts/Hack-LICENSE.txt), MIT). `ui.load_font("title", ttf_bytes)` adds another, and `"font": "title"` uses it. Pixel fonts work: give them their native `size`.
- Glyphs are rasterised into an atlas on first use ([fontdue](https://github.com/mooman219/fontdue)). Layout uses the font's real metrics, so text never overflows its measured box.
- `ui.register_image("coin", ImageInfo { sprite: 42, width: 16, height: 16 })` makes a sprite loaded by the game available as `"image": "coin"`.

## Checking a screen without the game

```rust
let dump = ui.layout_dump(800, 600);
assert!(dump.contains(r#"button "Resume" [action=resume] focused"#));
```

`layout_dump` returns one line per visible node: its type, id, text, rectangle, state, and action. That lets tests, and agents, verify a screen headless. `ui.diagnostics()` lists unknown bindings, unknown classes or fonts, and unknown images.

## Bones adapter

With the `bones` feature, `bones_module_game_ui::bones::Screen` wraps a `Ui` for a bones extension:

```rust
use bones_module_game_ui::bones::{Screen, SpriteIds};

// in init:
Screen::subscribe();                        // input/*, renderer/logical-canvas, renderer/display-changed
let mut screen = Screen::new(ui, SpriteIds { first: 0x6d65_0000 });
// in on_message:
screen.handle(&topic, &sender, &payload);   // tracks canvas and window sizes, feeds input
for action in screen.take_actions() { /* ... */ }
// in on_tick:
screen.publish();                           // new glyph atlases, then gfx/clear-draw-batch and the draws
```

- Draws go out as screen-space `gfx/draw-rect` and `gfx/draw-sprite` on the document's layer.
- Atlas sprites use ids from `SpriteIds::first` upward. Pick a range that the game's own sprites, and other screens, don't use.
- Each publish also sends the screen's `layout_dump` text on `game-ui/frame` (`bones_module_game_ui::bones::FRAME_TOPIC`) when it changed, so tests, devtools, and agents can read what is on screen.
- `screen.track_sizes(...)` alone keeps canvas and window sizes current for a screen that takes no input, such as a HUD.
- Keys: arrows and WASD move, Enter and Space confirm, Escape is Back. Gamepad: D-pad and left stick move, A confirms, B is Back.

## Not yet

Animation and transitions, rich text, text input, scrolling, localisation, and a layout language. A layout language can compile to the same document model.
