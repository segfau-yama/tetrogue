//! タイトル画面。タイトルと「ラン開始」「ショップ」「設定」「終了」のメニュー・四隅の記録と永続レリック(`view`)、キーでの選択と決定、アプリの終了(`quit_system`)。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
