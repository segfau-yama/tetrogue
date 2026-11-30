//! `tetris_core` の具象。CUI / GUI で共有する。Component にはせず、各画面の型で包む。
pub mod models;
pub mod services;

#[cfg(test)]
mod tests;
