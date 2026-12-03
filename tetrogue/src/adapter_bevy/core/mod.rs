//! `tetris_core` の具象。CUI / GUI で共有する。型は Bevy の Component として使える(`Mino`・`Board`・`ScoreBoard`)。描画やエンジン固有の見た目は持たない。
//! テストは、クレートの `tests/adapter_bevy/core/` にある(公開されたものだけで書く)。
pub mod models;
pub mod services;
