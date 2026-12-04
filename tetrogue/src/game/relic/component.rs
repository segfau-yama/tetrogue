use crate::game::shared::config::RelicKind;
use bevy::prelude::Component;

/// 獲得画面で提示しているレリック。`offer_system` が候補から選んで、画面の Entity に付ける。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer(RelicKind);

impl Offer {
    pub fn new(kind: RelicKind) -> Self {
        Self(kind)
    }

    pub fn kind(&self) -> RelicKind {
        self.0
    }
}

/// 「取る」の項目の印。決定すると、提示されたレリックを取る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Take;

/// 「取らない」の項目の印。決定すると、何も取らずに次の階へ進む。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Skip;
