//! `tetris_core` の具象。CUI / GUI で共有する。Component にはせず、各画面の型で包む。
//! テストは、クレートの `tests/adapter_bevy/core/` にある(公開されたものだけで書く)。
pub mod models;
pub mod services;
