//! Bevy のウィンドウに描画する GUI。進行と入力は `GuiPlugin`、描画は `GuiViewPlugin`。
pub mod config;
pub mod effects;
pub mod models;
mod plugin;
pub mod services;
pub mod systems;
pub mod view;
mod view_plugin;

#[cfg(test)]
mod tests;

pub use plugin::GuiPlugin;
pub use view_plugin::GuiViewPlugin;
