use crate::adapter_bevy::core::models::mino::Mino;
use bevy::prelude::Component;

/// ホールド枠。ホールド中のミノ(`MinoState::Hold`)。なければ `None`。
/// ホールドしたあと、固定するまでホールドできない間は、ミノの `locked` が真。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiHold(pub Option<Mino>);

impl From<Mino> for GuiHold {
    fn from(mino: Mino) -> Self {
        Self(Some(mino))
    }
}
