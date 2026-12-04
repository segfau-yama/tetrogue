use crate::fixtures::{mino, mino_with_lock, next_mino};
use std::time::Duration;
use tetris_core::logic::mino::MinoLogic;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::game::core::services::logic::mino::MinoService;

fn state_of(mino: &Mino) -> (u32, Duration, Duration, Option<Direction>) {
    match mino.state() {
        MinoState::Move {
            count,
            timer,
            lock_time,
            last_rotation,
            ..
        } => (count, timer, lock_time, last_rotation),
        state => panic!("move 状態ではない: {state:?}"),
    }
}

#[test]
fn 左右と下への移動() {
    let base = mino(MinoKind::T, 4, 4, Direction::North);
    assert_eq!(MinoService::left_shift(base).index(), Index { i: 4, j: 3 });
    assert_eq!(MinoService::right_shift(base).index(), Index { i: 4, j: 5 });
    assert_eq!(MinoService::soft_drop(base).index(), Index { i: 5, j: 4 });
    assert_eq!(MinoService::fall(base).index(), Index { i: 5, j: 4 });
}

#[test]
fn 移動は元のミノを書き換えない() {
    let base = mino(MinoKind::T, 4, 4, Direction::North);
    let _ = MinoService::left_shift(base);
    assert_eq!(base.index(), Index { i: 4, j: 4 });
}

#[test]
fn 回転は向きを変えて回転を記録する() {
    let base = mino(MinoKind::T, 0, 0, Direction::North);
    let cw = MinoService::rotate_cw(base);
    assert_eq!(cw.direction(), Direction::East);
    assert_eq!(state_of(&cw).3, Some(Direction::North));
    let ccw = MinoService::rotate_ccw(base);
    assert_eq!(ccw.direction(), Direction::West);
    assert_eq!(state_of(&ccw).3, Some(Direction::North));
}

#[test]
fn 回転は4回で元の向きに戻る() {
    let base = mino(MinoKind::J, 0, 0, Direction::North);
    let cw = (0..4).fold(base, |m, _| MinoService::rotate_cw(m));
    assert_eq!(cw.direction(), Direction::North);
    let ccw = (0..4).fold(base, |m, _| MinoService::rotate_ccw(m));
    assert_eq!(ccw.direction(), Direction::North);
    let twice = (0..2).fold(base, |m, _| MinoService::rotate_cw(m));
    assert_eq!(twice.direction(), Direction::South);
    let back = MinoService::rotate_ccw(MinoService::rotate_cw(base));
    assert_eq!(back.direction(), Direction::North);
}

#[test]
fn 移動は回転の記録を解除する() {
    let rotated = MinoService::rotate_cw(mino(MinoKind::T, 0, 0, Direction::North));
    [
        MinoService::left_shift(rotated),
        MinoService::right_shift(rotated),
        MinoService::soft_drop(rotated),
        MinoService::fall(rotated),
    ]
    .iter()
    .for_each(|moved| assert_eq!(state_of(moved).3, None));
}

#[test]
fn next_状態のミノは回転を記録しない() {
    let next = next_mino(MinoKind::T, Index { i: 0, j: 0 }, 2);
    let rotated = MinoService::rotate_cw(next);
    assert_eq!(rotated.state(), MinoState::Next { count: 2 });
    assert_eq!(rotated.direction(), Direction::East);
}

#[test]
fn lock_down_は回数を_0_にする() {
    let base = mino_with_lock(MinoKind::T, 0, 0, Direction::North, 5, 300, 500);
    let locked = MinoService::lock_down(base);
    assert_eq!(
        state_of(&locked),
        (
            0,
            Duration::from_millis(300),
            Duration::from_millis(500),
            None
        )
    );
}

#[test]
fn reset_lock_down_はデータの猶予に戻して回数を1減らす() {
    let base = mino_with_lock(MinoKind::T, 0, 0, Direction::North, 3, 100, 700);
    let reset = MinoService::reset_lock_down(base);
    assert_eq!(
        state_of(&reset),
        (
            2,
            Duration::from_millis(700),
            Duration::from_millis(700),
            None
        )
    );
}

