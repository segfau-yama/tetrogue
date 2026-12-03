//! tetrogue の起動。
use bevy::prelude::*;
use tetrogue::game;

fn main() -> AppExit {
    App::new().add_plugins((DefaultPlugins, game::Plugin)).run()
}
