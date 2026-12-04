use crate::game::board::component::{DefeatCause, Defeated, Field};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Mino, MinoState};
use crate::game::core::models::score_board::ScoreBoard;
use crate::game::core::services::collision::Collision;
use crate::game::core::services::game_over::GameOver;
use crate::game::core::services::logic::mino::MinoService;
use crate::game::core::services::logic::score_board::ScoreBoardService;
use crate::game::core::services::placement::Placement;
use crate::game::core::services::spin::Spin;
use crate::game::mino::component::{
    Controller, Ghost, Gravity, GravityInterval, LOCK_DOWN_LIMIT, LOCK_TIME, LockDown,
    LockDownRule, RESETS_PER_STACK, Shift, ShiftKeys, ShiftMove, Side, SoftDrop, Srs,
};
use crate::game::shared::component::{Caption, Limit, Player, Price, Relic};
use crate::game::shared::config::{BoardConfig, ControlConfig, HandlingConfig};
use crate::game::shared::message::{LockResult, Locked};
use crate::game::shared::schedule::AppState;
use bevy::ecs::query::QueryFilter;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetris_core::logic::mino::MinoLogic;
use tetris_core::logic::score_board::ScoreBoardLogic;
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
    board: Single<&Board, Without<Defeated>>,
    mut shift: Single<&mut Shift>,
    mut minos: Query<&mut Mino>,
) {
    let board = *board;
    let held = |codes: &[KeyCode]| keys.any_pressed(codes.iter().copied());
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    let shift_keys = ShiftKeys {
        left_held: held(&control.shift_left),
        right_held: held(&control.shift_right),
        left_pressed: pressed(&control.shift_left),
        right_pressed: pressed(&control.shift_right),
    };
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
        Side::Left => MinoService::left_shift,
        Side::Right => MinoService::right_shift,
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
        let moved = if Collision::check_collide(&MinoService::fall(*mino), board) {
            MinoService::reset_lock_down(moved)
        } else {
            moved
        };
        mino.set_if_neq(moved);
    }
}

/// 回転の操作: 割り当てられたキーと、回転する関数。
type Rotation<'a> = (&'a [KeyCode], fn(Mino, &Board) -> Mino);

/// 回転のルール `R` の、反時計回り、時計回り、180度回転の操作(キーと関数)。
fn operations<R: RotationService<Mino = Mino, Board = Board>>(
    control: &ControlConfig,
) -> [Rotation<'_>; 3] {
    [
        (&control.rotate_ccw, R::rotate_ccw),
        (&control.rotate_cw, R::rotate_cw),
        (&control.rotate_half, R::rotate_half),
    ]
}

/// 押された回転の操作を、反時計回り、時計回り、180度回転の順に行う。回転のルールは、`Srs` の有無で選ぶ。`Srs` があれば SRS(壁蹴りあり。`SrsRotation`)、なければ壁蹴りなし(`NormalRotation`)。同じ system を、`R` と `Rule`(`Player` の絞り込み)を変えて2回登録し、合うほうだけが動く。置けるかは `RotationService` が確かめる。
/// 接地中に回転できたら、ロックダウンをやり直す(`reset_lock_down`)。
pub fn rotate_system<R: RotationService<Mino = Mino, Board = Board>, Rule: QueryFilter>(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    board: Single<&Board, Without<Defeated>>,
    _rule: Single<(), (With<Player>, Rule)>,
    mut minos: Query<&mut Mino>,
) {
    let board = *board;
    let Some(mut mino) = minos
        .iter_mut()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    let rotated = operations::<R>(&control)
        .into_iter()
        .fold(*mino, |current, (codes, operate)| {
            if keys.any_just_pressed(codes.iter().copied()) {
                operate(current, board)
            } else {
                current
            }
        });
    if rotated != *mino {
        let rotated = if Collision::check_collide(&MinoService::fall(*mino), board) {
            MinoService::reset_lock_down(rotated)
        } else {
            rotated
        };
        mino.set_if_neq(rotated);
    }
}

