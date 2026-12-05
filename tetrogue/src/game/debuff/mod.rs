//! ボスのデバフの選出と表示。ボスの戦闘に入るときにデバフの定義から1つを選んで発動させ(`system`)、発動中のデバフの名前と説明を敵の領域の下部に出す(`view`)。
//! デバフの定義と効果は、効果のフォルダが持つ。ここは効果の型や `enemy` を知らず、`shared` と `run` だけに依存する。
pub mod component;
pub mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
