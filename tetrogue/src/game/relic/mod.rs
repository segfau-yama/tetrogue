//! レリック(ルールの開放)。戦闘の開始時に、持っているレリック(`run` の `Relics`)から、ルールの値をまるごと作り直す(`relic_apply_system`)。
//! 戦闘に勝ったあとの獲得画面(取る / 取らない)も、ここに置く。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
