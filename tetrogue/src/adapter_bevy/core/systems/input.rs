use crate::adapter_bevy::core::components::{
    GameOver, Shift, ShiftKeys, ShiftMove, Side, SoftDrop,
};
use crate::adapter_bevy::core::config::{ControlConfig, HandlingConfig};
use crate::adapter_bevy::core::events::HardDropped;
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Mino, MinoState};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::core::services::{
    BevyCollisionService, BevyHoldService, BevyPlacementService, BevySpawnService,
    BevySuperRotationService,
};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::hold::HoldService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::rotation::RotationService;
use crate::tetris_core::services::spawn::SpawnService;
use bevy::app::AppExit;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// ホールドキーがこの更新で押されていないときに真。
pub fn hold_not_pressed(keys: Res<ButtonInput<KeyCode>>, control: Res<ControlConfig>) -> bool {
    !keys.any_just_pressed(control.hold.iter().copied())
}

/// ホールドキーがこの更新で押されたときに真。
pub fn hold_pressed(keys: Res<ButtonInput<KeyCode>>, control: Res<ControlConfig>) -> bool {
    keys.any_just_pressed(control.hold.iter().copied())
}

/// ハードドロップキーがこの更新で押されたときに真。
pub fn hard_drop_pressed(keys: Res<ButtonInput<KeyCode>>, control: Res<ControlConfig>) -> bool {
    keys.any_just_pressed(control.hard_drop.iter().copied())
}

/// ホールドする。ホールドが行われたときだけ、次のミノを出して、自動移動を止める(DCD)。
/// ホールドキーが押されたときだけ実行する(`hold_pressed`)。
pub fn hold_system(
    handling: Res<HandlingConfig>,
    player: Single<&mut Shift, Without<GameOver>>,
    mut minos: Query<&mut Mino>,
) {
    let mut shift = player.into_inner();
    let before = minos.iter().copied().collect::<Vec<_>>();
    let held = BevyHoldService::hold(before.clone());
    // ホールドが行われたときだけ、次のミノが出る(ホールドが空だったときは Next から出す)。
    if held == before {
        return;
    }
    for (mut mino, new) in minos.iter_mut().zip(BevySpawnService::next(held)) {
        mino.set_if_neq(new);
    }
    let cut = shift.cut(&handling);
    shift.set_if_neq(cut);
}

/// 押された回転の操作を、反時計回り、時計回り、180度回転の順に行う。回転は常に SRS で、置けるかは `RotationService` が確かめる。
/// 接地中に回転できたら、ロックダウンをやり直す(`reset_lock_down`)。
pub fn rotate_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    board: Single<&Board, Without<GameOver>>,
    mut minos: Query<&mut Mino>,
) {
    let board = board.into_inner();
    let Some(mut mino) = minos
        .iter_mut()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    let operations: [(&[KeyCode], fn(Mino, &Board) -> Mino); 3] = [
        (&control.rotate_ccw, BevySuperRotationService::rotate_ccw),
        (&control.rotate_cw, BevySuperRotationService::rotate_cw),
        (&control.rotate_half, BevySuperRotationService::rotate_half),
    ];
    let rotated = operations
        .into_iter()
        .fold(*mino, |current, (codes, operate)| {
            if keys.any_just_pressed(codes.iter().copied()) {
                operate(current, board)
            } else {
                current
            }
        });
    // ミノが変わったときだけ、接地中だったならロックダウンをやり直す。
    if rotated != *mino {
        let rotated = if BevyCollisionService::check_collide(&Mino::fall(*mino), board) {
            Mino::reset_lock_down(rotated)
        } else {
            rotated
        };
        mino.set_if_neq(rotated);
    }
}

/// ミノを着地位置まで落とし、ロックダウンを確定させる。固定と次のミノの出現は、`lock_system` が行う。
/// 落としたミノを `HardDropped` で知らせる。
/// ハードドロップキーが押されたときだけ実行する(`hard_drop_pressed`)。
pub fn hard_drop_system(
    mut dropped_messages: MessageWriter<HardDropped>,
    player: Single<(&Board, &mut ScoreBoard), Without<GameOver>>,
    mut minos: Query<&mut Mino>,
) {
    let (board, mut score_board) = player.into_inner();
    let Some(mut mino) = minos
        .iter_mut()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    let (dropped, scored) = BevyPlacementService::hard_drop(*mino, board, *score_board);
    dropped_messages.write(HardDropped {
        from: *mino,
        landed: dropped,
    });
    mino.set_if_neq(dropped);
    score_board.set_if_neq(scored);
}

/// ソフトドロップのキーが押されているかを、`SoftDrop` に書く。
pub fn soft_drop_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut query: Query<&mut SoftDrop>,
) {
    let pressed = keys.any_pressed(control.soft_drop.iter().copied());
    for mut soft_drop in &mut query {
        soft_drop.set_if_neq(SoftDrop(pressed));
    }
}

/// 終了キーが押されたら、アプリを終了する。
pub fn quit_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.any_just_pressed(control.quit.iter().copied()) {
        exit.write(AppExit::Success);
    }
}

/// 左右キーに応じて、操作中のミノを左右に動かす(DAS・ARR・DCD)。
/// ホールドキーが押されたフレームでは、状態だけを更新し、ミノは動かさない。
pub fn shift_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    handling: Res<HandlingConfig>,
    time: Res<Time>,
    player: Single<(&Board, &mut Shift), Without<GameOver>>,
    mut minos: Query<&mut Mino>,
) {
    let held = |codes: &[KeyCode]| keys.any_pressed(codes.iter().copied());
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    let shift_keys = ShiftKeys {
        left_held: held(&control.shift_left),
        right_held: held(&control.shift_right),
        left_pressed: pressed(&control.shift_left),
        right_pressed: pressed(&control.shift_right),
    };
    let (board, mut shift) = player.into_inner();
    let (new_shift, shift_move) = shift.tick(shift_keys, &handling, time.delta());
    shift.set_if_neq(new_shift);
    let Some(ShiftMove { side, count }) = shift_move.filter(|_| !pressed(&control.hold)) else {
        return;
    };
    let Some(mut mino) = minos
        .iter_mut()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    let step = match side {
        Side::Left => Mino::left_shift,
        Side::Right => Mino::right_shift,
    };
    // 置けなくなったところで止める。
    let moved = (0..count)
        .try_fold(*mino, |current, _| {
            let stepped = step(current);
            if BevyCollisionService::check_collide(&stepped, board) {
                Err(current)
            } else {
                Ok(stepped)
            }
        })
        .unwrap_or_else(|stopped| stopped);
    // ミノが動いたときだけ、接地中だったならロックダウンをやり直す(`reset_lock_down`)。
    if moved != *mino {
        let moved = if BevyCollisionService::check_collide(&Mino::fall(*mino), board) {
            Mino::reset_lock_down(moved)
        } else {
            moved
        };
        mino.set_if_neq(moved);
    }
}
