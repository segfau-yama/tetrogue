//! 盤面の Entity(`Field`)の作成と描画。盤面の地と外枠(`Frame`)、マス目の線、見える行ぶんのセル、敗北の覆い。
//! 戦闘の開始時(`OnEnter(Battle)`)に Entity を作って、戦闘が終わると消し、盤面や盤面隠しの状態が変わったときだけ、セルの色を更新する。
use crate::game::board::component::{
    BlindBoard, Cell, Colored, Defeated, DefeatedCover, Display, Field, StartLines, Textures,
};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::Index;
use crate::game::core::services::logic::board::BoardService;
use crate::game::shared::component::{ActiveDebuff, BoardSize, Player};
use crate::game::shared::layout::{
    BOARD_CENTER, CELL, Z_BLOCK, Z_COVER, Z_GRID, Z_PANEL, Z_TEXT, board_size, cell_center,
    text_font,
};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::Frame;
use bevy::prelude::*;
use tetris_core::logic::board::BoardLogic;

/// マス目の線の太さと色。
pub const GRID_THICKNESS: f32 = 2.0;
pub const GRID_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.08);
/// 敗北の覆いの色と、文字の大きさ。
pub const SHADE_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
pub const DEFEATED_FONT: f32 = 48.0;

/// 盤面の Entity(`Field`)を作る。`BoardSize` から作り、`StartLines` の段数ぶんおじゃま行を積んだ `Board` と、見た目(地と外枠(`Frame`)、マス目の線、見える行ぶんのセル、敗北の覆い)を、子に持つ。
/// 戦闘の開始時(`EnterSet::Spawn`)に作り、戦闘が終わると、まとめて消える。敗北の覆いは、作った直後は非表示。
pub fn field_setup_system(
    mut commands: Commands,
    player: Single<(&BoardSize, &StartLines), With<Player>>,
    textures: Res<Textures>,
) {
    let (size, start_lines) = *player;
    let board = (0..start_lines.lines()).fold(
        Board::new(size.width(), size.visible_rows(), size.hidden_rows()),
        |board, _| BoardService::add_line(board),
    );
    let area = board_size(size);
    commands
        .spawn((
            Field,
            board,
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(AppState::Battle),
        ))
        .with_children(|parent| {
            parent.spawn((
                Frame::new(area),
                Transform::from_translation(BOARD_CENTER.extend(Z_PANEL)),
            ));
            for j in 1..size.width() {
                let x = BOARD_CENTER.x + j as f32 * CELL - area.x / 2.0;
                parent.spawn((
                    Sprite::from_color(GRID_COLOR, Vec2::new(GRID_THICKNESS, area.y)),
                    Transform::from_xyz(x, BOARD_CENTER.y, Z_GRID),
                ));
            }
            for i in 1..size.visible_rows() {
                let y = BOARD_CENTER.y + area.y / 2.0 - i as f32 * CELL;
                parent.spawn((
                    Sprite::from_color(GRID_COLOR, Vec2::new(area.x, GRID_THICKNESS)),
                    Transform::from_xyz(BOARD_CENTER.x, y, Z_GRID),
                ));
            }
            // 見える行だけ。隠し行のセルは作らない。
            for i in size.hidden_rows()..size.hidden_rows() + size.visible_rows() {
                for j in 0..size.width() {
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
                        Transform::from_translation(cell_center(size, index).extend(Z_BLOCK)),
                    ));
                }
            }
            parent
                .spawn((
                    DefeatedCover,
                    Sprite::from_color(SHADE_COLOR, area),
                    Transform::from_translation(BOARD_CENTER.extend(Z_COVER)),
                    Visibility::Hidden,
                ))
                .with_child((
                    Text2d::new("ミス"),
                    text_font(DEFEATED_FONT),
                    Transform::from_xyz(0.0, 0.0, Z_TEXT),
                ));
        });
}

/// 盤面が変わったとき、または盤面隠し(`BlindBoard`)の隠し状態が変わったとき、セルの色を更新する。変わらないセルは触らない。
/// `BlindBoard` が発動していてミス(`Defeated`)でない間は、すべてのセルを透明(`Color::NONE`)にする。
pub fn board_system(
    field: Single<(Ref<Board>, Has<Defeated>), With<Field>>,
    colored: Single<Has<Colored>, With<Player>>,
    blind: Query<(), (With<BlindBoard>, With<ActiveDebuff>)>,
    mut last_hidden: Local<Option<bool>>,
    mut cells: Query<(&Cell, &mut Sprite)>,
) {
    let (board, defeated) = field.into_inner();
    let hidden = !blind.is_empty() && !defeated;
    if !board.is_changed() && *last_hidden == Some(hidden) {
        return;
    }
    *last_hidden = Some(hidden);
    for (cell, mut sprite) in &mut cells {
        let index = cell.index();
        let color = if hidden {
            Color::NONE
        } else {
            Display::of_cell(board.rows()[index.i as usize][index.j as usize], *colored).color()
        };
        if sprite.color != color {
            sprite.color = color;
        }
    }
}

/// `Defeated` があるときだけ、敗北の覆いを表示する。
pub fn defeated_system(
    field: Single<Has<Defeated>, With<Field>>,
    mut cover: Single<&mut Visibility, With<DefeatedCover>>,
) {
    cover.set_if_neq(if *field {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}
