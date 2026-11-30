mod adapter_bevy;
mod tetris_core;

use adapter_bevy::cui_new::CuiPlugin;
use bevy::prelude::*;

fn main() -> AppExit {
    App::new().add_plugins((DefaultPlugins, CuiPlugin)).run()
}
