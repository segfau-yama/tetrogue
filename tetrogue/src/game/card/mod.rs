//! カード(ラン中だけ持つ強化)の、持たせる側。戦闘に勝ったあとの獲得画面のカード(3枚から1枚を選ぶ。スキップもできる)。
//! カードの定義と効果は、効果のフォルダ(`score` など)が持つ。ここは効果の型を知らず、`shared` の部品(`Card`・`Limit`・`Caption`)と `Grant`、`shared/ui` の部品だけを使う。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
