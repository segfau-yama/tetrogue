//! 本当に共通のもの。`Player` の印とレリック・カードの部品(`component`)、設定(Resource)、メッセージ、画面の State と system の実行順(`schedule`)、画面の配置(`layout`)、定義(レリックかカード)を持たせる `Grant` と印の付け外し(`system`)。
pub mod component;
pub mod config;
pub mod layout;
pub mod message;
pub mod schedule;
pub mod system;
pub mod ui;
