//! `adapter_bevy::core` の型を包み、Component を加えたモデル。
mod board;
mod game_over;
mod gravity;
mod hold;
mod lock_down;
mod locked;
mod mino;
mod next;
mod rotation_rule;
mod score;
mod shift;
mod soft_drop;
mod stats;

pub use board::GuiBoard;
pub use game_over::GuiGameOver;
pub use gravity::GuiGravity;
pub use hold::GuiHold;
pub use lock_down::GuiLockDown;
pub use locked::{GuiLocked, LockResult};
pub use mino::GuiMino;
pub use next::GuiNext;
pub use rotation_rule::GuiRotationRule;
pub use score::GuiScore;
pub use shift::{GuiShift, ShiftKeys, ShiftMove, Side};
pub use soft_drop::GuiSoftDrop;
pub use stats::GuiStats;
