//! tetrogue の起動。
use bevy::prelude::*;
use tetrogue::game::{self, save::store::SaveStore};

fn main() -> AppExit {
    // セーブの場所は、ここだけで決める(`game::Plugin` は、入っていなければ保存しない)。
    App::new()
        .insert_resource(SaveStore::os_default())
        .add_plugins((DefaultPlugins, game::Plugin))
        .run()
}
