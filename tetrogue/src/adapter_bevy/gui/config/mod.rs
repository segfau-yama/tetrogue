//! 設定ファイルの読み込み。TOML はビルド時に埋め込む。
mod board;
mod control;
mod handling;

pub use board::BoardConfig;
pub use control::ControlConfig;
pub use handling::HandlingConfig;
