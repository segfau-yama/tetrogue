//! タイトル画面。タイトルと「ラン開始」「ショップ」「終了」のメニュー(`view`)、キーでの選択と決定、アプリの終了(`quit_system`)。
//! 設定は、段階5以降。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
