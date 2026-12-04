//! UI の共通の部品。見た目を決める Component(`component`)と、それを描く system(`view`)、操作の system(`system`)。各画面は、部品を付けるだけにする。
//! 影つきの文字(`Text`・`Text2d` に影を必須で付ける)は `Plugin` が登録する。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
