//! 保存データ(`save.toml`)。ゴールドと最高到達階を、ランをまたいで残す。
//! 将来の永続のレリックも、ここの `Profile` に足す。
pub mod component;
pub mod plugin;
pub mod store;
pub mod system;

pub use plugin::Plugin;
