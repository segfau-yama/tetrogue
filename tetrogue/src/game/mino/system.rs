use crate::game::board::component::{DefeatCause, Defeated, Player};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::models::score_board::ScoreBoard;
use crate::game::core::services::collision::Collision;
use crate::game::core::services::game_over::GameOver;
use crate::game::core::services::placement::Placement;
use crate::game::core::services::rotation::normal::NormalRotation;
use crate::game::core::services::rotation::srs::SrsRotation;
use crate::game::core::services::spin::Spin;
use crate::game::mino::component::{
    GhostVisible, Gravity, GravityInterval, LockDown, RotationRule, Shift, ShiftKeys, ShiftMove,
    Side, SoftDrop,
};
use crate::game::shared::config::{BoardConfig, ControlConfig, HandlingConfig};
use crate::game::shared::message::{LockResult, Locked};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use num_complex::Complex;
use tetris_core::models::mino::MinoModel;
use tetris_core::models::score_board::ScoreBoardModel;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::game_over::GameOverService;
use tetris_core::services::placement::PlacementService;
use tetris_core::services::rotation::RotationService;
use tetris_core::services::spin::SpinService;

/// ハードドロップキーがこの更新で押されたときに真。
pub fn hard_drop_pressed(keys: Res<ButtonInput<KeyCode>>, control: Res<ControlConfig>) -> bool {
    keys.any_just_pressed(control.hard_drop.iter().copied())
}

/// 左右キーに応じて、操作中のミノを左右に動かす(DAS・ARR・DCD)。
/// 動いたミノが接地中だったなら、ロックダウンをやり直す(`reset_lock_down`)。
pub fn shift_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    handling: Res<HandlingConfig>,
    time: Res<Time>,
    player: Single<(&Board, &mut Shift), Without<Defeated>>,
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
    let Some(ShiftMove { side, count }) = shift_move else {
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
            if Collision::check_collide(&stepped, board) {
                Err(current)
            } else {
                Ok(stepped)
            }
        })
        .unwrap_or_else(|stopped| stopped);
    if moved != *mino {
        let moved = if Collision::check_collide(&Mino::fall(*mino), board) {
            Mino::reset_lock_down(moved)
        } else {
            moved
        };
        mino.set_if_neq(moved);
    }
}

/// 回転の操作: 割り当てられたキーと、回転する関数。
type Rotation<'a> = (&'a [KeyCode], fn(Mino, &Board) -> Mino);

/// 押された回転の操作を、反時計回り、時計回り、180度回転の順に行う。回転のルール(`RotationRule`)で、Normal(壁蹴りなし)か SRS(壁蹴りあり)を選ぶ。置けるかは `RotationService` が確かめる。
/// 接地中に回転できたら、ロックダウンをやり直す(`reset_lock_down`)。
pub fn rotate_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    player: Single<(&Board, &RotationRule), Without<Defeated>>,
    mut minos: Query<&mut Mino>,
) {
    let (board, rule) = player.into_inner();
    let Some(mut mino) = minos
        .iter_mut()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    let operations: [Rotation; 3] = match rule {
        RotationRule::Normal => [
            (&control.rotate_ccw, NormalRotation::rotate_ccw),
            (&control.rotate_cw, NormalRotation::rotate_cw),
            (&control.rotate_half, NormalRotation::rotate_half),
        ],
        RotationRule::Srs => [
            (&control.rotate_ccw, SrsRotation::rotate_ccw),
            (&control.rotate_cw, SrsRotation::rotate_cw),
            (&control.rotate_half, SrsRotation::rotate_half),
        ],
    };
    let rotated = operations
        .into_iter()
        .fold(*mino, |current, (codes, operate)| {
            if keys.any_just_pressed(codes.iter().copied()) {
                operate(current, board)
            } else {
                current
            }
        });
    if rotated != *mino {
        let rotated = if Collision::check_collide(&Mino::fall(*mino), board) {
            Mino::reset_lock_down(rotated)
        } else {
            rotated
        };
        mino.set_if_neq(rotated);
    }
}

/// ミノを着地位置まで落とし、ロックダウンを確定させる。固定は `lock_system` が行う。
/// ハードドロップキーが押されたときだけ実行する(`hard_drop_pressed`)。
pub fn hard_drop_system(
    player: Single<(&Board, &mut ScoreBoard), Without<Defeated>>,
    mut minos: Query<&mut Mino>,
) {
    let (board, mut score_board) = player.into_inner();
    let Some(mut mino) = minos
        .iter_mut()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    let (dropped, scored) = Placement::hard_drop(*mino, board, *score_board);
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
        soft_drop.set_if_neq(SoftDrop::new(pressed));
    }
}

