# Technical debt

Known compromises, why each was made, and the change that removes it.

## Tilesets are extruded at load time

**Where:** `area::sheet::extrude_tiles`, applied by the area loader to a tileset with `extrude` (White Harbour's).

**What:** at non-integer window scales bones used to sample a texel outside a tile's source rectangle, so thin dark lines showed along tile edges whose atlas neighbour is transparent or a different tile. White Harbour re-lays its tileset with 2 px of each tile's own edge pixels around it, and its `.tmx` declares the matching `margin="2" spacing="4"`.

**Remove when:** bones now insets every source rectangle and rounds sprite corners to whole pixels (bones ADR-060). Once a screenshot of White Harbour at a fractional window scale shows no seams without extrusion, drop `extrude` from `area.json` and the `.tmx` attributes.

## Progress reset keeps area flags

**Where:** `ProgressReset` in `src/will.rs`; the area module's saved flags.

**What:** Settings → Reset progress clears Will's coins, experience, and saved place, but each area keeps its flags, so the White Harbour merchant does not pay again after a reset.

**Clean fix (bones upgrade):** an `area/clear-flags` message the session sends with a reset, clearing every area's flags.

## Sprite sheets in other layouts are still cut

**Where:** `SpriteSheet::cut_strip` and `shift_feet_to` in `area::sheet`.

**What:** an animation whose frames sit left to right in one row plays straight from the sheet with `SetSpriteSource` and a pivot. Any other layout is still copied into a strip at load, with its feet shifted by pixels. Every sheet the game ships uses rows, so this path is unused today.

**Clean fix (bones upgrade):** let `SetSpriteSource` take a rectangle per frame; then `cut_strip` and `shift_feet_to` go.
