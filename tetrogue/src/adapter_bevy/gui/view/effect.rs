//! 見た目の調整値。見た目を変えるときはここだけを触る。
use super::layout::CELL;
use bevy::prelude::Vec2;

/// 枠の線の太さ。
pub const FRAME_BORDER: f32 = 3.0;
/// 枠の角の丸さ。0 なら角を丸めない。
pub const FRAME_RADIUS: f32 = 0.0;
/// 枠の外側に足す、縁をなめらかに描くための余白。
const FRAME_MARGIN: f32 = 2.0;
/// 盤面と HOLD / NEXT の塗りのアルファ。1 未満にすると、背景の写真が透ける。
pub const PANEL_ALPHA: f32 = 1.0;
/// 着地位置のブロックのアルファ。
pub const GHOST_ALPHA: f32 = 0.3;
/// グリッドの線のアルファ。
pub const GRID_ALPHA: f32 = 0.07;
/// 背景の写真の明るさ(元の画像に掛ける)。
pub const BACKGROUND_BRIGHTNESS: f32 = 0.85;
/// 背景の写真の高さ(ワールド座標)。窓の形が変わっても画面を覆うように、表示範囲より大きくする。
pub const BACKGROUND_HEIGHT: f32 = 2400.0;
/// 背景の写真の縦横比(幅 / 高さ)。
pub const BACKGROUND_ASPECT: f32 = 16.0 / 9.0;

/// 枠を描く四角形の大きさ。内側の大きさ `inner` に、線と余白の分を足す。
pub fn frame_quad_size(inner: Vec2) -> Vec2 {
    inner + Vec2::splat(2.0 * (FRAME_BORDER + FRAME_MARGIN))
}

/// 文字を作るときの大きさの比。文字は `font_size = ワールドの大きさ * TEXT_RASTER` で作り、
/// Transform の scale を `1 / TEXT_RASTER` にして、ワールドの大きさに戻す。
/// 文字は、カメラの拡大縮小ではなくウィンドウの倍率だけで作られるので、画面に出る大きさに近づけるとぼけない。
/// 画面の倍率は、ウィンドウが小さいほど 1 より小さい(1280x720 で約 0.43)。
pub const TEXT_RASTER: f32 = 0.75;
/// 行の高さ(文字の大きさに対する比)。
pub const TEXT_LINE_HEIGHT: f32 = 1.2;
/// 行の下端からベースラインまでの距離(文字の大きさに対する比)。既定のフォント(Fira Mono)の値。
pub const TEXT_DESCENT: f32 = 0.265;
/// 文字の影のずれ(ワールドの大きさ)。背景の写真の上でも読めるようにする。
pub const TEXT_SHADOW_OFFSET: Vec2 = Vec2::new(3.0, -3.0);
/// 文字の影のアルファ。
pub const TEXT_SHADOW_ALPHA: f32 = 0.85;
/// 項目名の文字のアルファ。
pub const STAT_LABEL_ALPHA: f32 = 0.85;

/// 見出し(HOLD / NEXT)の文字の大きさ。
pub const HEADER_FONT: f32 = 32.0;
/// 見出しの字間。大文字を少し広げる。
pub const HEADER_SPACING: f32 = 5.0;
/// 統計の項目名の大きさ。
pub const STAT_LABEL_FONT: f32 = 30.0;
/// 統計の項目名の字間。
pub const STAT_LABEL_SPACING: f32 = 4.0;
/// 統計の数字の大きさ。
pub const STAT_VALUE_FONT: f32 = 84.0;
/// 統計の数字の字間。マイナスで詰める。
pub const STAT_VALUE_SPACING: f32 = -4.0;
/// 数字の横に付ける小さい文字(1秒あたりの数、ミリ秒)の大きさ。
pub const STAT_SUB_FONT: f32 = 40.0;
/// 小さい文字の字間。
pub const STAT_SUB_SPACING: f32 = 0.0;
/// 統計の項目どうしの間隔(ベースラインから次のベースラインまで)。
pub const STAT_PITCH: f32 = 150.0;
/// 項目名のベースラインが、数字のベースラインより上にある距離。
pub const STAT_LABEL_RISE: f32 = 80.0;

