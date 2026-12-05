use crate::game::board::component::{DefeatCause, Defeated, Field};
use crate::game::core::adapter::{ActiveMino, ActiveMinoReadOnly};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::Mino;
use crate::game::core::models::score_board::ScoreBoard;
use crate::game::core::services::collision::Collision;
use crate::game::core::services::game_over::GameOver;
use crate::game::core::services::logic::mino::MinoService;
use crate::game::core::services::logic::score_board::ScoreBoardService;
use crate::game::core::services::placement::Placement;
use crate::game::core::services::spin::Spin;
use crate::game::mino::component::{
    Controller, FallSpeed, FastFall, Ghost, Gravity, GravityInterval, LOCK_DOWN_LIMIT, LockDown,
    LockDownRule, NoRotateCcw, RESETS_PER_STACK, Shift, ShiftKeys, ShiftMove, Side, SoftDrop, Srs,
};
use crate::game::score::component::ClearBonus;
use crate::game::shared::component::{
    ActiveEffect, Caption, Card, Debuff, Group, Limit, Player, Price, Relic,
};
use crate::game::shared::config::{BoardConfig, ControlConfig, HandlingConfig};
use crate::game::shared::message::{HardDropped, LockResult, Locked};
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
    active: Option<Single<ActiveMino>>,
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
    let Some(mut active) = active else {
        return;
    };
    let current = active.mino();
    let step = match side {
        Side::Left => MinoService::left_shift,
        Side::Right => MinoService::right_shift,
    };
    // 置けなくなったところで止める。
    let moved = (0..count)
        .try_fold(current, |current, _| {
            let stepped = step(current);
            if Collision::check_collide(&stepped, board) {
                Err(current)
            } else {
                Ok(stepped)
            }
        })
        .unwrap_or_else(|stopped| stopped);
    if moved != current {
        let moved = if Collision::check_collide(&MinoService::fall(current), board) {
            MinoService::reset_lock_down(moved)
        } else {
            moved
        };
        active.set(moved);
    }
}

/// 回転の操作: 割り当てられたキーと、回転する関数。
type Rotation<'a> = (&'a [KeyCode], fn(Mino, &Board) -> Mino);

/// 回転のルール `R` の、反時計回り、時計回り、180度回転の操作(キーと関数)。
/// `allow_ccw` が偽のときは、反時計回りのキーを空にして入力を無視する。
fn operations<R: RotationService<Mino = Mino, Board = Board>>(
    control: &ControlConfig,
    allow_ccw: bool,
) -> [Rotation<'_>; 3] {
    [
        (
            if allow_ccw { &control.rotate_ccw } else { &[] },
            R::rotate_ccw,
        ),
        (&control.rotate_cw, R::rotate_cw),
        (&control.rotate_half, R::rotate_half),
    ]
}

/// 押された回転の操作を、反時計回り、時計回り、180度回転の順に行う。回転のルールは、`Srs` の有無で選ぶ。`Srs` があれば SRS(壁蹴りあり。`SrsRotation`)、なければ壁蹴りなし(`NormalRotation`)。同じ system を、`R` と `Rule`(`Player` の絞り込み)を変えて2回登録し、合うほうだけが動く。置けるかは `RotationService` が確かめる。
/// `NoRotateCcw` のデバフが発動しているか、`Player` に付いている(代償カード)間は、反時計回り回転の入力を無視する。
/// 接地中に回転できたら、ロックダウンをやり直す(`reset_lock_down`)。
pub fn rotate_system<R: RotationService<Mino = Mino, Board = Board>, Rule: QueryFilter>(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlConfig>,
    board: Single<&Board, Without<Defeated>>,
    _rule: Single<(), (With<Player>, Rule)>,
    no_ccw: Query<(), (With<NoRotateCcw>, ActiveEffect)>,
    mut active: Single<ActiveMino>,
) {
    let board = *board;
    let current = active.mino();
    let rotated = operations::<R>(&control, no_ccw.is_empty())
        .into_iter()
        .fold(current, |current, (codes, operate)| {
            if keys.any_just_pressed(codes.iter().copied()) {
                operate(current, board)
            } else {
                current
            }
        });
    if rotated != current {
        let rotated = if Collision::check_collide(&MinoService::fall(current), board) {
            MinoService::reset_lock_down(rotated)
        } else {
            rotated
        };
        active.set(rotated);
    }
}

