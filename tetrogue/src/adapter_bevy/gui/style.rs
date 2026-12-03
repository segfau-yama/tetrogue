//! 見た目の定数と、`Index` から world 座標を求める式。演出の座標・色・時間・強さも、ここで調整する。
//! world は、盤面の中心が原点、x は右が正、y は上が正。画面全体(設計解像度)は `design_size`。
//! カメラはこの大きさが収まるように拡縮し、UI も同じ倍率にそろえる。
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::mino::Index;
use bevy::prelude::*;

/// 盤面の1マスの大きさ。
pub const CELL: f32 = 80.0;
/// HOLD / NEXT の小さなミノの1マスの大きさ。
pub const MINI_CELL: f32 = 40.0;
/// HOLD / NEXT の枠の幅。
pub const PANEL: f32 = 400.0;
/// 盤面と枠の間、画面の端との間の余白。
pub const GAP: f32 = 40.0;
/// 枠の見出しの帯の高さ(UI)。
pub const HEADER: f32 = 56.0;
/// HOLD の枠のミノを置く部分の高さ。
const HOLD_BODY: f32 = 200.0;
/// NEXT の1つ分の高さ。
const SLOT: f32 = 120.0;
/// 見出しの帯の、文字の左の余白(UI)。
pub const HEADER_PADDING: f32 = 20.0;
/// 得点の数字の大きさ。
pub const SCORE_FONT: f32 = 60.0;
/// 見出しの文字の大きさ。
pub const FONT: f32 = 40.0;
/// 統計の文字の大きさと、行の中の見出しと値の間隔。
pub const STAT_FONT: f32 = 32.0;
pub const STAT_GAP: f32 = 16.0;
pub const STAT_LABEL_COLOR: Color = Color::srgb(0.7, 0.75, 0.9);
/// ゲームオーバーの文字の大きさ。
pub const GAME_OVER_FONT: f32 = 80.0;

/// 重なりの順番(`Transform` の z)。大きいほど手前。
/// 背景 < 地 < グリッド・枠 < 固定ブロック < ゴースト < 残像 < 操作中のミノ < 演出。HUD は UI で、最も手前。
pub const Z_BACKGROUND: f32 = 0.0;
pub const Z_PANEL: f32 = 1.0;
pub const Z_GRID: f32 = 2.0;
pub const Z_BLOCK: f32 = 3.0;
pub const Z_ACTIVE: f32 = 5.0;

pub const BACKGROUND: Color = Color::BLACK;
/// 盤面と枠の地の色。半透明で、背景が透ける。
pub const PANEL_COLOR: Color = Color::srgba(0.02, 0.02, 0.03, 0.78);
/// 背景の画像を敷く大きさ(world)と、色の乗算。16:9 の画像を、ウィンドウの縦横比がおよそ 0.5〜3.5 の間で、
/// 端が切れず黒帯も出ないように、設計解像度より大きく敷く(`AutoMin` は、見える範囲が設計解像度以上になるため)。
pub const BACKGROUND_SIZE: Vec2 = Vec2::new(6000.0, 3375.0);
pub const BACKGROUND_TINT: Color = Color::WHITE;
/// マス目の線の太さと色。
pub const GRID_THICKNESS: f32 = 2.0;
pub const GRID_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.08);
/// 外枠(盤面と HOLD・NEXT の枠の外側)の太さと色。
pub const FRAME_THICKNESS: f32 = 6.0;
pub const FRAME_COLOR: Color = Color::srgba(0.75, 0.82, 1.0, 0.9);
/// 見出しの帯の色。
pub const HEADER_COLOR: Color = Color::srgb(0.12, 0.14, 0.22);
/// ゲームオーバーの覆いの色。
pub const SHADE_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
/// 使用済みのホールドに掛ける明るさの倍率。
pub const DIM: f32 = 0.35;

/// 盤面(見える行だけ)の大きさ。
pub fn board_size(config: &BoardConfig) -> Vec2 {
    Vec2::new(config.width as f32, config.visible_rows as f32) * CELL
}

/// 設計解像度。盤面、左右の枠、余白を含む全体の大きさ。
pub fn design_size(config: &BoardConfig) -> Vec2 {
    let size = board_size(config);
    Vec2::new(size.x + 2.0 * (PANEL + 2.0 * GAP), size.y + 2.0 * GAP)
}

/// 盤面のマス `index`(隠し行を含む行番号)の中心。隠し行のマスは、盤面の上にはみ出した位置になる。
pub fn cell_center(config: &BoardConfig, index: Index) -> Vec2 {
    let size = board_size(config);
    let row = index.i - config.hidden_rows as i32;
    Vec2::new(
        (index.j as f32 + 0.5) * CELL - size.x / 2.0,
        size.y / 2.0 - (row as f32 + 0.5) * CELL,
    )
}

/// HOLD 枠の(中心、大きさ)。盤面の左で、上端をそろえる。
pub fn hold_panel(config: &BoardConfig) -> (Vec2, Vec2) {
    let size = board_size(config);
    let panel = Vec2::new(PANEL, HEADER + HOLD_BODY);
    (
        Vec2::new(
            -(size.x / 2.0 + GAP + PANEL / 2.0),
            size.y / 2.0 - panel.y / 2.0,
        ),
        panel,
    )
}

