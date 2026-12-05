//! 設定画面。タイトルから開き、「もどる」でタイトルへ戻る。画面(`view`)と、決定(`system`)。
//! `shared`・`shared/ui` だけに依存する。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
