//! Bevy のウィンドウでキーを受け取り、ターミナルに表示する CUI。
pub mod config;
pub mod legacy;
pub mod models;
mod plugin;
pub mod services;
pub mod systems;

#[cfg(test)]
mod tests;

pub use plugin::CuiPlugin;