// --- 動きと演出。ゲームの判定や操作の速さには関わらない。時間の単位は秒。 ---

/// 操作中のミノが左右移動と落下で滑る時間。
pub const SLIDE_SECONDS: f32 = 0.065;
/// 滑っている途中の、本来の位置からの遅れの上限(マス)。速い移動でも大きく遅れて見えない。
pub const SLIDE_MAX_LAG_CELLS: f32 = 1.0;

/// ハードドロップで盤面が下へ揺れて戻る時間。
pub const SHAKE_SECONDS: f32 = 0.09;
/// 盤面が揺れる最大の距離(ワールド座標、下向き)。
pub const SHAKE_DISTANCE: f32 = 6.0;

/// ハードドロップの光の筋の長さ(時間)。
pub const STREAK_SECONDS: f32 = 0.16;
/// 光の筋の最大のアルファ。
pub const STREAK_ALPHA: f32 = 0.2;
/// 光の筋の幅(1マスに対する比)。
pub const STREAK_WIDTH_RATIO: f32 = 0.7;

/// 固定したマスが光る時間。
pub const LOCK_FLASH_SECONDS: f32 = 0.12;
/// 固定したマスの光の最大のアルファ。
pub const LOCK_FLASH_ALPHA: f32 = 0.5;

/// 消える行が光って縮む時間。
pub const CLEAR_BAR_SECONDS: f32 = 0.22;
/// 消える行の光の最大のアルファ。
pub const CLEAR_BAR_ALPHA: f32 = 0.55;

/// 1行あたりに出す粒の数の上限。
pub const CLEAR_PARTICLES_PER_ROW: usize = 8;
/// 1回の消去で出す粒の数の上限。
pub const CLEAR_PARTICLES_MAX: usize = 24;
/// 画面に同時にある粒の数の上限。続けて消しても、これより増えない。
pub const PARTICLES_ALIVE_MAX: usize = 72;
/// 粒が消えるまでの時間。
pub const PARTICLE_SECONDS: f32 = 0.35;
/// 粒の1辺の長さ(ワールド座標)。
pub const PARTICLE_SIZE: f32 = 10.0;
/// 粒の最大のアルファ。
pub const PARTICLE_ALPHA: f32 = 0.7;
/// 粒の横向きの最大の速さ(ワールド座標/秒)。左右に同じだけ散る。
pub const PARTICLE_SPEED: f32 = 360.0;
/// 粒の上向きの速さの下限と幅。
pub const PARTICLE_LIFT_MIN: f32 = 60.0;
pub const PARTICLE_LIFT_RANGE: f32 = 280.0;
/// 粒が下へ引かれる加速度。
pub const PARTICLE_GRAVITY: f32 = 900.0;

/// 消去の文字(SINGLE など)の大きさ。QUAD だけ大きい。
pub const CLEAR_TEXT_FONT: f32 = 64.0;
pub const CLEAR_TEXT_QUAD_FONT: f32 = 84.0;
/// 消去の文字の字間。
pub const CLEAR_TEXT_SPACING: f32 = 3.0;
/// 文字が出るときに、素早く大きさと濃さが決まる時間。
pub const CLEAR_TEXT_POP_SECONDS: f32 = 0.08;
/// 出るときの最初の大きさ(最終の大きさに対する比)。
pub const CLEAR_TEXT_POP_SCALE: f32 = 1.2;
/// 出たあと、そのまま見せている時間。
pub const CLEAR_TEXT_HOLD_SECONDS: f32 = 0.35;
/// なめらかに消える時間。
pub const CLEAR_TEXT_FADE_SECONDS: f32 = 0.4;

// --- スコア、T-Spin、REN、Perfect Clear。ゲームの判定や操作の速さには関わらない。 ---

/// 等幅フォント(Fira Mono)の字の幅(文字の大きさに対する比)。文字がはみ出さないかの見積もりに使う。
pub const TEXT_ADVANCE: f32 = 0.6;

/// スコアの表示幅。盤面の右の余白の外側から NEXT 枠の右端まで。大きな値は、この幅に収まるように小さくする。
pub const SCORE_WIDTH: f32 = 400.0;

