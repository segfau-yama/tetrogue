//! 複数のモデルにまたがるルール。規則の種類で差し替えるもの(rotation、spawn)だけをサブフォルダに置く。
//! 差し替えない規則の型は `Collision` のように、差し替える規則の型は `NormalRotation` のように名づける。
//! `logic` は、1つのモデルで完結する動き(`tetris_core::logic`)を実装する `MinoService`・`BoardService`・`ScoreBoardService`。
pub mod collision;
pub mod game_over;
pub mod hold;
pub mod logic;
pub mod placement;
pub mod rotation;
pub mod spawn;
pub mod spin;
