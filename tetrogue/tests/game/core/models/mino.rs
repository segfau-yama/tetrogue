use crate::fixtures::{cells, mino, mino_with_lock, next_mino};
use std::time::Duration;
use tetris_core::models::mino::MinoModel;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};

fn state_of(mino: &Mino) -> (u32, Duration, Duration, Option<Direction>) {
    match mino.state() {
        MinoState::Move {
            count,
            timer,
            lock_time,
            last_rotation,
        } => (count, timer, lock_time, last_rotation),
        state => panic!("move 状態ではない: {state:?}"),
    }
}

#[test]
fn id_と_from_id_は逆になる() {
    MinoKind::ALL.iter().for_each(|&kind| {
        assert!(kind.id() >= 1);
        assert_eq!(MinoKind::from_id(kind.id()), Some(kind));
    });
    assert_eq!(MinoKind::from_id(0), None);
    assert_eq!(MinoKind::from_id(8), None);
}

#[test]
fn shape_はどの種類も4マス() {
    MinoKind::ALL.iter().for_each(|&kind| {
        let count: u8 = kind.shape().iter().flat_map(|line| line.iter()).sum();
        assert_eq!(count, 4);
    });
}

#[test]
fn spawn_index_は盤面の幅の中央と隠し行から決まる() {
    let wide = Board::new(10, 20, 20);
    assert_eq!(MinoKind::T.spawn_index(&wide), Index { i: 19, j: 3 });
    assert_eq!(MinoKind::I.spawn_index(&wide), Index { i: 19, j: 3 });
    let narrow = Board::new(6, 10, 4);
    assert_eq!(MinoKind::T.spawn_index(&narrow), Index { i: 3, j: 1 });
    assert_eq!(MinoKind::I.spawn_index(&narrow), Index { i: 3, j: 1 });
    let broad = Board::new(14, 10, 2);
    assert_eq!(MinoKind::O.spawn_index(&broad), Index { i: 1, j: 5 });
    assert_eq!(MinoKind::I.spawn_index(&broad), Index { i: 1, j: 5 });
}

#[test]
fn cells_は向きごとの座標を返す() {
    let t = mino(MinoKind::T, 0, 0, Direction::North);
    assert_eq!(cells(&t), vec![(0, 1), (1, 0), (1, 1), (1, 2)]);
    let t_east = mino(MinoKind::T, 0, 0, Direction::East);
    assert_eq!(cells(&t_east), vec![(0, 1), (1, 1), (1, 2), (2, 1)]);
    let i_east = mino(MinoKind::I, 2, 3, Direction::East);
    assert_eq!(cells(&i_east), vec![(2, 5), (3, 5), (4, 5), (5, 5)]);
    let i_south = mino(MinoKind::I, 0, 0, Direction::South);
    assert_eq!(cells(&i_south), vec![(2, 0), (2, 1), (2, 2), (2, 3)]);
    let i_west = mino(MinoKind::I, 0, 0, Direction::West);
    assert_eq!(cells(&i_west), vec![(0, 1), (1, 1), (2, 1), (3, 1)]);
}

#[test]
fn cells_は_o_が向きによらず同じ() {
    let north = cells(&mino(MinoKind::O, 5, 5, Direction::North));
    assert_eq!(north, vec![(5, 6), (5, 7), (6, 6), (6, 7)]);
    [Direction::East, Direction::South, Direction::West]
        .iter()
        .for_each(|&direction| {
            assert_eq!(cells(&mino(MinoKind::O, 5, 5, direction)), north);
        });
}

#[test]
fn アクセサは作ったときの値を返す() {
    let mino = mino(MinoKind::S, 2, 3, Direction::West);
    assert_eq!(mino.kind(), MinoKind::S);
    assert_eq!(mino.index(), Index { i: 2, j: 3 });
    assert_eq!(mino.direction(), Direction::West);
}

#[test]
fn 左右と下への移動() {
    let base = mino(MinoKind::T, 4, 4, Direction::North);
    assert_eq!(
        <Mino as MinoModel>::left_shift(base).index(),
        Index { i: 4, j: 3 }
    );
    assert_eq!(
        <Mino as MinoModel>::right_shift(base).index(),
        Index { i: 4, j: 5 }
    );
    assert_eq!(
        <Mino as MinoModel>::soft_drop(base).index(),
        Index { i: 5, j: 4 }
    );
    assert_eq!(
        <Mino as MinoModel>::fall(base).index(),
        Index { i: 5, j: 4 }
    );
}

#[test]
fn 移動は元のミノを書き換えない() {
    let base = mino(MinoKind::T, 4, 4, Direction::North);
    let _ = <Mino as MinoModel>::left_shift(base);
    assert_eq!(base.index(), Index { i: 4, j: 4 });
}

