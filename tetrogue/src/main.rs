//! tetrogue の起動。
use bevy::prelude::*;
use tetrogue::game::{self, save::store::SaveStore};

fn main() -> AppExit {
    // セーブの場所は、ここだけで決める(`game::Plugin` は、入っていなければ保存しない)。
    // 警告(`LogPlugin`。`DefaultPlugins` に含まれる)が出るように、`os_default` は `DefaultPlugins` のあとに呼ぶ。
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(SaveStore::os_default())
        .add_plugins(game::Plugin)
        .run()
}
