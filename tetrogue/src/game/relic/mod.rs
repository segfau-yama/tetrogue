//! レリック(ルールの開放)の、持たせる側。永続のレリックを戻す(`restore_relics_system`)、戦闘に勝ったあとの獲得画面での自動の取得と、取ったレリックの行、持っているレリックの行(`RelicBar`)。
//! レリックの定義と効果は、効果のフォルダ(`mino`、`next`、`hold`、`board`)が持つ。ここは効果の型を知らず、`shared` の部品(`Relic`・`Limit`・`Caption`)と `Grant` だけを使う。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
