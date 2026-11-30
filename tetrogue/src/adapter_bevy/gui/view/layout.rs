use super::effect::{
    BACK_TO_BACK_ROW_OFFSET, REN_ROW_OFFSET, SPIN_ROW_OFFSET, STAT_LABEL_FONT, STAT_LABEL_RISE,
    STAT_PITCH, STAT_VALUE_FONT, STREAK_WIDTH_RATIO, TEXT_DESCENT, TEXT_LINE_HEIGHT,
};
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::gui::config::BoardConfig;
use bevy::prelude::Vec2;

/// 盤面の1マスの大きさ(ワールド座標)。背景画像(800x1600)の 10x20 マスに合わせる。
pub const CELL: f32 = 80.0;
/// HOLD / NEXT の小さなミノの1マスの大きさ。
pub const MINI_CELL: f32 = 40.0;
/// HOLD / NEXT の枠の幅。
pub const PANEL: f32 = 400.0;
/// 盤面と枠の間、画面の端との間の余白。
const GAP: f32 = 40.0;
/// HOLD / NEXT の枠の上端に付ける、白い見出しの帯の高さ。
pub const HEADER_HEIGHT: f32 = 56.0;
/// 見出しの文字の左の余白。
pub const HEADER_PADDING: f32 = 20.0;
/// HOLD の見出しの下の、ミノを置く部分の高さ。
const HOLD_BODY_HEIGHT: f32 = 200.0;
/// HOLD 枠の高さ。上端に見出しの帯があり、その下にミノを置く。
pub const HOLD_HEIGHT: f32 = HEADER_HEIGHT + HOLD_BODY_HEIGHT;
/// NEXT の1つ分の高さ。
const SLOT_HEIGHT: f32 = 120.0;

fn board_size(config: &BoardConfig) -> Vec2 {
    Vec2::new(config.width as f32, config.visible_rows as f32) * CELL
}

/// 盤面のマス `index` の中心。盤面の中心が原点で、y は上が正。隠し行のマスは `None`。
pub fn cell_center(config: &BoardConfig, index: Index) -> Option<Vec2> {
    let row = index.i - config.hidden_rows as i32;
    (row >= 0).then(|| {
        let size = board_size(config);
        Vec2::new(
            (index.j as f32 + 0.5) * CELL - size.x / 2.0,
            size.y / 2.0 - (row as f32 + 0.5) * CELL,
        )
    })
}

/// HOLD 枠の中心。盤面の左で、上端をそろえる。枠の大きさは `PANEL` × `HOLD_HEIGHT`。
/// ミノはこの中心ではなく `hold_mino_center` に置く(上端に見出しの帯があるため)。
pub fn hold_center(config: &BoardConfig) -> Vec2 {
    let size = board_size(config);
    Vec2::new(
        -(size.x / 2.0 + GAP + PANEL / 2.0),
        size.y / 2.0 - HOLD_HEIGHT / 2.0,
    )
}

/// HOLD のミノの中心。見出しの帯の下の部分の中心。
pub fn hold_mino_center(config: &BoardConfig) -> Vec2 {
    hold_center(config) - Vec2::new(0.0, HEADER_HEIGHT / 2.0)
}

/// NEXT の枠の高さ。上端の見出しの帯と、スロットの分。
pub fn next_panel_height(config: &BoardConfig) -> f32 {
    HEADER_HEIGHT + config.next_visible_count as f32 * SLOT_HEIGHT
}

/// NEXT の枠の中心。盤面の上端に、枠の上端をそろえる。
pub fn next_panel_center(config: &BoardConfig) -> Vec2 {
    let size = board_size(config);
    Vec2::new(
        size.x / 2.0 + GAP + PANEL / 2.0,
        size.y / 2.0 - next_panel_height(config) / 2.0,
    )
}

/// NEXT の `slot` 番目(0 が先頭)の中心。盤面の右で、見出しの帯の下から並べる。
pub fn next_center(config: &BoardConfig, slot: usize) -> Vec2 {
    let size = board_size(config);
    Vec2::new(
        size.x / 2.0 + GAP + PANEL / 2.0,
        size.y / 2.0 - HEADER_HEIGHT - (slot as f32 + 0.5) * SLOT_HEIGHT,
    )
}

