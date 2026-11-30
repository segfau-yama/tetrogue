use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::mino::Mino;
use crate::adapter_bevy::core::models::score::{Chain, LockScore, Score};
use crate::adapter_bevy::core::models::spin::TSpin;
use crate::tetris_core::models::board::BoardService;
use crate::tetris_core::services::score::ScoreService;

/// 通常の消去の点数。添字は消したライン数(レベル 1)。
const LINE_POINTS: [u64; 5] = [0, 100, 300, 500, 800];
/// T-Spin Mini の点数。3 ライン以上は起こらないので、最後の値に揃える。
const MINI_POINTS: [u64; 3] = [100, 200, 400];
/// T-Spin の点数。4 ライン以上は起こらないので、最後の値に揃える。
const SPIN_POINTS: [u64; 4] = [400, 800, 1200, 1600];
/// Perfect Clear の加点。添字は消したライン数 - 1。
const PERFECT_CLEAR_POINTS: [u64; 4] = [800, 1200, 1800, 2000];
/// Back-to-Back の 4 ライン消去での Perfect Clear の加点。
const PERFECT_CLEAR_B2B_QUAD_POINTS: u64 = 3200;
/// REN 1 あたりの加点。
const REN_POINTS: u64 = 50;
/// ソフトドロップ / ハードドロップの、1 マスあたりの点。
const SOFT_DROP_POINTS: u64 = 1;
const HARD_DROP_POINTS: u64 = 2;

/// 表の `lines` 番目。表より大きければ最後の値。
fn table(points: &[u64], lines: usize) -> u64 {
    points[lines.min(points.len() - 1)]
}

/// `before` から `after` に落ちたマス数。上がったときは 0。
fn fallen(before: &Mino, after: &Mino) -> u64 {
    (after.index.i - before.index.i).max(0) as u64
}

/// 得点の計算。状態は持たない。
pub struct BevyScoreService;

impl ScoreService for BevyScoreService {
    type Board = Board;
    type Mino = Mino;
    type Spin = TSpin;
    type Chain = Chain;
    type Score = Score;
    type Result = LockScore;

    fn lock(score: Score, chain: Chain, board: &Board, spin: &TSpin) -> (Score, Chain, LockScore) {
        let lines = board
            .cells
            .iter()
            .filter(|line| !line.contains(&Cell::Empty))
            .count();
        let cleared = lines > 0;
        // Back-to-Back の対象は、4 ライン消去と、1 ライン以上を消した T-Spin。
        let eligible = lines >= 4 || (*spin != TSpin::None && cleared);
        let back_to_back = eligible && chain.back_to_back;
        let combo = if cleared {
            chain.combo.saturating_add(1)
        } else {
            0
        };
        let ren = combo.saturating_sub(1);
        let base = match spin {
            TSpin::None => table(&LINE_POINTS, lines),
            TSpin::Mini => table(&MINI_POINTS, lines),
            TSpin::Full => table(&SPIN_POINTS, lines),
        };
        let line_points = if back_to_back { base + base / 2 } else { base };
        let perfect_clear = cleared
            && board
                .clone()
                .clear_lines()
                .cells
                .iter()
                .all(|line| line.iter().all(|&cell| cell == Cell::Empty));
        let perfect_clear_points = match (perfect_clear, lines) {
            (false, _) | (true, 0) => 0,
            (true, 4..) if back_to_back => PERFECT_CLEAR_B2B_QUAD_POINTS,
            (true, lines) => table(&PERFECT_CLEAR_POINTS, lines - 1),
        };
        let points = line_points
            .saturating_add(REN_POINTS.saturating_mul(ren.into()))
            .saturating_add(perfect_clear_points);
        (
            score.added(points),
            Chain {
                // 消去のない固定では、続いたままにする。
                back_to_back: if eligible {
                    true
                } else if cleared {
                    false
                } else {
                    chain.back_to_back
                },
                combo,
            },
            LockScore {
                spin: *spin,
                lines,
                back_to_back,
                ren,
                perfect_clear,
                points,
            },
        )
    }

    fn soft_drop(score: Score, before: &Mino, after: &Mino) -> Score {
        score.added(SOFT_DROP_POINTS.saturating_mul(fallen(before, after)))
    }

    fn hard_drop(score: Score, before: &Mino, after: &Mino) -> Score {
        score.added(HARD_DROP_POINTS.saturating_mul(fallen(before, after)))
    }
}
