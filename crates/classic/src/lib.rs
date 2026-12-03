//! 参照用。従来のテトリス。tetrogue はこのクレートに依存しない。
//! `tetris_core` のトレイトを Bevy 向けに実装する。
pub mod core;
pub mod cui_new;
/// 古いルール(壁蹴り・自動移動なし)の CUI。比較用に残していて、`main.rs` からは使わない。
#[allow(dead_code, unused_imports)]
pub mod cui_old;
pub mod gui;
