//! 盤面の描画。盤面の地、マス目の線、外枠、見える行ぶんのセル、敗北の覆い。
//! 戦闘の開始時(`OnEnter(Battle)`)に Entity を作って、戦闘が終わると消し、盤面が変わったときだけ、セルの色を更新する。
use crate::game::board::component::Display;
use crate::game::board::component::{Cell, Defeated, DefeatedCover, Textures};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::Index;
use crate::game::shared::layout::{
    BOARD_CENTER, CELL, FRAME_COLOR, PANEL_COLOR, Z_BLOCK, Z_GRID, Z_PANEL, board_size,
    cell_center, frame_bars, ui_node,
};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use bevy::text::FontSize;

/// マス目の線の太さと色。
pub const GRID_THICKNESS: f32 = 2.0;
pub const GRID_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.08);
/// 敗北の覆いの色と、文字の大きさ。
pub const SHADE_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
pub const DEFEATED_FONT: f32 = 48.0;

/// 画像を読み込む(起動時に1回)。`AssetServer` がないとき(`MinimalPlugins` のテストなど)は、既定のハンドルのまま。
/// 画像を使う system より先に動かす(`Plugin` が順に並べる)。
pub fn textures_setup_system(mut commands: Commands, server: Option<Res<AssetServer>>) {
    commands.insert_resource(match server {
        Some(server) => Textures::new(server.load("gui/block.png")),
        None => Textures::default(),
    });
}

/// 盤面の地、マス目の線、外枠、見える行ぶんのセル(ブロックの画像。空の色は透明)。`Board` の幅と行数から作る。
/// 1つの親の Entity の子にして、戦闘が終わると、まとめて消す。
pub fn board_setup_system(mut commands: Commands, board: Single<&Board>, textures: Res<Textures>) {
    let board = *board;
    let size = board_size(board);
    let mut root = commands.spawn((
        Transform::default(),
        Visibility::default(),
        DespawnOnExit(AppState::Battle),
    ));
    root.with_children(|parent| {
        parent.spawn((
            Sprite::from_color(PANEL_COLOR, size),
            Transform::from_translation(BOARD_CENTER.extend(Z_PANEL)),
        ));
        for j in 1..board.width() {
            let x = BOARD_CENTER.x + j as f32 * CELL - size.x / 2.0;
            parent.spawn((
                Sprite::from_color(GRID_COLOR, Vec2::new(GRID_THICKNESS, size.y)),
                Transform::from_xyz(x, BOARD_CENTER.y, Z_GRID),
            ));
        }
        let visible = board.rows().len() - board.hidden_rows();
        for i in 1..visible {
            let y = BOARD_CENTER.y + size.y / 2.0 - i as f32 * CELL;
            parent.spawn((
                Sprite::from_color(GRID_COLOR, Vec2::new(size.x, GRID_THICKNESS)),
                Transform::from_xyz(BOARD_CENTER.x, y, Z_GRID),
            ));
        }
        for (offset, bar) in frame_bars(size) {
            parent.spawn((
                Sprite::from_color(FRAME_COLOR, bar),
                Transform::from_translation((BOARD_CENTER + offset).extend(Z_GRID)),
            ));
        }
        // 見える行だけ。隠し行のセルは作らない。
        for i in board.hidden_rows()..board.rows().len() {
            for j in 0..board.width() {
                let index = Index {
                    i: i as i32,
                    j: j as i32,
                };
                parent.spawn((
                    Cell::new(index),
                    Sprite {
                        image: textures.block().clone(),
                        color: Color::NONE,
                        custom_size: Some(Vec2::splat(CELL)),
                        ..default()
                    },
                    Transform::from_translation(cell_center(board, index).extend(Z_BLOCK)),
                ));
            }
        }
    });
}

/// 敗北の覆い(UI)。盤面を暗くして、文字を出す。戦闘の開始時に作り、戦闘が終わると消える。作った直後は非表示。
pub fn defeated_setup_system(mut commands: Commands, board: Single<&Board>) {
    commands
        .spawn((
            DefeatedCover,
            DespawnOnExit(AppState::Battle),
            ui_node(BOARD_CENTER, board_size(*board)),
            BackgroundColor(SHADE_COLOR),
            Visibility::Hidden,
        ))
        .with_child((
            Text::new("GAME OVER"),
            TextFont::from_font_size(FontSize::Px(DEFEATED_FONT)),
            TextShadow::default(),
            Node {
                margin: UiRect::AUTO,
                ..default()
            },
        ));
}

/// 盤面が変わったとき、セルの色を更新する。変わらないセルは触らない。
pub fn board_system(board: Query<&Board, Changed<Board>>, mut cells: Query<(&Cell, &mut Sprite)>) {
    let Ok(board) = board.single() else {
        return;
    };
    for (cell, mut sprite) in &mut cells {
        let index = cell.index();
        let color = Display::from(board.rows()[index.i as usize][index.j as usize]).0;
        if sprite.color != color {
            sprite.color = color;
        }
    }
}

/// `Defeated` があるときだけ、敗北の覆いを表示する。
pub fn defeated_system(
    defeated: Query<(), With<Defeated>>,
    mut cover: Single<&mut Visibility, With<DefeatedCover>>,
) {
    cover.set_if_neq(if defeated.is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
}
