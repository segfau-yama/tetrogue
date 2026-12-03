//! system が出す、フロントエンド向けのメッセージ。ゲームの状態は変えない。演出や表示が読む。
mod hard_dropped;
mod locked;

pub use hard_dropped::HardDropped;
pub use locked::{LockResult, Locked};
