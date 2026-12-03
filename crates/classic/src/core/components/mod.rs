//! プレイヤーの Entity に付ける、CUI / GUI 共通の Component。
mod game_over;
mod gravity;
mod shift;
mod soft_drop;

pub use game_over::GameOver;
pub use gravity::Gravity;
pub use shift::{Shift, ShiftKeys, ShiftMove, Side};
pub use soft_drop::SoftDrop;
