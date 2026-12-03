use super::turn::{TurnQuery, apply_turn};
use crate::adapter_bevy::cui_new::config::{ControlConfig, HandlingConfig};
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiGameOver, CuiLockDown, CuiMino, CuiRotationRule, CuiShift, CuiSoftDrop,
    ShiftKeys, ShiftMove, Side,
};
use crate::adapter_bevy::cui_new::services::{
    CuiRotationService, CuiServices, RotationRuleService, Turn, finish_turn, join, split,
};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::hold::HoldService;
use crate::tetris_core::services::placement::PlacementService;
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

/// ホールドする。ホールドが行われたときだけ、書き戻して自動移動を止める(DCD)。
/// ホールドキーが押されたときだけ実行する(`hold_pressed`)。
pub fn hold_system(
    mut commands: Commands,
    handling: Res<HandlingConfig>,
    mut query: Query<TurnQuery, Without<CuiGameOver>>,
) {
    for mut turn in &mut query {
        let minos = join(Some(&turn.mino), &turn.next, &turn.hold);
        let held = CuiServices::hold(minos.clone());
        // ホールドが行われたときだけ、次のミノが出る。
        if held != minos {
            // ホールドが空だったときは、操作中のミノがなくなるので、Next から出す。
            let (mino, next, hold) = split(CuiServices::next(held));
            let new_turn = Turn {
                board: turn.board.clone(),
                score_board: *turn.score_board,
                hold,
                next,
                mino: mino.unwrap_or(*turn.mino),
                locked_out: false,
            };
            apply_turn(&mut turn, &handling, &mut commands, new_turn);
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
            let grounded = CuiServices::check_collide(&CuiMino::soft_drop(rotated), board);
            let new_lock_down = lock_down.moved(grounded);
            lock_down.set_if_neq(new_lock_down);
            mino.set_if_neq(rotated);
        }
    }
}

/// ミノを落として固定し、次のミノを出す。自動移動を止める(DCD)。
/// ハードドロップキーが押されたときだけ実行する(`hard_drop_pressed`)。
pub fn hard_drop_system(
    mut commands: Commands,
    handling: Res<HandlingConfig>,
    mut query: Query<TurnQuery, Without<CuiGameOver>>,
) {
    for mut turn in &mut query {
        let (dropped, score_board) =
            CuiServices::hard_drop(*turn.mino, &turn.board, *turn.score_board);
        let new_turn = finish_turn(
            turn.board.clone(),
            score_board,
            turn.hold.clone(),
            turn.next.clone(),
            &dropped,
        );
        apply_turn(&mut turn, &handling, &mut commands, new_turn);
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
            Side::Left => CuiMino::left_shift,
            Side::Right => CuiMino::right_shift,
        };
        // 置けなくなったところで止める。
        let moved = (0..count)
            .try_fold(*mino, |current, _| {
                let stepped = step(current);
                if CuiServices::check_collide(&stepped, board) {
                    Err(current)
                } else {
                    Ok(stepped)
                }
            })
            .unwrap_or_else(|stopped| stopped);
        // ミノが動いたときだけ、接地後の猶予を更新する。
        if moved != *mino {
            let grounded = CuiServices::check_collide(&CuiMino::soft_drop(moved), board);
            let new_lock_down = lock_down.moved(grounded);
            lock_down.set_if_neq(new_lock_down);
            mino.set_if_neq(moved);
        }
    }
}
