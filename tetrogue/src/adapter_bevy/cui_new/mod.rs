//! Bevy のウィンドウでキーを受け取り、ターミナルに表示する CUI。進行と入力は `core::Plugin`。
pub mod components;
mod plugin;
pub mod systems;

#[cfg(test)]
mod tests;

pub use plugin::Plugin;
