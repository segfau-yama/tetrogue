//! 戦闘の進行。敵の攻撃を `attack_queue` に積み、ダメージ(スコアの増分)で相殺し、余りを敵の HP へのダメージにする。
//! 打ち消せなかったラインは、ライン消去のない固定のときに、時間が来たものから盤面へせり上がる。
//! ミス(`Defeated`)のたびにライフが減り、止まる時間のあと、ライフが残っていれば盤面を作り直して続ける(`miss_system`)。
//! 敵の HP が 0 なら次の階へ、最後のミス(ライフ 0)ならラン終了へ進む(`judge_system`)。被弾予定のゲージ(`view`)もここ。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