/// NEXT 枠の(中心、大きさ)。盤面の右で、上端をそろえる。
pub fn next_panel(config: &BoardConfig) -> (Vec2, Vec2) {
    let size = board_size(config);
    let panel = Vec2::new(PANEL, HEADER + config.next_visible_count as f32 * SLOT);
    (
        Vec2::new(
            size.x / 2.0 + GAP + PANEL / 2.0,
            size.y / 2.0 - panel.y / 2.0,
        ),
        panel,
    )
}

/// HOLD のミノの中心。
pub fn hold_slot(config: &BoardConfig) -> Vec2 {
    let (center, _) = hold_panel(config);
    center - Vec2::new(0.0, HEADER / 2.0)
}

/// NEXT の、順番 `count`(0 が次)のミノの中心。
pub fn next_slot(config: &BoardConfig, count: u32) -> Vec2 {
    let (center, size) = next_panel(config);
    center + Vec2::new(0.0, size.y / 2.0 - HEADER - (count as f32 + 0.5) * SLOT)
}

// ここから下は、演出の調整用。world の座標は、盤面の1マス(`CELL`)が 80。

/// ゴースト(固定ブロックの手前)と残像(ゴーストの手前、操作中のミノの奥)の重なり。
pub const Z_GHOST: f32 = 4.0;
pub const Z_TRAIL: f32 = 4.5;
/// フラッシュ、ライン消去、粒子の重なり。操作中のミノの手前。
pub const Z_EFFECT: f32 = 6.0;

/// ゴーストの不透明度(ミノの色のまま、薄くする)。
pub const GHOST_ALPHA: f32 = 0.22;

/// ロック時のフラッシュの色、不透明度、秒数、最後の大きさ(倍率)。
pub const FLASH_COLOR: Color = Color::srgb(1.0, 1.0, 0.92);
pub const FLASH_ALPHA: f32 = 0.85;
pub const FLASH_SECONDS: f32 = 0.25;
pub const FLASH_GROW: f32 = 1.35;

/// ライン消去で光る帯の色、不透明度、秒数、最後の縦の倍率。
pub const LINE_COLOR: Color = Color::WHITE;
pub const LINE_ALPHA: f32 = 0.9;
pub const LINE_SECONDS: f32 = 0.4;
pub const LINE_SHRINK: f32 = 0.1;

/// ハードドロップの残像を出す、1フレームの落下の最小値(world の長さ)、不透明度、秒数。
pub const TRAIL_MIN: f32 = 2.0 * CELL;
pub const TRAIL_ALPHA: f32 = 0.35;
pub const TRAIL_SECONDS: f32 = 0.3;

/// 滑り: 目標に近づく速さ(1秒あたり。時定数は約 17 ミリ秒で、1マスは約 70 ミリ秒)、位置と大きさの、目標に合わせる許容。
pub const SMOOTH_RATE: f32 = 60.0;
pub const SMOOTH_EPSILON: f32 = 1.0;
pub const SMOOTH_SCALE_EPSILON: f32 = 0.01;

/// 画面の揺れ。ハードドロップ、消去ライン数(0〜4)、スピン、パーフェクトクリアで足す強さ。
pub const HARD_DROP_TRAUMA: f32 = 0.25;
pub const LINE_TRAUMA: [f32; 5] = [0.0, 0.2, 0.3, 0.45, 0.7];
pub const SPIN_TRAUMA: f32 = 0.2;
pub const PERFECT_CLEAR_TRAUMA: f32 = 0.5;
/// 強さが1秒に減る量。
pub const TRAUMA_DECAY: f32 = 1.2;
/// 強さが 1 のときの、揺れの最大(world の長さ)。
pub const SHAKE_OFFSET: f32 = 40.0;
/// 揺れの速さ(1秒あたりの周期の係数)。x と y で変える。
pub const SHAKE_SPEED: Vec2 = Vec2::new(41.0, 57.0);
/// 揺れの波形。2つ目の波の周期の比と、位相(x と y)。
pub const SHAKE_DETUNE: Vec2 = Vec2::new(0.37, 0.41);
pub const SHAKE_PHASE: Vec2 = Vec2::new(1.0, 2.0);

/// 結果の文字の大きさ、色、秒数、消え始めるまでの寿命の割合。
pub const RESULT_FONT: f32 = 44.0;
pub const RESULT_ALPHA: f32 = 1.0;
pub const RESULT_COLOR: Color = Color::srgb(1.0, 0.92, 0.5);
pub const RESULT_SECONDS: f32 = 1.8;
pub const RESULT_HOLD: f32 = 0.6;

/// 粒子。大きさ、1マス(ロック)と1マス(ライン消去の行)あたりの数、速さの範囲、重力、不透明度、秒数。
pub const PARTICLE_SIZE: f32 = 14.0;
pub const PARTICLES_PER_LOCKED_CELL: usize = 2;
pub const PARTICLES_PER_CLEARED_CELL: usize = 3;
pub const PARTICLE_SPEED: (f32, f32) = (200.0, 700.0);
pub const PARTICLE_GRAVITY: f32 = 1600.0;
pub const PARTICLE_ALPHA: f32 = 0.9;
pub const PARTICLE_SECONDS: f32 = 0.7;
/// 粒子が消え始めるまでの寿命の割合と、最後の大きさ(倍率)。
pub const PARTICLE_FADE_HOLD: f32 = 0.3;
pub const PARTICLE_END_SCALE: f32 = 0.3;
