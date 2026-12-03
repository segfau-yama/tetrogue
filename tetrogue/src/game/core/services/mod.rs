//! 複数のモデルにまたがるルール。規則の種類で差し替えるもの(rotation、spawn)だけをサブフォルダに置く。
//! 直下のファイルが4つを超えるのは、AGENT.md 9章で認めた例外。
pub mod collision;
pub mod game_over;
pub mod placement;
pub mod rotation;
pub mod spawn;
pub mod spin;