/// 消去の文字の位置の、中心(`clear_label_point`)からの高さ(上が正)。文字どうしが、最も大きく表示されても重ならない間隔にする。
pub const SPIN_ROW_OFFSET: f32 = 120.0;
pub const BACK_TO_BACK_ROW_OFFSET: f32 = -95.0;
pub const REN_ROW_OFFSET: f32 = -200.0;

/// T-SPIN の文字の大きさと字間。小さめ。
pub const SPIN_TEXT_FONT: f32 = 40.0;
pub const SPIN_TEXT_SPACING: f32 = 4.0;
/// BACK-TO-BACK の文字の大きさと字間。
pub const BACK_TO_BACK_FONT: f32 = 32.0;
pub const BACK_TO_BACK_SPACING: f32 = 3.0;

/// REN の文字の大きさ。数が増えると `REN_FONT_MAX` まで少しずつ大きくなる。
pub const REN_FONT: f32 = 52.0;
pub const REN_FONT_MAX: f32 = 76.0;
/// REN の文字の字間。
pub const REN_SPACING: f32 = 3.0;
/// REN の強調(大きさ・色)が上限になる REN の数。
pub const REN_LEVEL_MAX: u32 = 10;
/// REN が増えたときに、短く大きくなる最初の倍率と、その時間。
pub const REN_PULSE_SCALE: f32 = 1.25;
pub const REN_PULSE_SECONDS: f32 = 0.18;
/// REN が途切れたときに、なめらかに消える時間。
pub const REN_FADE_SECONDS: f32 = 0.35;

/// T-Spin の光(枠と中心の光)が続く時間。
pub const SPIN_SECONDS: f32 = 0.4;
/// 枠の最初の半分の大きさと、広がりきったときの半分の大きさ。
pub const SPIN_FRAME_START: f32 = CELL * 1.0;
pub const SPIN_FRAME_END: f32 = CELL * 2.2;
/// 枠の線の太さ。
pub const SPIN_FRAME_THICKNESS: f32 = 8.0;
/// 枠の最大のアルファ。
pub const SPIN_FRAME_ALPHA: f32 = 0.8;
/// 中心の光の最大のアルファと、広がる倍率。
pub const SPIN_GLOW_ALPHA: f32 = 0.5;
pub const SPIN_GLOW_GROW: f32 = 1.6;
/// T-Spin Mini の演出の強さ(通常の T-Spin が 1)。アルファと広がりに掛ける。
pub const SPIN_MINI_STRENGTH: f32 = 0.5;
/// T-Spin で飛ばす粒の数。Mini は少ない。
pub const SPIN_PARTICLES: usize = 10;
pub const SPIN_MINI_PARTICLES: usize = 4;
/// T-Spin の粒の最大の速さ(ワールド座標/秒)。
pub const SPIN_PARTICLE_SPEED: f32 = 420.0;

/// PERFECT CLEAR の文字の大きさと字間。2 行で、盤面の幅に収まる。
pub const PERFECT_CLEAR_FONT: f32 = 130.0;
pub const PERFECT_CLEAR_SPACING: f32 = 4.0;
/// PERFECT CLEAR が出てから消えるまでの時間。
pub const PERFECT_CLEAR_SECONDS: f32 = 1.5;
/// 出るときに、素早く濃さが決まる時間と、その最初の大きさ。
pub const PERFECT_CLEAR_POP_SECONDS: f32 = 0.1;
pub const PERFECT_CLEAR_POP_SCALE: f32 = 1.15;
/// 出たあと、すぐ薄くなって、操作中のミノが見えやすくなる時間と、そのときのアルファ。
pub const PERFECT_CLEAR_DIM_SECONDS: f32 = 0.35;
pub const PERFECT_CLEAR_REST_ALPHA: f32 = 0.35;
/// Perfect Clear で飛ばす粒の数。
pub const PERFECT_CLEAR_PARTICLES: usize = 28;
/// Perfect Clear の粒の最大の速さ(ワールド座標/秒)。
pub const PERFECT_CLEAR_PARTICLE_SPEED: f32 = 480.0;
