use crate::game::core::models::score_board::ScoreBoard;
use std::time::Duration;
use tetris_core::logic::score_board::ScoreBoardLogic;

/// 1 セルあたりの、ソフトドロップ / ハードドロップの点。
const SOFT_DROP_POINTS: u64 = 1;
const HARD_DROP_POINTS: u64 = 2;
/// 落下間隔の式で使う、レベルの上限。
const MAX_LEVEL: u32 = 20;

/// 得点板の動き(消去の加点・ドロップの加点・落下間隔)。状態は持たない。
pub struct ScoreBoardService;

impl ScoreBoardLogic for ScoreBoardService {
    type ScoreBoard = ScoreBoard;

    fn add_clear(board: ScoreBoard) -> ScoreBoard {
        let table = board.table();
        let lines = board.last_lines();
        let cleared = lines > 0;
        let level = u64::from(board.level());
        // Back-to-Back の対象は、4 ライン消去と、1 ライン以上を消したスピン。
        let eligible = lines >= 4 || (board.spin().is_some() && cleared);
        let back_to_back = eligible && board.back_to_back();
        let combo = if cleared {
            board.combo().saturating_add(1)
        } else {
            0
        };
        // 表の `lines` 番目。表より大きければ最後の値。
        // スピンは、そのミノの種類の倍率(`spin_percent`)をかける。
        let base = if let Some(kind) = board.spin() {
            let points = table.spin_points();
            points[(lines as usize).min(points.len() - 1)].saturating_mul(table.spin_percent(kind))
                / 100
        } else {
            let points = table.line_points();
            points[(lines as usize).min(points.len() - 1)]
        };
        let line_points = if back_to_back {
            base.saturating_mul(table.b2b_percent()) / 100
        } else {
            base
        };
        let combo_points = table
            .combo_points()
            .saturating_mul(combo.saturating_sub(1).into());
        let perfect_clear_points = match (board.perfect_clear() && cleared, lines) {
            (false, _) => 0,
            (true, 4..) if back_to_back => table.perfect_clear_b2b_quad_points(),
            (true, lines) => {
                let points = table.perfect_clear_points();
                points[(lines as usize - 1).min(points.len() - 1)]
            }
        };
        let points = line_points
            .saturating_add(combo_points)
            .saturating_add(perfect_clear_points)
            .saturating_mul(level)
            .saturating_mul(table.clear_percent())
            / 100;
        board.with_progress(
            board.score().saturating_add(points),
            board.lines().saturating_add(lines),
            combo,
            // 消去のない固定では、続いたままにする。
            if eligible {
                true
            } else if cleared {
                false
            } else {
                board.back_to_back()
            },
        )
    }

    fn add_soft_drop(board: ScoreBoard) -> ScoreBoard {
        board.with_score(board.score().saturating_add(SOFT_DROP_POINTS))
    }

    fn add_hard_drop(board: ScoreBoard, cells: u32) -> ScoreBoard {
        board.with_score(
            board
                .score()
                .saturating_add(HARD_DROP_POINTS.saturating_mul(cells.into())),
        )
    }

    /// ガイドラインの式 `(0.8 - (level - 1) * 0.007) ^ (level - 1)` 秒。
    fn fall_interval(board: &ScoreBoard) -> Duration {
        let steps = f64::from(board.level().min(MAX_LEVEL) - 1);
        Duration::from_secs_f64((0.8 - steps * 0.007).powf(steps))
    }
}
