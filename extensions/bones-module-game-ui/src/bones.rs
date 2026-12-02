//! The bones adapter: `input/*` in, screen-space `gfx/*` out.
//!
//! [`Screen`] wraps a [`Ui`] for one extension. It tracks the renderer's
//! logical canvas and window size (pointer events arrive in window pixels;
//! the UI works in canvas pixels), turns keyboard, mouse, and gamepad
//! messages into [`Input`], uploads glyph atlases as PNG sprites, and
//! republishes the whole screen as one draw batch per call.

use bones_messages::gfx::{ClearDrawBatch, DrawRect, DrawSprite, LoadSprite};
use bones_messages::input::{
    GamepadAxis, GamepadButtonDown, KeyDown, MouseDown, MouseMove, MouseUp,
};
use bones_messages::renderer::{DisplayChanged, LogicalCanvas};
use bones_messages::{DecodeMessage, EncodeMessage, Message};

use crate::paint::{DrawCommand, SpriteSource};
use crate::{AtlasImage, Input, Key, Ui};

/// Where a screen's glyph-atlas sprite ids start. Pick a range the game's own
/// sprites, and other screens, do not use: atlas `n` uses `first + n`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpriteIds {
    /// The first sprite id.
    pub first: u32,
}

/// Topic carrying a screen's `layout_dump` as UTF-8 text whenever it changes,
/// so tests, devtools, and agents can read what is on screen.
pub const FRAME_TOPIC: &str = "bones-module-game-ui/frame";

/// A stick past this deflection counts as a direction press.
const STICK_THRESHOLD: f32 = 0.5;

/// A [`Ui`] wired to the bones bus.
pub struct Screen {
    ui: Ui,
    ids: SpriteIds,
    canvas: (u32, u32),
    window: Option<(u32, u32)>,
    stick: (i8, i8),
    last_dump: String,
}

