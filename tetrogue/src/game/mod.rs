//! ローグライクのテトリス本体。
//! `tetris_core` の trait を実装し直して作る。`classic` には依存しない。
//! `core` は models と services だけを持つ。関心事のフォルダが、Bevy の system と Plugin、描画(`view.rs`)を持つ:
//! 戦闘の盤面側(`board/`、`mino/`、`next/`、`hold/`、`score/`)、ラン(`run/`、`title/`、保存データの `save/`、レリックの `relic/`、カードの `card/`、ショップの `shop/`、設定の `settings/`)、戦闘の敵側(`enemy/`、`debuff/`、`battle/`)、戦闘の演出(`effect/`)。
//! `shared/` は共通の設定・メッセージ・画面の State と実行順・画面の配置(`layout.rs`)。`Plugin`(`plugin.rs`)が全体を束ねる。
pub mod battle;
pub mod board;
pub mod card;
pub mod core;
pub mod debuff;
pub mod effect;
pub mod enemy;
pub mod hold;
pub mod mino;
pub mod next;
mod plugin;
pub mod relic;
pub mod run;
pub mod save;
pub mod score;
pub mod settings;
pub mod shared;
pub mod shop;
pub mod title;

pub use plugin::Plugin;