/// ミノを着地位置まで落とし、ロックダウンを確定させる。固定は `lock_system` が行う。
/// ハードドロップキーが押されたときだけ実行する(`hard_drop_pressed`)。
pub fn hard_drop_system(
    board: Single<&Board, Without<Defeated>>,
    mut score_board: Single<&mut ScoreBoard>,
    mut minos: Query<&mut Mino>,
) {
    let board = *board;
    let Some(mut mino) = minos
        .iter_mut()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    let (dropped, scored) = Placement::hard_drop(*mino, board, **score_board);
    mino.set_if_neq(dropped);
    score_board.set_if_neq(scored);
}

/// ソフトドロップのキーが押されているかを、`SoftDrop` に書く。敗北したら止まる。
pub fn soft_drop_system(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    _field: Single<(), (With<Field>, Without<Defeated>)>,
    mut soft_drop: Single<&mut SoftDrop>,
) {
    let pressed = keys.any_pressed(control.soft_drop.iter().copied());
    soft_drop.set_if_neq(SoftDrop::new(pressed));
}

/// タイマーが満了した回数だけ、操作中のミノを1マスずつ落とす。落とせなければ、残りは処理しない。
/// `SoftDrop` が真の間は、タイマーを `sdf` 倍の速さで進め、落ちたセルごとに得点を足す。`sdf` が 0 なら、先に着地まで落とす。
/// 落としたあとに接地していれば、実時間でロックダウンを進める(`tick_lock_down`)。固定は `lock_system` が行う。
pub fn gravity_system(
    time: Res<Time>,
    handling: Res<HandlingConfig>,
    board: Single<&Board, Without<Defeated>>,
    mut score_board: Single<&mut ScoreBoard>,
    controller: Single<(&mut Gravity, &SoftDrop)>,
    mut minos: Query<&mut Mino>,
) {
    let (mut gravity, soft_drop) = controller.into_inner();
    let board = *board;
    let Some(mut mino) = minos
        .iter_mut()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    let soft_drop = soft_drop.pressed();
    let infinite = soft_drop && handling.sdf == 0.0;
    let delta = if soft_drop && !infinite {
        time.delta().mul_f32(handling.sdf)
    } else {
        time.delta()
    };
    let times = gravity.tick(delta);
    let start = if infinite {
        Placement::ghost(*mino, board)
    } else {
        *mino
    };
    let fallen = (0..times)
        .try_fold(start, |current, _| {
            let dropped = MinoService::fall(current);
            if Collision::check_collide(&dropped, board) {
                Err(current)
            } else {
                Ok(dropped)
            }
        })
        .unwrap_or_else(|stopped| stopped);
    // 接地していれば、実時間でロックダウンを進める。接地していなければ、タイマーは進めない。
    let ticked = if Collision::check_collide(&MinoService::fall(fallen), board) {
        MinoService::tick_lock_down(fallen, time.delta())
    } else {
        fallen
    };
    let cells = if soft_drop {
        (ticked.index().i - mino.index().i).max(0)
    } else {
        0
    };
    let scored = (0..cells).fold(**score_board, |score_board, _| {
        ScoreBoardService::add_soft_drop(score_board)
    });
    score_board.set_if_neq(scored);
    mino.set_if_neq(ticked);
}