/// One encoded message: topic and payload.
pub type Outgoing = (&'static str, Vec<u8>);

impl Screen {
    /// Wraps `ui`; until the renderer reports its canvas, an 800×600 canvas is assumed.
    pub fn new(ui: Ui, ids: SpriteIds) -> Self {
        Self {
            ui,
            ids,
            canvas: (800, 600),
            window: None,
            stick: (0, 0),
            last_dump: String::new(),
        }
    }

    /// The wrapped screen.
    pub fn ui(&self) -> &Ui {
        &self.ui
    }

    /// The wrapped screen, to set values, load fonts, or swap documents.
    pub fn ui_mut(&mut self) -> &mut Ui {
        &mut self.ui
    }

    /// The logical canvas size the screen is laid out on.
    pub fn canvas(&self) -> (u32, u32) {
        self.canvas
    }

    /// Subscribes to every topic [`Screen::handle`] reads.
    pub fn subscribe() {
        use bones_messages::guest::bus;
        bus::subscribe::<KeyDown>();
        bus::subscribe::<MouseMove>();
        bus::subscribe::<MouseDown>();
        bus::subscribe::<MouseUp>();
        bus::subscribe::<GamepadButtonDown>();
        bus::subscribe::<GamepadAxis>();
        bus::subscribe::<LogicalCanvas>();
        bus::subscribe::<DisplayChanged>();
    }

    /// Reads one bus message: canvas and window sizes are tracked, input is
    /// fed to the screen. Returns whether the message was input or a size.
    pub fn handle(&mut self, topic: &str, sender: &str, payload: &[u8]) -> bool {
        match self.track_sizes(topic, sender, payload) {
            true => true,
            false => match self.input_for(topic, payload) {
                Some(input) => {
                    self.ui.input(input);
                    true
                }
                None => false,
            },
        }
    }

    /// Tracks the renderer's canvas and window size from `renderer/*`.
    pub fn track_sizes(&mut self, topic: &str, sender: &str, payload: &[u8]) -> bool {
        if sender != "renderer" {
            return false;
        }
        match topic {
            LogicalCanvas::TOPIC => {
                if let Ok(c) = LogicalCanvas::decode(payload) {
                    if c.width > 0 && c.height > 0 {
                        self.canvas = (c.width, c.height);
                    }
                }
                true
            }
            DisplayChanged::TOPIC => {
                if let Ok(d) = DisplayChanged::decode(payload) {
                    if d.width > 0 && d.height > 0 {
                        self.window = Some((d.width, d.height));
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// The UI input a bus message means, if any. Keys: arrows and WASD move,
    /// Enter and Space confirm, Escape is Back. Gamepad: D-pad and left stick
    /// move, South (A) confirms, East (B) is Back.
    pub fn input_for(&mut self, topic: &str, payload: &[u8]) -> Option<Input> {
        match topic {
            KeyDown::TOPIC => key_for(KeyDown::decode(payload).ok()?.key).map(Input::Key),
            GamepadButtonDown::TOPIC => {
                button_for(GamepadButtonDown::decode(payload).ok()?.button).map(Input::Key)
            }
            GamepadAxis::TOPIC => {
                let axis = GamepadAxis::decode(payload).ok()?;
                self.stick_input(axis.axis, axis.value)
            }
            MouseMove::TOPIC => {
                let m = MouseMove::decode(payload).ok()?;
                let (x, y) = self.to_canvas(m.x, m.y);
                Some(Input::PointerMove { x, y })
            }
            MouseDown::TOPIC => {
                let m = MouseDown::decode(payload).ok()?;
                let (x, y) = self.to_canvas(m.x, m.y);
                (m.button == 1).then_some(Input::PointerDown { x, y })
            }
            MouseUp::TOPIC => {
                let m = MouseUp::decode(payload).ok()?;
                let (x, y) = self.to_canvas(m.x, m.y);
                (m.button == 1).then_some(Input::PointerUp { x, y })
            }
            _ => None,
        }
    }

    /// A stick crossing the threshold presses a direction once.
    fn stick_input(&mut self, axis: &str, value: f32) -> Option<Input> {
        let dir = if value > STICK_THRESHOLD {
            1
        } else if value < -STICK_THRESHOLD {
            -1
        } else {
            0
        };
        let (slot, positive, negative) = match axis {
            "LeftX" => (&mut self.stick.0, Key::Right, Key::Left),
            "LeftY" => (&mut self.stick.1, Key::Down, Key::Up),
            _ => return None,
        };
        let previous = std::mem::replace(slot, dir);
        match (previous, dir) {
            (p, 1) if p != 1 => Some(Input::Key(positive)),
            (p, -1) if p != -1 => Some(Input::Key(negative)),
            _ => None,
        }
    }

    /// Window pixels to canvas pixels; screen-space UI stretches the canvas over the window.
    fn to_canvas(&self, x: f32, y: f32) -> (i32, i32) {
        let (cw, ch) = self.canvas;
        match self.window {
            Some((ww, wh)) => (
                (x * cw as f32 / ww as f32).floor() as i32,
                (y * ch as f32 / wh as f32).floor() as i32,
            ),
            None => (x.floor() as i32, y.floor() as i32),
        }
    }

    /// Actions sent since the last call.
    pub fn take_actions(&mut self) -> Vec<String> {
        self.ui.take_actions()
    }

    /// The messages one publish sends: new atlases, then a fresh draw batch,
    /// then the screen's text dump on [`FRAME_TOPIC`] when it changed.
    pub fn messages(&mut self) -> Vec<Outgoing> {
        let frame = self.ui.paint(self.canvas.0, self.canvas.1);
        let mut out = Vec::with_capacity(frame.commands.len() + 3);
        for atlas in self.ui.take_atlas_updates() {
            let png = encode_png(&atlas);
            out.push((
                LoadSprite::TOPIC,
                LoadSprite {
                    id: self.ids.first + atlas.atlas,
                    png_bytes: &png,
                }
                .encode(),
            ));
        }
        out.push((ClearDrawBatch::TOPIC, ClearDrawBatch.encode()));
        for command in frame.commands {
            out.push(match command {
                DrawCommand::Rect { rect, color } => (
                    DrawRect::TOPIC,
                    DrawRect {
                        x: rect.x,
                        y: rect.y,
                        w: rect.w,
                        h: rect.h,
                        filled: true,
                        color: (color[0], color[1], color[2], color[3]),
                        layer: frame.layer,
                        screen_space: true,
                    }
                    .encode(),
                ),
                DrawCommand::Sprite {
                    source,
                    src,
                    dst,
                    tint,
                } => (
                    DrawSprite::TOPIC,
                    DrawSprite {
                        id: match source {
                            SpriteSource::Atlas(n) => self.ids.first + n,
                            SpriteSource::Sprite(id) => id,
                        },
                        dst_x: dst.x,
                        dst_y: dst.y,
                        dst_w: dst.w,
                        dst_h: dst.h,
                        src_x: src.x,
                        src_y: src.y,
                        src_w: src.w,
                        src_h: src.h,
                        layer: frame.layer,
                        angle: 0.0,
                        flip_h: false,
                        flip_v: false,
                        tint: (tint[0], tint[1], tint[2], tint[3]),
                        screen_space: true,
                    }
                    .encode(),
                ),
            });
        }
        let dump = self.ui.layout_dump(self.canvas.0, self.canvas.1);
        if dump != self.last_dump {
            out.push((FRAME_TOPIC, dump.clone().into_bytes()));
            self.last_dump = dump;
        }
        out
    }

    /// Publishes the screen: new atlases, then the whole frame as this sender's draw batch.
    pub fn publish(&mut self) {
        use bones_messages::guest::bindings::bones::extension::host_api::publish;
        for (topic, payload) in self.messages() {
            publish(topic, &payload);
        }
    }

    /// Withdraws everything this sender drew.
    pub fn clear() {
        bones_messages::guest::bus::publish(&ClearDrawBatch);
    }
}

fn key_for(key: &str) -> Option<Key> {
    Some(match key {
        "Up" | "W" => Key::Up,
        "Down" | "S" => Key::Down,
        "Left" | "A" => Key::Left,
        "Right" | "D" => Key::Right,
        "Return" | "Enter" | "Space" | "Keypad Enter" => Key::Confirm,
        "Escape" => Key::Back,
        _ => return None,
    })
}

fn button_for(button: &str) -> Option<Key> {
    Some(match button {
        "DPadUp" => Key::Up,
        "DPadDown" => Key::Down,
        "DPadLeft" => Key::Left,
        "DPadRight" => Key::Right,
        "South" => Key::Confirm,
        "East" => Key::Back,
        _ => return None,
    })
}

fn encode_png(atlas: &AtlasImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, atlas.width, atlas.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("PNG header into memory");
    writer
        .write_image_data(&atlas.rgba)
        .expect("PNG data into memory");
    drop(writer);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen() -> Screen {
        let ui = Ui::from_json(
            r#"{ "back": "back", "root": { "type": "column", "children": [
                { "type": "button", "text": "Start", "action": "start", "width": 200, "height": 40 },
                { "type": "button", "text": "Quit", "action": "quit", "width": 200, "height": 40 }
            ] } }"#,
        )
        .unwrap();
        Screen::new(ui, SpriteIds { first: 9000 })
    }

    #[test]
    fn keys_navigate_confirm_and_go_back() {
        let mut s = screen();
        assert!(s.handle(KeyDown::TOPIC, "platform", &KeyDown { key: "S" }.encode()));
        assert!(s.handle(
            KeyDown::TOPIC,
            "platform",
            &KeyDown { key: "Return" }.encode()
        ));
        assert!(s.handle(
            KeyDown::TOPIC,
            "platform",
            &KeyDown { key: "Escape" }.encode()
        ));
        assert!(!s.handle(KeyDown::TOPIC, "platform", &KeyDown { key: "Q" }.encode()));
        assert_eq!(s.take_actions(), ["quit", "back"]);
    }

    #[test]
    fn gamepad_buttons_and_stick_edges_navigate() {
        let mut s = screen();
        let axis = |value| {
            GamepadAxis {
                id: 0,
                axis: "LeftY",
                value,
            }
            .encode()
        };
        s.handle(GamepadAxis::TOPIC, "platform", &axis(0.9));
        s.handle(GamepadAxis::TOPIC, "platform", &axis(1.0)); // still held: no second move
        let button = GamepadButtonDown {
            id: 0,
            button: "South",
        }
        .encode();
        s.handle(GamepadButtonDown::TOPIC, "platform", &button);
        assert_eq!(s.take_actions(), ["quit"]);
    }

    #[test]
    fn pointer_maps_window_pixels_to_the_canvas() {
        let mut s = screen();
        let canvas = LogicalCanvas {
            width: 400,
            height: 300,
        }
        .encode();
        let window = DisplayChanged {
            width: 800,
            height: 600,
        }
        .encode();
        assert!(s.handle(LogicalCanvas::TOPIC, "renderer", &canvas));
        assert!(s.handle(DisplayChanged::TOPIC, "renderer", &window));
        // "Quit" is at canvas y 40..80, so window y 100 maps to canvas y 50.
        let down = MouseDown {
            button: 1,
            x: 20.0,
            y: 100.0,
        }
        .encode();
        let up = MouseUp {
            button: 1,
            x: 20.0,
            y: 100.0,
        }
        .encode();
        s.handle(MouseDown::TOPIC, "platform", &down);
        s.handle(MouseUp::TOPIC, "platform", &up);
        assert_eq!(s.take_actions(), ["quit"]);
    }

    #[test]
    fn sizes_from_anyone_but_the_renderer_are_ignored() {
        let mut s = screen();
        let canvas = LogicalCanvas {
            width: 10,
            height: 10,
        }
        .encode();
        assert!(!s.track_sizes(LogicalCanvas::TOPIC, "rogue", &canvas));
        assert_eq!(s.canvas(), (800, 600));
    }

    #[test]
    fn publish_uploads_atlases_once_then_sends_a_screen_space_batch() {
        let mut s = screen();
        let first = s.messages();
        assert_eq!(first[0].0, LoadSprite::TOPIC);
        let load = LoadSprite::decode(&first[0].1).unwrap();
        assert_eq!(load.id, 9000);
        assert!(load.png_bytes.starts_with(b"\x89PNG"));
        let clear_at = first
            .iter()
            .position(|(t, _)| *t == ClearDrawBatch::TOPIC)
            .unwrap();
        assert_eq!(clear_at, 1);
        let sprites: Vec<_> = first
            .iter()
            .filter(|(t, _)| *t == DrawSprite::TOPIC)
            .map(|(_, p)| DrawSprite::decode(p).unwrap())
            .collect();
        assert!(!sprites.is_empty());
        assert!(sprites.iter().all(|d| d.screen_space && d.id == 9000));

        let dump = first
            .iter()
            .find(|(t, _)| *t == FRAME_TOPIC)
            .expect("first frame dumped");
        let text = String::from_utf8(dump.1.clone()).unwrap();
        assert!(text.contains(r#"button "Start" [action=start] focused"#), "{text}");

        let second = s.messages();
        assert_eq!(
            second[0].0,
            ClearDrawBatch::TOPIC,
            "no new glyphs, no re-upload"
        );
        assert!(
            second.iter().all(|(t, _)| *t != FRAME_TOPIC),
            "unchanged screen, no dump"
        );
    }
}
