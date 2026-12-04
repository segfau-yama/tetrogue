//! 敵。HP、攻撃バー、ボスかどうか(`component`)、階とボスから決まる能力値の式(`EnemyStats`)、攻撃バーの進行(`system`)、
//! 戦闘ごとの敵の Entity の作成と、右半分の領域の描画(`view`: 攻撃バー、敵の見た目、HP バー)。キューへの追加とダメージは `battle/` が行う。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