/// ミノを着地位置まで落とし、ロックダウンを確定させる。固定は `lock_system` が行う。
/// ハードドロップキーが押されたときだけ実行する(`hard_drop_pressed`)。
pub fn hard_drop_system(
    board: Single<&Board, Without<Defeated>>,
    mut score_board: Single<&mut ScoreBoard>,
    mut active: Single<ActiveMino>,
    mut hard_dropped: MessageWriter<HardDropped>,
) {
    let board = *board;
    let before = active.mino();
    let (dropped, scored) = Placement::hard_drop(before, board, **score_board);
    hard_dropped.write(HardDropped {
        before,
        after: dropped,
    });
    active.set(dropped);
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
/// `FastFall` のデバフが発動しているか、`Player` に付いている(代償カード)間は、タイマーの進み方を倍率ぶん速める(`SoftDrop` 中も `speed * sdf` 倍)。
/// `SoftDrop` が真の間は、タイマーを `sdf` 倍の速さで進め、落ちたセルごとに得点を足す。`sdf` が 0 なら、先に着地まで落とす。
/// 落としたあとに接地していれば、実時間でロックダウンを進める(`tick_lock_down`)。固定は `lock_system` が行う。
pub fn gravity_system(
    time: Res<Time>,
    handling: Res<HandlingConfig>,
    board: Single<&Board, Without<Defeated>>,
    mut score_board: Single<&mut ScoreBoard>,
    controller: Single<(&mut Gravity, &SoftDrop)>,
    fast_fall: Query<&FastFall, ActiveEffect>,
    mut active: Single<ActiveMino>,
) {
    let (mut gravity, soft_drop) = controller.into_inner();
    let board = *board;
    let current = active.mino();
    let soft_drop = soft_drop.pressed();
    let infinite = soft_drop && handling.sdf == 0.0;
    let speed = fast_fall
        .iter()
        .fold(1.0_f32, |acc, fast| acc * fast.multiplier());
    let factor = if soft_drop && !infinite {
        speed * handling.sdf
    } else {
        speed
    };
    let delta = if factor == 1.0 {
        time.delta()
    } else {
        time.delta().mul_f32(factor)
    };
    let times = gravity.tick(delta);
    let start = if infinite {
        Placement::ghost(current, board)
    } else {
        current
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
        (ticked.index().i - current.index().i).max(0)
    } else {
        0
    };
    let scored = (0..cells).fold(**score_board, |score_board, _| {
        ScoreBoardService::add_soft_drop(score_board)
    });
    score_board.set_if_neq(scored);
    active.set(ticked);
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
    active: Single<(Entity, ActiveMinoReadOnly)>,
) {
    let (field, mut board) = field.into_inner();
    let (locking, active) = active.into_inner();
    let mino = active.mino();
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
/// ロックダウンの基準値は、機会 1・猶予 0.5 秒(`LockDownRule::default`)。壁蹴り(`Srs`)とゴースト(`Ghost`)の印は付けない(ないのが古典ルール)。重力の間隔は設定から読む。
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
        LockDown::new(RESETS_PER_STACK),
        Limit::new(LOCK_DOWN_LIMIT),
        Price::new(100),
        Caption::new("ロックダウン", "LD", "接地後のやり直しが3回増える"),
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

/// デバフの定義(加速、回転制限)を作る(`Startup`)。アプリの間ずっと残る。
pub fn debuff_define_system(mut commands: Commands) {
    commands.spawn((
        Debuff,
        FastFall::new(2.0),
        Caption::new("加速", "FAST", "自動落下の速度が2倍になる"),
        Name::new("fast_fall"),
    ));
    commands.spawn((
        Debuff,
        NoRotateCcw,
        Caption::new("回転制限", "NOCCW", "反時計回り回転ができない"),
        Name::new("no_rotate_ccw"),
    ));
}

/// 代償つき強化カードの定義(回転制限の代償、落下加速の代償)を作る(`Startup`)。アプリの間ずっと残る。`Name` はセーブに残す名前なので、変えない。
pub fn card_define_system(mut commands: Commands) {
    commands.spawn((
        Card,
        NoRotateCcw,
        ClearBonus::new(40),
        Group::new("tradeoff"),
        Limit::new(1),
        Caption::new(
            "回転制限の代償",
            "NOCCW",
            "反時計回り回転ができない代わりに、消去スコア +40%",
        ),
        Name::new("tradeoff_no_rotate_ccw"),
    ));
    commands.spawn((
        Card,
        FallSpeed::new(0.5),
        ClearBonus::new(25),
        Group::new("tradeoff"),
        Limit::new(5),
        Caption::new(
            "落下加速の代償",
            "FAST",
            "1レベルごとに自動落下 +50% の代わりに、消去スコア +25%",
        ),
        Name::new("tradeoff_fast_fall"),
    ));
}

/// 戦闘の開始時(`EnterSet::Build`)に、`Player` の子のロックダウン(`LockDown`)の数から、`LockDownRule` を作り直す。
/// 機会は、基準(`LockDownRule::default`。機会 1・猶予 0.5 秒)に、子のロックダウンのやり直しの回数(`resets`)を足したもの。
/// 定義(親を持たない)は数えない。
pub fn lock_down_system(
    mut commands: Commands,
    player: Single<Entity, With<Player>>,
    sources: Query<(&ChildOf, &LockDown)>,
) {
    let base = LockDownRule::default();
    let resets = sources
        .iter()
        .filter(|(child_of, _)| child_of.parent() == *player)
        .fold(0u32, |sum, (_, lock_down)| {
            sum.saturating_add(lock_down.resets())
        });
    commands.entity(*player).insert(LockDownRule::new(
        base.count().saturating_add(resets),
        base.time(),
    ));
}

/// 戦闘の開始時(`EnterSet::Build`)に、`Player` の子の `FallSpeed` の合計から、`Player` の `FastFall` を付け直す。
/// 合計が 0 より大きければ `FastFall::new(1.0 + 合計)` を付け、0 なら外す。定義(親を持たない)は数えない。
pub fn fast_fall_system(
    mut commands: Commands,
    player: Single<Entity, With<Player>>,
    sources: Query<(&ChildOf, &FallSpeed)>,
) {
    let total = sources
        .iter()
        .filter(|(child_of, _)| child_of.parent() == *player)
        .fold(0.0_f32, |sum, (_, speed)| sum + speed.extra());
    if total > 0.0 {
        commands.entity(*player).insert(FastFall::new(1.0 + total));
    } else {
        commands.entity(*player).remove::<FastFall>();
    }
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
