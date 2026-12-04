//! Will's save: the progression, and where Will last stood, for Continue.

use super::combat_state::Progress;

/// An area and a point in it.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub area: String,
    pub x: f32,
    pub y: f32,
}

/// Everything Will keeps between sessions.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SaveRecord {
    pub progress: Progress,
    pub place: Option<Place>,
}

impl SaveRecord {
    /// Version 2: the version byte, both counts little-endian, then, when
    /// there is a place, its x and y as little-endian `f32` and the area name.
    const VERSION: u8 = 2;

    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = vec![Self::VERSION];
        bytes.extend(self.progress.experience.to_le_bytes());
        bytes.extend(self.progress.coins.to_le_bytes());
        if let Some(place) = &self.place {
            bytes.extend(place.x.to_le_bytes());
            bytes.extend(place.y.to_le_bytes());
            bytes.extend(place.area.as_bytes());
        }
        bytes
    }

    /// Reads version 2, or a version 1 save (progression only).
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if let Some(progress) = Progress::decode(bytes) {
            return Some(Self {
                progress,
                place: None,
            });
        }
        let [Self::VERSION, rest @ ..] = bytes else {
            return None;
        };
        let word = |at: usize| -> Option<[u8; 4]> { rest.get(at..at + 4)?.try_into().ok() };
        let progress = Progress {
            experience: u32::from_le_bytes(word(0)?),
            coins: u32::from_le_bytes(word(4)?),
        };
        let place = match rest.len() {
            8 => None,
            len if len > 16 => {
                let (x, y) = (f32::from_le_bytes(word(8)?), f32::from_le_bytes(word(12)?));
                let area = std::str::from_utf8(&rest[16..]).ok()?.to_string();
                (x.is_finite() && y.is_finite()).then_some(Place { area, x, y })
            }
            _ => return None,
        };
        Some(Self { progress, place })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_round_trips_with_and_without_a_place() {
        let progress = Progress {
            experience: 4,
            coins: 9,
        };
        for place in [
            None,
            Some(Place {
                area: "ruins".into(),
                x: 12.5,
                y: -3.0,
            }),
        ] {
            let record = SaveRecord { progress, place };
            assert_eq!(SaveRecord::decode(&record.encode()), Some(record));
        }
    }

    #[test]
    fn a_version_1_save_still_loads() {
        let progress = Progress {
            experience: 1,
            coins: 2,
        };
        let record = SaveRecord::decode(&progress.encode()).unwrap();
        assert_eq!((record.progress, record.place), (progress, None));
    }

    #[test]
    fn a_truncated_save_is_refused() {
        assert_eq!(SaveRecord::decode(&[2, 0, 0, 0]), None);
        assert_eq!(SaveRecord::decode(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2]), None);
    }
}