/// 接地した操作中のミノのロックダウンが確定していれば(`lock` が `Some`)、固定の流れの前半を行う。
/// 順番は、接地の確認、スピンの判定、固定、ロックアウトの判定、ライン消去。
/// 空中のミノは、`count` が 0 でも固定しない(`lock` は接地を確かめないので、ここで先に確かめる)。
/// ハードドロップと自動落下(猶予の満了、やり直しの使い切り)の、どちらで確定したミノもここで固定する。
/// 固定したミノの Entity は消し、自動移動を止める(DCD)。ロックアウトなら、盤面(`Field`)に `Defeated` を付ける。`Locked` で、固定したミノ・マス・消えた行・結果を知らせる。
/// Next の補充と次のミノの出現は `next` の system、出したミノが置けるか(ブロックアウト)は `board` の system が行う。
pub fn lock_system(
    mut commands: Commands,
    mut locked_messages: MessageWriter<Locked>,
    handling: Res<HandlingConfig>,
    field: Single<(Entity, &mut Board), Without<Defeated>>,
    mut score_board: Single<&mut ScoreBoard>,
    mut shift: Single<&mut Shift>,
    minos: Query<(Entity, &Mino)>,
) {
    let (field, mut board) = field.into_inner();
    let Some((locking, mino)) = minos
        .iter()
        .map(|(entity, mino)| (entity, *mino))
        .find(|(_, mino)| matches!(mino.state(), MinoState::Move { .. }))
    else {
        return;
    };
    if !Collision::check_collide(&MinoService::fall(mino), &board) {
        return;
    }
    let is_spin = Spin::check_spin(&mino, &board);
    let Some(locked) = Placement::lock(&mino, (*board).clone()) else {
        return;
    };
    if GameOver::check_lock_out(&mino, &locked) {
        commands
            .entity(field)
            .insert(Defeated::new(DefeatCause::LockOut));
    }
    let rows = locked.clear_rows();
    let (cleared, scored) = Placement::clear(locked, **score_board, is_spin.then_some(&mino));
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

/// プレイヤーに、ミノの操作と固定のルールの値(`GravityInterval`、`LockDownRule`)の基準値を付ける。`Player` が追加されたときに動く。
/// 基準値は古典ルール(ロックダウンなし)。壁蹴り(`Srs`)とゴースト(`Ghost`)の印は付けない(ないのが古典ルール)。重力の間隔は設定から読む。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands, config: Res<BoardConfig>) {
    commands.entity(add.entity).insert((
        GravityInterval::new(config.gravity_seconds),
        LockDownRule::default(),
    ));
}

/// レリックの定義(SRS、ロックダウン、ゴースト)を作る(`Startup`)。アプリの間ずっと残る。`Name` はセーブに残す名前なので、変えない。
pub fn relic_define_system(mut commands: Commands) {
    commands.spawn((
        Relic,
        Srs,
        Limit::new(1),
        Price::new(300),
        Caption::new("SRS", "SRS", "回転で壁蹴りができる"),
        Name::new("srs"),
    ));
    commands.spawn((
        Relic,
        LockDown::new(LOCK_TIME),
        Limit::new(LOCK_DOWN_LIMIT),
        Price::new(100),
        Caption::new(
            "ロックダウン",
            "LD",
            "接地しても0.5秒は固定されない。重ねるごとに、やり直しが3回増える",
        ),
        Name::new("lock_down"),
    ));
    commands.spawn((
        Relic,
        Ghost,
        Limit::new(1),
        Price::new(100),
        Caption::new("ゴースト", "GHOST", "落ちる位置が影で見える"),
        Name::new("ghost"),
    ));
}

/// 戦闘の開始時(`EnterSet::Build`)に、`Player` の子のロックダウン(`LockDown`)の数から、`LockDownRule` を作り直す。
/// 0個なら古典ルール(機会 0・猶予 0)。n 個なら、機会は `1 + RESETS_PER_STACK * (n - 1)`、猶予は(どれも同じなので)どれか1つのもの。
/// 定義(親を持たない)は数えない。
pub fn lock_down_system(
    mut commands: Commands,
    player: Single<Entity, With<Player>>,
    sources: Query<(&ChildOf, &LockDown)>,
) {
    let mut owned = sources
        .iter()
        .filter(|(child_of, _)| child_of.parent() == *player)
        .map(|(_, lock_down)| lock_down.time());
    let rule = owned.next().map_or_else(LockDownRule::default, |time| {
        let extra = u32::try_from(owned.count()).unwrap_or(u32::MAX);
        LockDownRule::new(
            RESETS_PER_STACK.saturating_mul(extra).saturating_add(1),
            time,
        )
    });
    commands.entity(*player).insert(rule);
}

/// 戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Spawn`)に、操作の Entity(`Controller`)を作る。戦闘が終わると消える。
/// 重力のタイマー(`GravityInterval` から)、自動移動(`Shift`)、ソフトドロップ(`SoftDrop`)を、新しい状態で持つ。
pub fn controller_spawn_system(
    mut commands: Commands,
    interval: Single<&GravityInterval, With<Player>>,
) {
    commands.spawn((
        Controller,
        Gravity::new(*interval),
        Shift::default(),
        SoftDrop::default(),
        DespawnOnExit(AppState::Battle),
    ));
}
