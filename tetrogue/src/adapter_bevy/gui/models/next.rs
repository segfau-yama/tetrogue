use crate::adapter_bevy::core::models::next::Next;
use bevy::prelude::Component;

/// 次に出てくるミノの待ち行列。
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct GuiNext(pub Next);

impl From<Next> for GuiNext {
    fn from(next: Next) -> Self {
        Self(next)
    }
}
