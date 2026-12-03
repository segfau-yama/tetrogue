//! `tetris_core` の具象。CUI / GUI で共有する。型は Bevy の Component として使える(`Mino`・`Board`・`ScoreBoard`)。描画やエンジン固有の見た目は持たない。
//! モデル・サービスに加えて、共通の Component・設定・イベント・system と、それらを登録する `Plugin` を持つ。
//! テストは、クレートの `tests/adapter_bevy/core/` にある(公開されたものだけで書く)。
pub mod components;
pub mod config;
pub mod events;
pub mod models;
mod plugin;
pub mod services;
pub mod systems;

pub use plugin::{Plugin, Set};
