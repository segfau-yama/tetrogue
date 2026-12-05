//! Next の補充(`refill_system`)と、ミノの出現(`spawn_system`)。待ち行列の印(`Queued`)・画面に出す Next の数(`NextCount`)と、NEXT の枠と Next のミノの描画(`view`)もここ。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
