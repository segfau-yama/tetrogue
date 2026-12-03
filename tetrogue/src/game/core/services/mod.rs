//! 複数のモデルにまたがるルール。規則の種類で差し替えるもの(rotation、spawn)だけをサブフォルダに置く。
//! 差し替えない規則の型は `Collision` のように、差し替える規則の型は `NormalRotation` のように名づける。
pub mod collision;
pub mod game_over;
pub mod hold;
pub mod placement;
pub mod rotation;
pub mod spawn;
pub mod spin;
