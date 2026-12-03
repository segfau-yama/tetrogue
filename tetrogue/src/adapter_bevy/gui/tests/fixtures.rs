use crate::adapter_bevy::core::models::mino::{
    Direction, Index, LOCK_DOWN_COUNT, LOCK_DOWN_TIME, Mino, MinoKind, MinoState,
    SPAWN_BOARD_WIDTH, SPAWN_ROW,
};

/// 操作中の状態。ロックダウンは始まったばかり。
const MOVE: MinoState = MinoState::Move {
    count: LOCK_DOWN_COUNT,
    timer: LOCK_DOWN_TIME,
    last_rotation: None,
};

/// 操作中のミノ。
pub(super) fn mino_at(kind: MinoKind, i: i32, j: i32) -> Mino {
    Mino::new(kind, Index { i, j }, Direction::North, MOVE)
}

/// 出現位置。
fn spawn_index(kind: MinoKind) -> Index {
    Index {
        i: SPAWN_ROW,
        j: (SPAWN_BOARD_WIDTH - kind.shape().len() as i32) / 2,
    }
}

/// 順番に並んだ、next 状態のミノ。
pub(super) fn next(kinds: &[MinoKind]) -> Vec<Mino> {
    kinds
        .iter()
        .zip(0..)
        .map(|(&kind, count)| {
            Mino::new(
                kind,
                spawn_index(kind),
                Direction::North,
                MinoState::Next { count },
            )
        })
        .collect()
}

/// hold 状態のミノ。
pub(super) fn held(kind: MinoKind, locked: bool) -> Mino {
    Mino::new(
        kind,
        spawn_index(kind),
        Direction::North,
        MinoState::Hold { locked },
    )
}
