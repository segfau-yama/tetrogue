//! ショップ。ラン終了のあとと、タイトルから開く。ゴールドで永続のレリックを買う画面(`view`)と、その決定(`system`)。
//! 売るのは、すべてのレリックの定義(上限に達したものは売り切れと示す。`With<Relic>` と、定義だけが持つ `Limit`・`Price`・`Caption`・`Name` を読む query で探す)。買うと `Profile` を書き換えて保存する。
//! `shared`・`shared/ui`・`save` だけに依存する。効果のフォルダや `relic` の型は知らない。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
