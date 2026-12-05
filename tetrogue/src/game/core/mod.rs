//! `tetris_core` の trait を、古典ルールで実装したもの。models(データ)、services(ルール)、および Bevy の部品との橋渡し(adapter)を持つ。
//! Bevy の system・Plugin・設定は置かない。
pub mod adapter;
pub mod models;
pub mod services;
