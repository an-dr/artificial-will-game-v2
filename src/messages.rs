//! The game's own bus messages between its native modules, and the entity
//! id the game reserves for Will.

use bones_kernel::messages::{DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer};

/// Will's game-core entity id; the area module's ids start far above it.
pub const WILL_ENTITY_ID: u32 = 1;

macro_rules! signal {
    ($(#[$doc:meta])* $name:ident, $topic:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name;

        impl Message for $name {
            const TOPIC: &'static str = $topic;
        }

        impl EncodeMessage for $name {
            fn encode(&self) -> Vec<u8> {
                Vec::new()
            }
        }

        impl<'a> DecodeMessage<'a> for $name {
            fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
                Reader::new(payload).finish()?;
                Ok(Self)
            }
        }
    };
}

signal!(
    /// A new session starts: Will gets back its lives; progression stays.
    SessionReset,
    "game/session-reset"
);
signal!(
    /// Will lost every life; the session shows game over.
    PlayerDefeated,
    "game/player-defeated"
);
signal!(
    /// The player asked to forget the saved progression.
    ProgressReset,
    "game/progress-reset"
);

/// Will's saved area, sent whenever Will saves; empty when there is none.
/// The session offers Continue while there is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedPlace<'a> {
    pub area: &'a str,
}

impl Message for SavedPlace<'_> {
    const TOPIC: &'static str = "game/saved-place";
}

impl EncodeMessage for SavedPlace<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new().bytes(self.area.as_bytes()).finish()
    }
}

impl<'a> DecodeMessage<'a> for SavedPlace<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            area: reader.read_str_rest()?,
        })
    }
}

signal!(
    /// The next area load continues the saved game: Will appears where it
    /// was saved instead of at the area's spawn.
    ContinueSaved,
    "game/continue"
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signals_accept_only_an_empty_payload() {
        assert_eq!(
            SessionReset::decode(&SessionReset.encode()),
            Ok(SessionReset)
        );
        assert!(SessionReset::decode(&[0]).is_err());
        assert!(PlayerDefeated::decode(&[]).is_ok());
        assert!(ProgressReset::decode(&[1]).is_err());
    }

    #[test]
    fn saved_place_round_trips() {
        let message = SavedPlace { area: "ruins" };
        assert_eq!(SavedPlace::decode(&message.encode()), Ok(message));
    }
}