#[test]
fn 回転は向きを変えて回転を記録する() {
    let base = mino(MinoKind::T, 0, 0, Direction::North);
    let cw = <Mino as MinoModel>::rotate_cw(base);
    assert_eq!(cw.direction(), Direction::East);
    assert_eq!(state_of(&cw).3, Some(Direction::North));
    let ccw = <Mino as MinoModel>::rotate_ccw(base);
    assert_eq!(ccw.direction(), Direction::West);
    assert_eq!(state_of(&ccw).3, Some(Direction::North));
}

#[test]
fn 回転は4回で元の向きに戻る() {
    let base = mino(MinoKind::J, 0, 0, Direction::North);
    let cw = (0..4).fold(base, |m, _| <Mino as MinoModel>::rotate_cw(m));
    assert_eq!(cw.direction(), Direction::North);
    let ccw = (0..4).fold(base, |m, _| <Mino as MinoModel>::rotate_ccw(m));
    assert_eq!(ccw.direction(), Direction::North);
    let twice = (0..2).fold(base, |m, _| <Mino as MinoModel>::rotate_cw(m));
    assert_eq!(twice.direction(), Direction::South);
    let back = <Mino as MinoModel>::rotate_ccw(<Mino as MinoModel>::rotate_cw(base));
    assert_eq!(back.direction(), Direction::North);
}

#[test]
fn 移動は回転の記録を解除する() {
    let rotated = <Mino as MinoModel>::rotate_cw(mino(MinoKind::T, 0, 0, Direction::North));
    [
        <Mino as MinoModel>::left_shift(rotated),
        <Mino as MinoModel>::right_shift(rotated),
        <Mino as MinoModel>::soft_drop(rotated),
        <Mino as MinoModel>::fall(rotated),
    ]
    .iter()
    .for_each(|moved| assert_eq!(state_of(moved).3, None));
}

#[test]
fn next_状態のミノは回転を記録しない() {
    let next = next_mino(MinoKind::T, Index { i: 0, j: 0 }, 2);
    let rotated = <Mino as MinoModel>::rotate_cw(next);
    assert_eq!(rotated.state(), MinoState::Next { count: 2 });
    assert_eq!(rotated.direction(), Direction::East);
}

#[test]
fn lock_down_は回数を_0_にする() {
    let base = mino_with_lock(MinoKind::T, 0, 0, Direction::North, 5, 300, 500);
    let locked = <Mino as MinoModel>::lock_down(base);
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
    let reset = <Mino as MinoModel>::reset_lock_down(base);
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
    let reset = <Mino as MinoModel>::reset_lock_down(base);
    assert_eq!(state_of(&reset).0, 0);
}

#[test]
fn reset_lock_down_は回数が_1_なら_0_になって確定する() {
    let base = mino_with_lock(MinoKind::T, 0, 0, Direction::North, 1, 100, 500);
    assert_eq!(state_of(&<Mino as MinoModel>::reset_lock_down(base)).0, 0);
}

#[test]
fn reset_lock_down_は回転の記録を保つ() {
    let rotated = <Mino as MinoModel>::rotate_cw(mino_with_lock(
        MinoKind::T,
        0,
        0,
        Direction::North,
        3,
        100,
        500,
    ));
    let reset = <Mino as MinoModel>::reset_lock_down(rotated);
    assert_eq!(state_of(&reset).3, Some(Direction::North));
}

#[test]
fn tick_lock_down_は猶予を減らし_0_で回数を_0_にする() {
    let base = mino_with_lock(MinoKind::T, 0, 0, Direction::North, 3, 500, 500);
    let ticked = <Mino as MinoModel>::tick_lock_down(base, Duration::from_millis(200));
    assert_eq!(
        state_of(&ticked),
        (
            3,
            Duration::from_millis(300),
            Duration::from_millis(500),
            None
        )
    );
    let expired = <Mino as MinoModel>::tick_lock_down(ticked, Duration::from_millis(300));
    assert_eq!(state_of(&expired).0, 0);
    assert!(state_of(&expired).1.is_zero());
    let over = <Mino as MinoModel>::tick_lock_down(ticked, Duration::from_secs(5));
    assert_eq!(state_of(&over).0, 0);
}

#[test]
fn ロックダウンは_next_状態のミノに働かない() {
    let next = next_mino(MinoKind::T, Index { i: 0, j: 0 }, 1);
    assert_eq!(<Mino as MinoModel>::lock_down(next), next);
    assert_eq!(<Mino as MinoModel>::reset_lock_down(next), next);
    assert_eq!(
        <Mino as MinoModel>::tick_lock_down(next, Duration::from_secs(1)),
        next
    );
}
