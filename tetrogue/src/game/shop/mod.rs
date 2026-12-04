//! ショップ。ラン終了のあとと、タイトルから開く。ゴールドで永続のレリックを買う画面(`view`)と、その決定(`system`)。
//! `shared`・`shared/ui`・`save` だけに依存する。効果のフォルダや `relic` の型は知らない。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
