use crate::adapter_bevy::core::models::mino::Mino;
use bevy::prelude::Component;

/// 次に出てくるミノの待ち行列。`MinoState::Next` のミノを、出てくる順(`count` の小さい順)に持つ。
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiNext(pub Vec<Mino>);

impl From<Vec<Mino>> for GuiNext {
    fn from(minos: Vec<Mino>) -> Self {
        Self(minos)
    }
}
