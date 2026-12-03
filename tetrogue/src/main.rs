use bevy::prelude::*;
use tetrogue::adapter_bevy::cui_new;
use tetrogue::adapter_bevy::gui::{GuiPlugin, GuiViewPlugin};

/// 引数なしなら CUI、`gui` なら GUI を起動する。
fn main() -> AppExit {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    if std::env::args().nth(1).as_deref() == Some("gui") {
        // カメラは `GuiViewPlugin` が作る。
        app.add_plugins((GuiPlugin, GuiViewPlugin));
    } else {
        app.add_plugins(cui_new::Plugin)
            // ウィンドウを表示させるためだけのカメラ(ゲームの表示はターミナル)。
            .add_systems(Startup, |mut commands: Commands| {
                commands.spawn(Camera2d);
            });
    }
    app.run()
}