/// 見出しの帯の中心。枠の中心 `panel` と高さ `panel_height` から、枠の上端に付ける。
/// 帯の大きさは `PANEL` × `HEADER_HEIGHT`。
pub fn header_center(panel: Vec2, panel_height: f32) -> Vec2 {
    Vec2::new(panel.x, panel.y + (panel_height - HEADER_HEIGHT) / 2.0)
}

/// 見出しの文字の位置(左端の中央)。帯の中心 `header` から、左の余白の分だけ内側。
pub fn header_label_point(header: Vec2) -> Vec2 {
    Vec2::new(header.x - PANEL / 2.0 + HEADER_PADDING, header.y)
}

/// 統計の項目の、数字の右下(下端はベースライン)。盤面の左で、`row` 0 が最下段。
/// 右端は HOLD 枠の右端、下端のベースラインは盤面の下端にそろえる。
pub fn stat_value_point(config: &BoardConfig, row: usize) -> Vec2 {
    let size = board_size(config);
    Vec2::new(
        -(size.x / 2.0 + GAP),
        -size.y / 2.0 - TEXT_DESCENT * STAT_VALUE_FONT + row as f32 * STAT_PITCH,
    )
}

/// 統計の項目名の右下。同じ項目の数字の上に置く。
pub fn stat_label_point(config: &BoardConfig, row: usize) -> Vec2 {
    let value = stat_value_point(config, row);
    Vec2::new(
        value.x,
        value.y + TEXT_DESCENT * STAT_VALUE_FONT + STAT_LABEL_RISE - TEXT_DESCENT * STAT_LABEL_FONT,
    )
}

/// 全体が収まる最小の大きさ。盤面、左右の枠、余白を含む。
pub fn view_size(config: &BoardConfig) -> Vec2 {
    let size = board_size(config);
    Vec2::new(size.x + 2.0 * (PANEL + 2.0 * GAP), size.y + 2.0 * GAP)
}

/// 北向きのミノの4マスの、形全体の中心からの位置(単位はマス、y は上が正)。
pub fn mini_offsets(kind: MinoKind) -> Vec<Vec2> {
    let cells: Vec<(usize, usize)> = kind
        .shape()
        .iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter()
                .enumerate()
                .filter(|&(_, &filled)| filled == 1)
                .map(move |(col, _)| (row, col))
        })
        .collect();
    let rows = cells.iter().map(|&(row, _)| row as f32);
    let cols = cells.iter().map(|&(_, col)| col as f32);
    let center = Vec2::new(
        (cols.clone().fold(f32::MAX, f32::min) + cols.fold(f32::MIN, f32::max)) / 2.0,
        (rows.clone().fold(f32::MAX, f32::min) + rows.fold(f32::MIN, f32::max)) / 2.0,
    );
    cells
        .into_iter()
        .map(|(row, col)| Vec2::new(col as f32 - center.x, center.y - row as f32))
        .collect()
}

/// マスが `from` から `to` に動いたときの、ワールド座標での動き(y は上が正)。隠し行も数える。
pub fn slide_delta(from: Index, to: Index) -> Vec2 {
    Vec2::new((to.j - from.j) as f32, (from.i - to.i) as f32) * CELL
}

/// 行 `row`(隠し行を含む番号)の上の辺の y。盤面の中心が原点。
fn row_top(config: &BoardConfig, row: i32) -> f32 {
    board_size(config).y / 2.0 - (row - config.hidden_rows as i32) as f32 * CELL
}

/// 消える行の光の、(中心、大きさ)。盤面の幅いっぱい。隠し行は `None`。
pub fn row_bar(config: &BoardConfig, row: usize) -> Option<(Vec2, Vec2)> {
    let center = cell_center(
        config,
        Index {
            i: row as i32,
            j: 0,
        },
    )?;
    Some((
        Vec2::new(0.0, center.y),
        Vec2::new(board_size(config).x, CELL),
    ))
}

