//! 設定ファイルの読み込み。TOML はビルド時に埋め込む。
mod board;
mod control;

pub use board::BoardConfig;
pub use control::ControlConfig;
