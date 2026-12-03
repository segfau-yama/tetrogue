//! 描画の同期(状態を持続する Entity に反映する)。毎フレーム、`Changed` などで必要なものだけを更新する。
use crate::adapter_bevy::core::components::GameOver;
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Mino, MinoState};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::gui::components::{
    Cell, Display, GameOverCover, Look, Smooth, Stat, StatText, Stats, Textures,
};
use crate::adapter_bevy::gui::style::*;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::time::Duration;

/// ウィンドウの大きさが変わったとき、UI の倍率を、カメラの拡縮(`AutoMin`)と同じにする。
/// ウィンドウの論理サイズが設計解像度の何倍かで、狭い方に合わせる。
pub fn ui_scale_system(
    windows: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    config: Res<BoardConfig>,
    mut ui_scale: ResMut<UiScale>,
) {
    if let Ok(window) = windows.single() {
        let design = design_size(&config);
        let scale = (window.width() / design.x).min(window.height() / design.y);
        if ui_scale.0 != scale {
            ui_scale.0 = scale;
        }
    }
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

/// 追加された `Mino` の Entity に、種類の `Display` と、4マスぶんの子のスプライトを付ける。
/// 形と位置は `mino_system` が決める。
pub fn spawn_system(
    mut commands: Commands,
    textures: Res<Textures>,
    minos: Query<(Entity, &Mino), Added<Mino>>,
) {
    for (entity, mino) in &minos {
        let display = Display::from(mino.kind());
        commands
            .entity(entity)
            .insert((
                display,
                Smooth::new(Vec3::ZERO, 1.0),
                Look::default(),
                Transform::default(),
                Visibility::default(),
            ))
            .with_children(|parent| {
                for _ in 0..4 {
                    parent.spawn(Sprite {
                        image: textures.block().clone(),
                        color: display.0,
                        custom_size: Some(Vec2::splat(CELL)),
                        ..default()
                    });
                }
            });
    }
}

/// `mino_system` が更新する、ミノの Entity の Component。
type MinoLook = (
    &'static Mino,
    &'static Display,
    &'static mut Smooth,
    &'static mut Look,
    &'static mut Transform,
    &'static mut Visibility,
    &'static Children,
);

/// `Mino` が変わったとき、状態に応じた目標の位置(`Smooth`)と大きさ、子のスプライトの位置と色を更新する。
/// 操作中は盤面の位置、Hold は HOLD の枠、Next は順番の位置。出現した直後は、目標に直接置く。
/// 隠し行にあるマスと、`next_visible_count` より後の Next は、表示しない。
pub fn mino_system(
    config: Res<BoardConfig>,
    mut minos: Query<MinoLook, Changed<Mino>>,
    mut blocks: Query<(&mut Transform, &mut Sprite, &mut Visibility), Without<Mino>>,
) {
    for (mino, display, mut smooth, mut look, mut transform, mut visibility, children) in &mut minos
    {
        // 接地中は、ロックダウンのタイマーで毎フレーム変わる。見た目に関わらない変化は、処理しない。
        let key = Mino::new(
            mino.kind(),
            mino.index(),
            mino.direction(),
            match mino.state() {
                MinoState::Move { .. } => MinoState::Move {
                    count: 0,
                    timer: Duration::ZERO,
                    last_rotation: None,
                },
                state => state,
            },
        );
        if !look.update(key) {
            continue;
        }
        // 形の左上のマスからの、4マスの位置(world の向き)。
        let index = mino.index();
        let cells = mino.cells();
        let offsets = cells
            .iter()
            .map(|cell| Vec2::new((cell.j - index.j) as f32, (index.i - cell.i) as f32) * CELL)
            .collect::<Vec<_>>();
        let min = offsets.iter().fold(Vec2::MAX, |a, &b| a.min(b));
        let max = offsets.iter().fold(Vec2::MIN, |a, &b| a.max(b));
        let center = (min + max) / 2.0;

        let (target, scale, visible, color) = match mino.state() {
            MinoState::Move { .. } => (
                cell_center(&config, index).extend(Z_ACTIVE),
                1.0,
                true,
                display.0,
            ),
            MinoState::Hold { locked } => {
                let scale = MINI_CELL / CELL;
                (
                    (hold_slot(&config) - center * scale).extend(Z_BLOCK),
                    scale,
                    true,
                    if locked {
                        let c = display.0.to_srgba();
                        Color::srgba(c.red * DIM, c.green * DIM, c.blue * DIM, c.alpha)
                    } else {
                        display.0
                    },
                )
            }
            MinoState::Next { count } => {
                let scale = MINI_CELL / CELL;
                (
                    (next_slot(&config, count) - center * scale).extend(Z_BLOCK),
                    scale,
                    (count as usize) < config.next_visible_count,
                    display.0,
                )
            }
        };
        let shown = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        // 出現した直後と、見えない状態から見える状態になったとき(Next の6個目など)は、目標に直接置く。
        let scale3 = Vec3::new(scale, scale, 1.0);
        if smooth.is_added() || *visibility == Visibility::Hidden {
            transform.translation = target;
            transform.scale = scale3;
            *smooth = Smooth::new(target, scale);
        } else {
            let next = smooth.retargeted(target, scale);
            smooth.set_if_neq(next);
        }
        visibility.set_if_neq(shown);

        for ((child, offset), cell) in children.iter().zip(offsets).zip(cells) {
            let Ok((mut block_transform, mut sprite, mut block_visibility)) = blocks.get_mut(child)
            else {
                continue;
            };
            block_transform.translation = offset.extend(0.0);
            if sprite.color != color {
                sprite.color = color;
            }
            // 操作中のミノの、盤面の上にはみ出した(隠し行の)マスは描かない。
            let hidden = matches!(mino.state(), MinoState::Move { .. })
                && cell.i < config.hidden_rows as i32;
            block_visibility.set_if_neq(if hidden {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }
}

/// 得点板が変わったとき、得点・レベル・消去ライン数の文字を更新する。文字が変わるときだけ書き込む。
pub fn score_system(
    score_board: Query<&ScoreBoard, Changed<ScoreBoard>>,
    mut texts: Query<(&StatText, &mut Text)>,
) {
    let Ok(score_board) = score_board.single() else {
        return;
    };
    for (stat, mut text) in &mut texts {
        let value = match stat.0 {
            Stat::Score => score_board.score().to_string(),
            Stat::Level => score_board.level().to_string(),
            Stat::Lines => score_board.lines().to_string(),
            _ => continue,
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

/// 統計が変わったとき、経過時間・置いたミノの数・PPS の文字を更新する。文字が変わるときだけ書き込む。
pub fn stats_text_system(
    stats: Query<&Stats, Changed<Stats>>,
    mut texts: Query<(&StatText, &mut Text)>,
) {
    let Ok(stats) = stats.single() else {
        return;
    };
    let seconds = stats.elapsed().as_secs();
    for (stat, mut text) in &mut texts {
        let value = match stat.0 {
            Stat::Time => format!("{}:{:02}", seconds / 60, seconds % 60),
            Stat::Pieces => stats.pieces().to_string(),
            Stat::Pps => format!("{:.2}", stats.pps()),
            _ => continue,
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

/// `GameOver` があるときだけ、ゲームオーバーの覆いを表示する。
pub fn game_over_system(
    game_over: Query<(), With<GameOver>>,
    mut cover: Single<&mut Visibility, With<GameOverCover>>,
) {
    cover.set_if_neq(if game_over.is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
}