#[test]
fn reset_lock_down_は回数が_0_なら_0_のまま() {
    let base = mino_with_lock(MinoKind::T, 0, 0, Direction::North, 0, 0, 500);
    let reset = MinoService::reset_lock_down(base);
    assert_eq!(state_of(&reset).0, 0);
}

#[test]
fn reset_lock_down_は回数が_1_なら_0_になって確定する() {
    let base = mino_with_lock(MinoKind::T, 0, 0, Direction::North, 1, 100, 500);
    assert_eq!(state_of(&MinoService::reset_lock_down(base)).0, 0);
}

#[test]
fn reset_lock_down_は回転の記録を保つ() {
    let rotated = MinoService::rotate_cw(mino_with_lock(
        MinoKind::T,
        0,
        0,
        Direction::North,
        3,
        100,
        500,
    ));
    let reset = MinoService::reset_lock_down(rotated);
    assert_eq!(state_of(&reset).3, Some(Direction::North));
}

#[test]
fn tick_lock_down_は猶予を減らし_0_で回数を_0_にする() {
    let base = mino_with_lock(MinoKind::T, 0, 0, Direction::North, 3, 500, 500);
    let ticked = MinoService::tick_lock_down(base, Duration::from_millis(200));
    assert_eq!(
        state_of(&ticked),
        (
            3,
            Duration::from_millis(300),
            Duration::from_millis(500),
            None
        )
    );
    let expired = MinoService::tick_lock_down(ticked, Duration::from_millis(300));
    assert_eq!(state_of(&expired).0, 0);
    assert!(state_of(&expired).1.is_zero());
    let over = MinoService::tick_lock_down(ticked, Duration::from_secs(5));
    assert_eq!(state_of(&over).0, 0);
}

#[test]
fn ロックダウンは_next_状態のミノに働かない() {
    let next = next_mino(MinoKind::T, Index { i: 0, j: 0 }, 1);
    assert_eq!(MinoService::lock_down(next), next);
    assert_eq!(MinoService::reset_lock_down(next), next);
    assert_eq!(
        MinoService::tick_lock_down(next, Duration::from_secs(1)),
        next
    );
}

/// ロックダウンの途中のミノ。やり直しを3回使った(機会 4 → 1)、残りの猶予 120ms、最下行 `lowest`。
fn used_up(i: i32, lowest: i32) -> Mino {
    Mino::new(
        MinoKind::T,
        Index { i, j: 3 },
        Direction::North,
        MinoState::Move {
            count: 1,
            timer: Duration::from_millis(120),
            lock_time: Duration::from_millis(500),
            last_rotation: None,
            lowest,
            count_max: 4,
        },
    )
}

fn lock_state(mino: &Mino) -> (u32, Duration, i32) {
    match mino.state() {
        MinoState::Move {
            count,
            timer,
            lowest,
            ..
        } => (count, timer, lowest),
        state => panic!("move 状態ではない: {state:?}"),
    }
}

#[test]
fn 最下行を更新して落ちると_回数と猶予が出現時の値に戻る() {
    for fall in [MinoService::fall, MinoService::soft_drop] {
        let fallen = fall(used_up(10, 10));
        assert_eq!(fallen.index().i, 11);
        assert_eq!(lock_state(&fallen), (4, Duration::from_millis(500), 11));
    }
}

#[test]
fn 最下行を更新しない落下では_回数も猶予も戻らない() {
    for fall in [MinoService::fall, MinoService::soft_drop] {
        // 一度これより下にいた(最下行 15)ので、11 行目に着いても更新ではない。
        let fallen = fall(used_up(10, 15));
        assert_eq!(fallen.index().i, 11);
        assert_eq!(lock_state(&fallen), (1, Duration::from_millis(120), 15));
        // ちょうど最下行に戻ったときも、更新ではない。
        let fallen = fall(used_up(14, 15));
        assert_eq!(lock_state(&fallen), (1, Duration::from_millis(120), 15));
    }
}

