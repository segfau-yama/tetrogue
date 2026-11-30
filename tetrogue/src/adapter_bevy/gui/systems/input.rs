use super::turn::{TurnQuery, apply_turn, count_lock};
use crate::adapter_bevy::core::services::BevySpinService;
use crate::adapter_bevy::gui::config::{ControlConfig, HandlingConfig};
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiGameOver, GuiLockDown, GuiLocked, GuiMino, GuiOperation, GuiRotationRule,
    GuiShift, GuiSoftDrop, ShiftKeys, ShiftMove, Side,
};
use crate::adapter_bevy::gui::services::{
    GuiRotationService, GuiServices, RotationRuleService, finish_turn,
};
use crate::tetris_core::models::mino::MinoService;
use crate::tetris_core::services::hold::HoldService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::rotation::RotationService;
use crate::tetris_core::services::spin::SpinService;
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

/// ホールドする。ホールドが行われたときだけ、書き戻して自動移動を止める(DCD)。
/// ホールドキーが押されたときだけ実行する(`hold_pressed`)。
pub fn hold_system(
    handling: Res<HandlingConfig>,
    mut query: Query<TurnQuery, Without<GuiGameOver>>,
) {
    for mut turn in &mut query {
        let (new_hold, new_next, new_mino) =
            GuiServices::hold(&turn.board, *turn.hold, turn.next.clone(), *turn.mino);
        // ホールドが行われたときだけ、次のミノが出る。
        if new_hold != *turn.hold {
            let new_board = turn.board.clone();
            apply_turn(
                &mut turn,
                &handling,
                (new_board, new_hold, new_next, new_mino),
            );
        }
    }
}

/// 押された回転の操作を、反時計回り、時計回り、180度回転の順に行う。
/// Entity の `GuiRotationRule` が `S::RULE` のものだけを処理する。置けるかは確かめない。
/// 回転が成功したら、回転 1 回ごとに前後のミノを比べて、最後の操作(T-Spin の判定用)を記録する。
pub fn rotate_system<S: RotationRuleService + 'static>(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut query: Query<
        (
            &GuiBoard,
            &mut GuiMino,
            &mut GuiLockDown,
            &mut GuiOperation,
            &GuiRotationRule,
        ),
        Without<GuiGameOver>,
    >,
) {
    let operations: [(&[KeyCode], fn(&GuiBoard, GuiMino) -> GuiMino); 3] = [
        (&control.rotate_ccw, GuiRotationService::<S>::rotate_ccw),
        (&control.rotate_cw, GuiRotationService::<S>::rotate_cw),
        (&control.rotate_half, GuiRotationService::<S>::rotate_half),
    ];
    for (board, mut mino, mut lock_down, mut operation, rule) in &mut query {
        if *rule != S::RULE {
            continue;
        }
        let (rotated, new_operation) = operations.into_iter().fold(
            (*mino, *operation),
            |(current, record), (codes, operate)| {
                if keys.any_just_pressed(codes.iter().copied()) {
                    let next = operate(board, current);
                    let record = BevySpinService::rotated(record.0, &current, &next);
                    (next, GuiOperation(record))
                } else {
                    (current, record)
                }
            },
        );
        operation.set_if_neq(new_operation);
        // ミノが変わったときだけ、接地後の猶予を更新する。
        if rotated != *mino {
            let grounded = !GuiServices::is_valid(board, &rotated.soft_drop());
            let new_lock_down = lock_down.moved(grounded);
            lock_down.set_if_neq(new_lock_down);
            mino.set_if_neq(rotated);
        }
    }
}

/// ミノを落として固定し、次のミノを出す。自動移動を止める(DCD)。
/// ハードドロップキーが押されたときだけ実行する(`hard_drop_pressed`)。
pub fn hard_drop_system(
    handling: Res<HandlingConfig>,
    mut locked: MessageWriter<GuiLocked>,
    mut query: Query<TurnQuery, Without<GuiGameOver>>,
) {
    for mut turn in &mut query {
        let dropped = GuiServices::hard_drop(&turn.board, *turn.mino);
        let from = *turn.mino;
        count_lock(&mut turn, &mut locked, &from, &dropped, true);
        let new_turn = finish_turn(turn.board.clone(), *turn.hold, turn.next.clone(), &dropped);
        apply_turn(&mut turn, &handling, new_turn);
    }
}

/// ソフトドロップのキーが押されているかを、`GuiSoftDrop` に書く。
pub fn soft_drop_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut query: Query<&mut GuiSoftDrop>,
) {
    let pressed = keys.any_pressed(control.soft_drop.iter().copied());
    for mut soft_drop in &mut query {
        soft_drop.set_if_neq(GuiSoftDrop(pressed));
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
        (
            &GuiBoard,
            &mut GuiMino,
            &mut GuiShift,
            &mut GuiLockDown,
            &mut GuiOperation,
        ),
        Without<GuiGameOver>,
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
    for (board, mut mino, mut shift, mut lock_down, mut operation) in &mut query {
        let (new_shift, shift_move) = shift.tick(shift_keys, &handling, time.delta());
        shift.set_if_neq(new_shift);
        let Some(ShiftMove { side, count }) = shift_move.filter(|_| !hold_pressed) else {
            continue;
        };
        let step = match side {
            Side::Left => GuiMino::shift_left,
            Side::Right => GuiMino::shift_right,
        };
        // 置けなくなったところで止める。
        let moved = (0..count)
            .try_fold(*mino, |current, _| {
                let stepped = step(current);
                if GuiServices::is_valid(&board, &stepped) {
                    Ok(stepped)
                } else {
                    Err(current)
                }
            })
            .unwrap_or_else(|stopped| stopped);
        // ミノが動いたときだけ、接地後の猶予を更新し、最後の操作の記録を消す。
        if moved != *mino {
            let grounded = !GuiServices::is_valid(board, &moved.soft_drop());
            let new_lock_down = lock_down.moved(grounded);
            lock_down.set_if_neq(new_lock_down);
            operation.set_if_neq(GuiOperation(BevySpinService::moved(
                operation.0,
                &mino,
                &moved,
            )));
            mino.set_if_neq(moved);
        }
    }
}
