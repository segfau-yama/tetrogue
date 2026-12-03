//! system が出す、フロントエンド向けのメッセージ。ゲームの状態は変えない。演出や表示が読む。
mod locked;

pub use locked::{LockResult, Locked};
