use crate::adapter_bevy::core::models::score::Chain;
use bevy::prelude::Component;

/// 連続の状態。Back-to-Back と、消去が続いた回数(REN の元)。ホールドでは変わらない。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiChain(pub Chain);

impl From<Chain> for GuiChain {
    fn from(chain: Chain) -> Self {
        Self(chain)
    }
}
