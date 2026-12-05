use crate::fixtures::{cells, mino};
use std::time::Duration;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, LockDownState, Mino, MinoKind};

#[test]
fn id_は種類ごとに異なる_1_以上の値() {
    let ids: Vec<_> = MinoKind::ALL.iter().map(|kind| kind.id()).collect();
    assert!(ids.iter().all(|&id| id >= 1));
    assert_eq!(
        ids.iter().collect::<std::collections::BTreeSet<_>>().len(),
        7
    );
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
fn offsets_は全7種と全4向きで原点の_cells_と一致する() {
    for kind in MinoKind::ALL {
        for direction in [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ] {
            let origin = mino(kind, 0, 0, direction);
            assert_eq!(kind.offsets(direction), origin.cells());
        }
    }
}

#[test]
fn from_into_で操作中の_mino_と4つの部品を往復できる() {
    let cases = [
        (
            MinoKind::T,
            Index { i: -2, j: -1 },
            Direction::North,
            LockDownState::new(0, Duration::ZERO, Duration::ZERO, None, -2, 0),
        ),
        (
            MinoKind::I,
            Index { i: 19, j: 3 },
            Direction::East,
            LockDownState::new(
                4,
                Duration::from_millis(250),
                Duration::from_millis(500),
                Some(Direction::North),
                20,
                4,
            ),
        ),
        (
            MinoKind::O,
            Index { i: 10, j: 0 },
            Direction::South,
            LockDownState::new(
                15,
                Duration::from_millis(500),
                Duration::from_millis(500),
                Some(Direction::East),
                12,
                16,
            ),
        ),
        (
            MinoKind::Z,
            Index { i: 0, j: 7 },
            Direction::West,
            LockDownState::new(
                1,
                Duration::from_millis(123),
                Duration::from_millis(500),
                Some(Direction::South),
                5,
                7,
            ),
        ),
    ];

    for (kind, index, direction, lock_down) in cases {
        let mino = Mino::from((kind, index, direction, lock_down));
        assert_eq!(mino.kind(), kind);
        assert_eq!(mino.index(), index);
        assert_eq!(mino.direction(), direction);

        let restored: (MinoKind, Index, Direction, LockDownState) = mino.into();
        assert_eq!(restored, (kind, index, direction, lock_down));
        assert_eq!(restored.3.count(), lock_down.count());
        assert_eq!(restored.3.timer(), lock_down.timer());
        assert_eq!(restored.3.lock_time(), lock_down.lock_time());
        assert_eq!(restored.3.last_rotation(), lock_down.last_rotation());
        assert_eq!(restored.3.lowest(), lock_down.lowest());
        assert_eq!(restored.3.count_max(), lock_down.count_max());
    }
}

#[test]
fn アクセサは作ったときの値を返す() {
    let mino = mino(MinoKind::S, 2, 3, Direction::West);
    assert_eq!(mino.kind(), MinoKind::S);
    assert_eq!(mino.index(), Index { i: 2, j: 3 });
    assert_eq!(mino.direction(), Direction::West);
}
