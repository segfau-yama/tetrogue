use crate::adapter_bevy::core::models::hold::Hold;
use bevy::prelude::Component;

/// ホールド枠。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiHold(pub Hold);

impl From<Hold> for GuiHold {
    fn from(hold: Hold) -> Self {
        Self(hold)
    }
}
