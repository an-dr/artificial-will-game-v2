//! Declarative game UI: screens as data, values bound by name, actions out.
//!
//! See the crate README for the document format and a worked example. The
//! core here knows no engine. The `bones` feature adds the adapter that
//! turns a [`Frame`] into bones `gfx/*` messages and bones `input/*` into
//! [`Input`].

#[cfg(feature = "bones")]
pub mod bones;
mod fonts;
mod layout;
mod model;
mod paint;
mod ui;
mod value;

pub use fonts::AtlasImage;
pub use model::{
    Align, BoolOrBinding, Direction, Document, Edges, Justify, Kind, Length, Node, NumberOrBinding,
    Position, StateStyle, Style, TextAlign, Theme,
};
pub use paint::{Color, DrawCommand, Frame, ImageInfo, Rect, SpriteSource};
pub use ui::{Error, Input, Key, Ui};
pub use value::{record, Record, Value};

/// Parses a JSON document without creating a screen; the error names the JSON path at fault.
pub fn parse_document(json: &str) -> Result<Document, Error> {
    ui::parse_document(json)
}

/// The JSON Schema of documents, for editors and validators.
pub fn schema_json() -> String {
    let schema = schemars::schema_for!(Document);
    serde_json::to_string_pretty(&schema).expect("a schema serialises")
}

#[cfg(test)]
mod tests;
