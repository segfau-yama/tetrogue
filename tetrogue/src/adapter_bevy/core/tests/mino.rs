use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::tetris_core::models::mino::MinoService;
use std::collections::HashSet;

const START: Index = Index { i: 2, j: 3 };

#[test]
fn shift_changes_only_j() {
    let mino = Mino::new(MinoKind::T, START);
    let at = |j| Mino {
        index: Index { j, ..START },
        ..mino
    };
    assert_eq!(mino.shift_left(), at(2));
    assert_eq!(mino.shift_right(), at(4));
}

#[test]
fn soft_drop_changes_only_i() {
    let mino = Mino::new(MinoKind::T, START);
    let lower = Mino {
        index: Index { i: 3, ..START },
        ..mino
    };
    assert_eq!(mino.soft_drop(), lower);
}

#[test]
fn rotate_changes_only_direction() {
    use Direction::{East, North, South, West};

    let north = Mino::new(MinoKind::T, START);
    for (from, cw, half, ccw) in [
        (North, East, South, West),
        (East, South, West, North),
        (South, West, North, East),
        (West, North, East, South),
    ] {
        let facing = |direction| Mino { direction, ..north };
        assert_eq!(facing(from).rotate_cw(), facing(cw));
        assert_eq!(facing(from).rotate_half(), facing(half));
        assert_eq!(facing(from).rotate_ccw(), facing(ccw));
    }
}

#[test]
fn every_mino_has_four_distinct_cells_inside_its_shape() {
    let origin = Index { i: 0, j: 0 };
    for kind in MinoKind::ALL {
        let size = kind.shape().len();
        assert!(kind.shape().iter().all(|line| line.len() == size));
        for direction in [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ] {
            let mino = Mino {
                direction,
                ..Mino::new(kind, origin)
            };
            let cells: HashSet<_> = mino.cells().iter().map(|c| (c.i, c.j)).collect();
            let inside = 0..size as i32;
            assert_eq!(cells.len(), 4, "{kind:?} {direction:?}");
            assert!(
                cells
                    .iter()
                    .all(|(i, j)| inside.contains(i) && inside.contains(j)),
                "{kind:?} {direction:?}"
            );
        }
    }
}

#[test]
fn t_facing_east_points_right() {
    let mino = Mino {
        direction: Direction::East,
        ..Mino::new(MinoKind::T, START)
    };
    let cells: HashSet<_> = mino.cells().iter().map(|c| (c.i - 2, c.j - 3)).collect();
    assert_eq!(cells, HashSet::from([(0, 1), (1, 1), (1, 2), (2, 1)]));
}

#[test]
fn i_facing_east_is_vertical_and_o_never_changes() {
    let i = Mino {
        direction: Direction::East,
        ..Mino::new(MinoKind::I, START)
    };
    assert!(i.cells().iter().all(|c| c.j == 5));

    let o = Mino::new(MinoKind::O, START);
    let rotated = o.rotate_cw();
    assert_eq!(rotated.cells(), o.cells());
}
