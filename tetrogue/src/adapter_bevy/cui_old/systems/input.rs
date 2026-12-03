use crate::adapter_bevy::cui_old::config::ControlConfig;
use crate::adapter_bevy::cui_old::models::{CuiBoard, CuiGameOver, CuiHold, CuiMino, CuiNext};
use crate::adapter_bevy::cui_old::services::{CuiServices, finish_turn};
use crate::adapter_bevy::cui_old::legacy::traits::MinoService;
use crate::adapter_bevy::cui_old::legacy::traits::HoldService;
use crate::adapter_bevy::cui_old::legacy::traits::PlacementService;
use bevy::app::AppExit;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

/// 押されたキーに応じて、操作中のミノを動かすか、ホールドする。
/// ホールドは他の操作より優先し、押したフレームでは他の操作をしない。
/// 移動と回転とソフトドロップは、置けなければその操作だけを取り消す。ハードドロップは最後に行う。
pub fn game_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    mut query: Query<
        (&mut CuiBoard, &mut CuiMino, &mut CuiNext, &mut CuiHold),
        Without<CuiGameOver>,
    >,
) {
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    for (mut board, mut mino, mut next, mut hold) in &mut query {
        if pressed(&control.hold) {
            let (new_hold, new_next, new_mino) =
                CuiServices::hold(&board, *hold, next.clone(), *mino);
            hold.set_if_neq(new_hold);
            next.set_if_neq(new_next);
            mino.set_if_neq(new_mino);
            continue;
        }

        let operations: [(&[KeyCode], fn(CuiMino) -> CuiMino); 6] = [
            (&control.shift_left, CuiMino::shift_left),
            (&control.shift_right, CuiMino::shift_right),
            (&control.rotate_ccw, CuiMino::rotate_ccw),
            (&control.rotate_cw, CuiMino::rotate_cw),
            (&control.rotate_half, CuiMino::rotate_half),
            (&control.soft_drop, CuiMino::soft_drop),
        ];
        let moved = operations
            .into_iter()
            .fold(*mino, |current, (codes, operate)| {
                pressed(codes)
                    .then(|| operate(current))
                    .filter(|moved| CuiServices::is_valid(&board, moved))
                    .unwrap_or(current)
            });

        if pressed(&control.hard_drop) {
            let dropped = CuiServices::hard_drop(&board, moved);
            let (new_board, new_hold, new_next, new_mino) =
                finish_turn(board.clone(), *hold, next.clone(), &dropped);
            board.set_if_neq(new_board);
            hold.set_if_neq(new_hold);
            next.set_if_neq(new_next);
            mino.set_if_neq(new_mino);
        } else {
            mino.set_if_neq(moved);
        }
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
