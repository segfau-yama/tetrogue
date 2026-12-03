//! ローグライクのテトリス本体。
//! `tetris_core` の trait を実装し直して作る。`classic` には依存しない。
//! `core` は models と services だけを持つ。関心事のフォルダ(`mino/`、`board/`、`next/`、`score/`)が、Bevy の system と Plugin、描画(`view.rs`)を持つ。
//! `shared/` は共通の設定・メッセージ・実行順・画面の配置(`layout.rs`)。`Plugin`(`plugin.rs`)が全体を束ねる。
pub mod board;
pub mod core;
pub mod mino;
pub mod next;
mod plugin;
pub mod score;
pub mod shared;

pub use plugin::Plugin;
