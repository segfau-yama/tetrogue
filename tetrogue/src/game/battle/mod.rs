//! 戦闘の進行。敵の攻撃を `attack_queue` に積み、ダメージ(スコアの増分)で相殺し、余りを敵の HP へのダメージにする。
//! 打ち消せなかったラインは、ライン消去のない固定のときに、時間が来たものから盤面へせり上がる。
//! 敵の HP が 0 なら次の階へ、プレイヤーが敗北ならラン終了へ進む(`judge_system`)。被弾予定のゲージ(`view`)もここ。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