#[test]
fn 最下行を更新するたびに戻り_更新しない間は戻らない() {
    // 10 → 11(更新)→ 使い切る → 上へ(回転などで 10 に戻ったとする)→ 11(更新ではない)→ 12(更新)。
    let fallen = MinoService::fall(used_up(10, 10));
    assert_eq!(lock_state(&fallen).0, 4);
    let used = MinoService::reset_lock_down(MinoService::reset_lock_down(fallen));
    assert_eq!(lock_state(&used).0, 2);
    let (state, lock_time) = match used.state() {
        MinoState::Move {
            lock_time, lowest, ..
        } => (lowest, lock_time),
        state => panic!("{state:?}"),
    };
    assert_eq!((state, lock_time), (11, Duration::from_millis(500)));
    let risen = Mino::new(
        used.kind(),
        Index { i: 10, j: 3 },
        used.direction(),
        used.state(),
    );
    let again = MinoService::fall(risen);
    assert_eq!(lock_state(&again).0, 2);
    let lower = MinoService::fall(again);
    assert_eq!(lock_state(&lower), (4, Duration::from_millis(500), 12));
}

#[test]
fn 左右の移動と回転では_最下行も回数も猶予も変わらない() {
    let base = used_up(10, 10);
    let moves = [
        MinoService::left_shift(base),
        MinoService::right_shift(base),
        MinoService::rotate_cw(base),
        MinoService::rotate_ccw(base),
    ];
    for moved in moves {
        assert_eq!(lock_state(&moved), lock_state(&base));
    }
}

#[test]
fn 回転は下へ動く位置の変化を起こさないので_最下行を更新しない() {
    // 回転は向きだけを変える(位置の変更は、壁蹴りが `Mino::new` で行う)ので、`index.i` は変わらず、更新も起きない。
    let rotated = MinoService::rotate_cw(used_up(10, 10));
    assert_eq!(rotated.index().i, 10);
    assert_eq!(lock_state(&rotated), (1, Duration::from_millis(120), 10));
}

#[test]
fn ロックダウンなしなら_最下行を更新しても回数と猶予は_0_のまま() {
    let base = mino(MinoKind::T, 10, 3, Direction::North);
    assert_eq!(lock_state(&base), (0, Duration::ZERO, 10));
    for fall in [MinoService::fall, MinoService::soft_drop] {
        let fallen = fall(base);
        assert_eq!(lock_state(&fallen), (0, Duration::ZERO, 11));
        assert_eq!(state_of(&fallen), (0, Duration::ZERO, Duration::ZERO, None));
    }
}

#[test]
fn 最下行の更新は_next_状態や_hold_状態のミノに働かない() {
    let next = next_mino(MinoKind::T, Index { i: 0, j: 0 }, 1);
    assert_eq!(
        MinoService::fall(next).state(),
        MinoState::Next { count: 1 }
    );
}

#[test]
fn lock_down_と_tick_lock_down_は最下行と戻す値を保つ() {
    let used = used_up(10, 12);
    assert_eq!(
        lock_state(&MinoService::lock_down(used)),
        (0, Duration::from_millis(120), 12)
    );
    let ticked = MinoService::tick_lock_down(used, Duration::from_millis(50));
    assert_eq!(lock_state(&ticked), (1, Duration::from_millis(70), 12));
    // 戻す値(`count_max`)も保たれていて、次に更新したとき 4 に戻る。
    let fallen = MinoService::fall(used_up(12, 12));
    assert_eq!(lock_state(&fallen).0, 4);
    let kept = MinoService::fall(MinoService::tick_lock_down(
        MinoService::lock_down(used_up(12, 12)),
        Duration::from_millis(1),
    ));
    assert_eq!(lock_state(&kept).0, 4);
}
