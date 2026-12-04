//! 保存データ(`save.toml`)。ゴールドと最高到達階を、ランをまたいで残す。
//! 永続のレリックも、ここの `Profile` に持つ。ショップ(`shop/`)も、買ったときに `Profile` を書き換えて保存する。
pub mod component;
pub mod plugin;
pub mod store;
pub mod system;

pub use plugin::Plugin;