/// タイマーが満了した回数だけ、操作中のミノを1マスずつ落とす。落とせなければ、残りは処理しない。
/// `SoftDrop` が真の間は、タイマーを `sdf` 倍の速さで進め、落ちたセルごとに得点を足す。`sdf` が 0 なら、先に着地まで落とす。
/// 落としたあとに接地していれば、実時間でロックダウンを進める(`tick_lock_down`)。固定は `lock_system` が行う。
pub fn gravity_system(
    time: Res<Time>,
    handling: Res<HandlingConfig>,
    player: Single<(&Board, &mut ScoreBoard, &mut Gravity, &SoftDrop), Without<Defeated>>,
    mut minos: Query<&mut Mino>,
) {
    let (board, mut score_board, mut gravity, soft_drop) = player.into_inner();
    let soft_drop = soft_drop.pressed();
    let infinite = soft_drop && handling.sdf == 0.0;
    let delta = if soft_drop && !infinite {
        time.delta().mul_f32(handling.sdf)
    } else {
        time.delta()
    };
    let times = gravity.tick(delta);
    let Some(mut mino) = minos
        .iter_mut()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    let start = if infinite {
        Placement::ghost(*mino, board)
    } else {
        *mino
    };
    let fallen = (0..times)
        .try_fold(start, |current, _| {
            let dropped = Mino::fall(current);
            if Collision::check_collide(&dropped, board) {
                Err(current)
            } else {
                Ok(dropped)
            }
        })
        .unwrap_or_else(|stopped| stopped);
    // 接地していれば、実時間でロックダウンを進める。接地していなければ、タイマーは進めない。
    let ticked = if Collision::check_collide(&Mino::fall(fallen), board) {
        Mino::tick_lock_down(fallen, time.delta())
    } else {
        fallen
    };
    let cells = if soft_drop {
        (ticked.index().i - mino.index().i).max(0)
    } else {
        0
    };
    let scored = (0..cells).fold(*score_board, |score_board, _| {
        ScoreBoard::add_soft_drop(score_board)
    });
    score_board.set_if_neq(scored);
    mino.set_if_neq(ticked);
}

/// 接地した操作中のミノのロックダウンが確定していれば(`lock` が `Some`)、固定の流れの前半を行う。
/// 順番は、接地の確認、スピンの判定、固定、ロックアウトの判定、ライン消去。
/// 空中のミノは、`count` が 0 でも固定しない(`lock` は接地を確かめないので、ここで先に確かめる)。
/// ハードドロップと自動落下(猶予の満了、やり直しの使い切り)の、どちらで確定したミノもここで固定する。
/// 固定したミノの Entity は消し、自動移動を止める(DCD)。`Locked` で、固定したミノ・マス・消えた行・結果を知らせる。
/// Next の補充と次のミノの出現は `next` の system、出したミノが置けるか(ブロックアウト)は `board` の system が行う。
pub fn lock_system(
    mut commands: Commands,
    mut locked_messages: MessageWriter<Locked>,
    handling: Res<HandlingConfig>,
    player: Single<(Entity, &mut Board, &mut ScoreBoard, &mut Shift), Without<Defeated>>,
    minos: Query<(Entity, &Mino)>,
) {
    let (player, mut board, mut score_board, mut shift) = player.into_inner();
    let Some((locking, mino)) = minos
        .iter()
        .map(|(entity, mino)| (entity, *mino))
        .find(|(_, mino)| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    if !Collision::check_collide(&Mino::fall(mino), &board) {
        return;
    }
    let spin = Spin::check_spin(&mino, &board);
    let Some(locked) = Placement::lock(&mino, (*board).clone()) else {
        return;
    };
    if GameOver::check_lock_out(&mino, &locked) {
        commands
            .entity(player)
            .insert(Defeated::new(DefeatCause::LockOut));
    }
    let rows = locked
        .rows()
        .iter()
        .enumerate()
        .filter(|(_, line)| !line.contains(&Complex::ZERO))
        .map(|(row, _)| row)
        .collect();
    let (cleared, scored) = Placement::clear(locked, *score_board, spin);
    locked_messages.write(Locked {
        mino,
        cells: mino.cells(),
        rows,
        result: LockResult::new(&score_board, &scored),
    });
    board.set_if_neq(cleared);
    score_board.set_if_neq(scored);
    commands.entity(locking).despawn();
    let cut = shift.cut(&handling);
    shift.set_if_neq(cut);
}

/// プレイヤーに、ミノの操作と固定のルールの値(`GravityInterval`、`LockDown`、`RotationRule`、`GhostVisible`)の既定値を付ける。`Player` が追加されたときに動く。
/// ルールの値は古典ルール(ロックダウンなし、壁蹴りなし)で、ゴーストは出さない。重力の間隔は設定から読む。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands, config: Res<BoardConfig>) {
    commands.entity(add.entity).insert((
        GravityInterval::new(config.gravity_seconds),
        LockDown::default(),
        RotationRule::default(),
        GhostVisible::default(),
    ));
}

/// 戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Rule`)に、ルールの値から、戦闘ごとの操作の状態を作り直す。
/// 重力のタイマー(`GravityInterval` から)、自動移動(`Shift`)、ソフトドロップ(`SoftDrop`)。ルールの値は、そのまま残す。
pub fn reset_system(
    mut commands: Commands,
    player: Single<(Entity, &GravityInterval), With<Player>>,
) {
    let (entity, interval) = *player;
    commands.entity(entity).insert((
        Gravity::new(interval),
        Shift::default(),
        SoftDrop::default(),
    ));
}
