//! `adapter_bevy::core` の型(`Mino`・`Board`・`ScoreBoard`)と一緒に Entity に付ける、CUI 用の Component。
mod display;
mod game_over;
mod gravity;
mod shift;
mod soft_drop;

pub use display::Display;
pub use game_over::CuiGameOver;
pub use gravity::CuiGravity;
pub use shift::{CuiShift, ShiftKeys, ShiftMove, Side};
pub use soft_drop::CuiSoftDrop;
