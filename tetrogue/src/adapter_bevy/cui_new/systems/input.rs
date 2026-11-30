use super::turn::apply_turn;
use crate::adapter_bevy::cui_new::config::{ControlConfig, HandlingConfig};
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiGameOver, CuiHold, CuiLockDown, CuiMino, CuiNext, CuiRotationRule, CuiShift,
    CuiSoftDrop, ShiftKeys, ShiftMove, Side,
};
use crate::adapter_bevy::cui_new::services::{
    CuiRotationService, CuiServices, RotationRuleService, finish_turn,
};
use crate::tetris_core::models::mino::MinoService;
use crate::tetris_core::services::hold::HoldService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::rotation::RotationService;
use bevy::app::AppExit;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// ホールドキーがこの更新で押されていないときに真。
pub fn hold_not_pressed(keys: Res<ButtonInput<KeyCode>>, control: Res<ControlConfig>) -> bool {
    !keys.any_just_pressed(control.hold.iter().copied())
}

/// ホールドキーが押されたら、ホールドする。ホールドが行われたときだけ、書き戻して自動移動を止める(DCD)。
pub fn hold_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    handling: Res<HandlingConfig>,
    mut query: Query<
        (
            &mut CuiBoard,
            &mut CuiMino,
            &mut CuiNext,
            &mut CuiHold,
            &mut CuiShift,
            &mut CuiLockDown,
        ),
        Without<CuiGameOver>,
    >,
) {
    if !keys.any_just_pressed(control.hold.iter().copied()) {
        return;
    }
    for (mut board, mut mino, mut next, mut hold, mut shift, mut lock_down) in &mut query {
        let (new_hold, new_next, new_mino) = CuiServices::hold(&board, *hold, next.clone(), *mino);
        // ホールドが行われたときだけ、次のミノが出る。
        if new_hold != *hold {
            let new_board = board.clone();
            apply_turn(
                &mut board,
                &mut hold,
                &mut next,
                &mut mino,
                &mut shift,
                &mut lock_down,
                &handling,
                (new_board, new_hold, new_next, new_mino),
            );
        }
    }
}

/// 押された回転の操作を、反時計回り、時計回り、180度回転の順に行う。
/// Entity の `CuiRotationRule` が `S::RULE` のものだけを処理する。置けるかは確かめない。
pub fn rotate_system<S: RotationRuleService + 'static>(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut query: Query<
        (&CuiBoard, &mut CuiMino, &mut CuiLockDown, &CuiRotationRule),
        Without<CuiGameOver>,
    >,
) {
    let operations: [(&[KeyCode], fn(&CuiBoard, CuiMino) -> CuiMino); 3] = [
        (&control.rotate_ccw, CuiRotationService::<S>::rotate_ccw),
        (&control.rotate_cw, CuiRotationService::<S>::rotate_cw),
        (&control.rotate_half, CuiRotationService::<S>::rotate_half),
    ];
    for (board, mut mino, mut lock_down, rule) in &mut query {
        if *rule != S::RULE {
            continue;
        }
        let rotated = operations
            .into_iter()
            .fold(*mino, |current, (codes, operate)| {
                if keys.any_just_pressed(codes.iter().copied()) {
                    operate(board, current)
                } else {
                    current
                }
            });
        // ミノが変わったときだけ、接地後の猶予を更新する。
        if rotated != *mino {
            let grounded = !CuiServices::is_valid(board, &rotated.soft_drop());
            let new_lock_down = lock_down.moved(grounded);
            lock_down.set_if_neq(new_lock_down);
            mino.set_if_neq(rotated);
        }
    }
}

/// ハードドロップキーが押されたら、ミノを落として固定し、次のミノを出す。自動移動を止める(DCD)。
pub fn hard_drop_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    handling: Res<HandlingConfig>,
    mut query: Query<
        (
            &mut CuiBoard,
            &mut CuiMino,
            &mut CuiNext,
            &mut CuiHold,
            &mut CuiShift,
            &mut CuiLockDown,
        ),
        Without<CuiGameOver>,
    >,
) {
    if !keys.any_just_pressed(control.hard_drop.iter().copied()) {
        return;
    }
    for (mut board, mut mino, mut next, mut hold, mut shift, mut lock_down) in &mut query {
        let dropped = CuiServices::hard_drop(&board, *mino);
        let turn = finish_turn(board.clone(), *hold, next.clone(), &dropped);
        apply_turn(
            &mut board,
            &mut hold,
            &mut next,
            &mut mino,
            &mut shift,
            &mut lock_down,
            &handling,
            turn,
        );
    }
}

/// ソフトドロップのキーが押されているかを、`CuiSoftDrop` に書く。
pub fn soft_drop_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut query: Query<&mut CuiSoftDrop>,
) {
    let pressed = keys.any_pressed(control.soft_drop.iter().copied());
    for mut soft_drop in &mut query {
        soft_drop.set_if_neq(CuiSoftDrop(pressed));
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
    mut query: Query<
        (&CuiBoard, &mut CuiMino, &mut CuiShift, &mut CuiLockDown),
        Without<CuiGameOver>,
    >,
) {
    let held = |codes: &[KeyCode]| keys.any_pressed(codes.iter().copied());
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    let shift_keys = ShiftKeys {
        left_held: held(&control.shift_left),
        right_held: held(&control.shift_right),
        left_pressed: pressed(&control.shift_left),
        right_pressed: pressed(&control.shift_right),
    };
    let hold_pressed = pressed(&control.hold);
    for (board, mut mino, mut shift, mut lock_down) in &mut query {
        let (new_shift, shift_move) = shift.tick(shift_keys, &handling, time.delta());
        shift.set_if_neq(new_shift);
        let Some(ShiftMove { side, count }) = shift_move.filter(|_| !hold_pressed) else {
            continue;
        };
        let step = match side {
            Side::Left => CuiMino::shift_left,
            Side::Right => CuiMino::shift_right,
        };
        // 置けなくなったところで止める。
        let moved = (0..count)
            .try_fold(*mino, |current, _| {
                let stepped = step(current);
                if CuiServices::is_valid(&board, &stepped) {
                    Ok(stepped)
                } else {
                    Err(current)
                }
            })
            .unwrap_or_else(|stopped| stopped);
        // ミノが動いたときだけ、接地後の猶予を更新する。
        if moved != *mino {
            let grounded = !CuiServices::is_valid(board, &moved.soft_drop());
            let new_lock_down = lock_down.moved(grounded);
            lock_down.set_if_neq(new_lock_down);
            mino.set_if_neq(moved);
        }
    }
}