/// ハードドロップの光の筋の、(中心、大きさ)。落ちたミノの列ごとに、落とす前の最上段から、
/// 着地したミノの最上段までを覆う。隠し行より上は描かない。落ちなかった列は含めない。
pub fn streak_rects(config: &BoardConfig, from: &Mino, landed: &Mino) -> Vec<(Vec2, Vec2)> {
    let top_of = |mino: &Mino, j: i32| {
        mino.cells()
            .iter()
            .filter(|cell| cell.j == j)
            .map(|cell| cell.i)
            .min()
    };
    let mut columns: Vec<i32> = landed.cells().iter().map(|cell| cell.j).collect();
    columns.sort_unstable();
    columns.dedup();
    columns
        .into_iter()
        .filter_map(|j| {
            let top = top_of(from, j)?.max(config.hidden_rows as i32);
            let bottom = top_of(landed, j)?;
            (bottom > top).then(|| {
                let (upper, lower) = (row_top(config, top), row_top(config, bottom));
                (
                    Vec2::new(
                        (j as f32 + 0.5) * CELL - board_size(config).x / 2.0,
                        (upper + lower) / 2.0,
                    ),
                    Vec2::new(CELL * STREAK_WIDTH_RATIO, upper - lower),
                )
            })
        })
        .collect()
}

/// 消去の文字の位置(右端の中央)。盤面の左で、HOLD 枠の下端と、統計の最上段の項目名の上端の真ん中。
/// 右端は統計と同じで、盤面の方へ寄せる。
pub fn clear_label_point(config: &BoardConfig) -> Vec2 {
    let hold_bottom = hold_center(config).y - HOLD_HEIGHT / 2.0;
    let stats_top = stat_label_point(config, 2).y + STAT_LABEL_FONT * TEXT_LINE_HEIGHT;
    Vec2::new(
        stat_value_point(config, 2).x,
        (hold_bottom + stats_top) / 2.0,
    )
}

/// 消去の文字の行のうち、`clear_label_point`(SINGLE〜QUAD)の上下に並べるもの。上から順に、Spin、(SINGLE〜QUAD)、BackToBack、Ren。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultRow {
    /// T-SPIN / T-SPIN MINI。
    Spin,
    /// BACK-TO-BACK。
    BackToBack,
    /// n REN。
    Ren,
}

/// 消去の文字の行の位置(右端の中央)。右端はどの行もそろえ、盤面の方へ寄せる。
/// 行どうしの間隔は、`effect` の `*_ROW_OFFSET` で決まる。
pub fn result_point(config: &BoardConfig, row: ResultRow) -> Vec2 {
    let center = clear_label_point(config);
    let offset = match row {
        ResultRow::Spin => SPIN_ROW_OFFSET,
        ResultRow::BackToBack => BACK_TO_BACK_ROW_OFFSET,
        ResultRow::Ren => REN_ROW_OFFSET,
    };
    Vec2::new(center.x, center.y + offset)
}

/// スコアの数字の左下(下端はベースライン)。盤面の右で、NEXT 枠の左端にそろえ、ベースラインは盤面の下端にそろえる。
/// `font` は数字の大きさ。文字の大きさが変わっても、ベースラインは動かない。
pub fn score_value_point(config: &BoardConfig, font: f32) -> Vec2 {
    let size = board_size(config);
    Vec2::new(size.x / 2.0 + GAP, -size.y / 2.0 - TEXT_DESCENT * font)
}

/// スコアの項目名(SCORE)の左下。数字の上に置く。統計の項目名と同じ高さの取り方。
pub fn score_label_point(config: &BoardConfig) -> Vec2 {
    let size = board_size(config);
    Vec2::new(
        size.x / 2.0 + GAP,
        -size.y / 2.0 + STAT_LABEL_RISE - TEXT_DESCENT * STAT_LABEL_FONT,
    )
}

/// PERFECT CLEAR の文字の中心。盤面の中央。
pub fn perfect_clear_point() -> Vec2 {
    Vec2::ZERO
}

/// T の中心(`Mino::index` の (i+1, j+1))のマスの中心。隠し行なら `None`。T-Spin の光の中心。
pub fn spin_center(config: &BoardConfig, mino: &Mino) -> Option<Vec2> {
    cell_center(
        config,
        Index {
            i: mino.index.i + 1,
            j: mino.index.j + 1,
        },
    )
}
