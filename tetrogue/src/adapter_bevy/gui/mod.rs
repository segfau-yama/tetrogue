//! Bevy のウィンドウに描画する GUI。進行と入力は `core::Plugin`。ここは、見た目(`Display`)と描画だけ。
pub mod components;
mod plugin;
pub mod style;
pub mod systems;

#[cfg(test)]
mod tests;

pub use plugin::{Plugin, Set};
