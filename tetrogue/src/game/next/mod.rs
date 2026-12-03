//! Next の補充(`fill_next`)と、ミノの出現(`next`)。画面に出す Next の数(`NextVisible`)と、NEXT の枠と Next のミノの描画(`view`)もここ。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
