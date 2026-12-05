//! 戦闘の演出。Message(`Locked`・`HardDropped`・`Damaged`・`Attacked`・`LinesRisen`)を読み、盤面や敵の進行を止めずに視覚効果を重ねる。
//! 部品(`component`)の合成で動き・フェード・拡大・揺れ・フラッシュ・弾・残像バーを表し、生成(`view`)・更新(`system`)・登録(`plugin`)に分ける。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
