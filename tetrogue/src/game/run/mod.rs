//! ラン(タイトルから敗北までの1回の挑戦)の状態と、戦闘の上部の帯(FLOOR、ボスまでの階数)、ラン終了画面(`view`)。
//! ラン終了画面からタイトルへ戻る。階の進行と終了の判定は、`battle/` の `judge_system` が `Run` を書き換えて行う。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
