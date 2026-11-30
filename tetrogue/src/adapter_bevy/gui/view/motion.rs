//! 動きと演出の計算。World を使わない純粋な関数だけを置く。調整値は `effect`。
use super::effect::*;
use super::layout::CELL;
use crate::adapter_bevy::core::models::mino::{Index, Mino};
use bevy::prelude::Vec2;

/// `age` 秒が `seconds` 秒のうちどこまでかを、0〜1 で返す。長いフレームでも 1 を超えない。
pub fn progress(age: f32, seconds: f32) -> f32 {
    (age / seconds).clamp(0.0, 1.0)
}

/// 最初が速く、終わりがゆるやかな補間。0〜1 を 0〜1 に写す。
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t)
}

/// なめらかに始まり、なめらかに終わる補間。
fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// 滑らせてよい移動か。種類と向きが同じで、位置だけが違うときに限る。
pub fn is_slide(previous: &Mino, current: &Mino) -> bool {
    previous.kind == current.kind
        && previous.direction == current.direction
        && previous.index != current.index
}

/// ミノが `delta`(ワールド座標)だけ動いたときの、新しい滑りの開始時のずれ。
/// 今表示している位置 `current_offset` から続け、遅れすぎないように切り詰める。
pub fn retarget_slide(current_offset: Vec2, delta: Vec2) -> Vec2 {
    (current_offset - delta).clamp_length_max(SLIDE_MAX_LAG_CELLS * CELL)
}

/// 滑り始めてから `age` 秒後の、本来の位置からのずれ。`SLIDE_SECONDS` 後に 0 になる。
pub fn slide_offset(start: Vec2, age: f32) -> Vec2 {
    start * (1.0 - ease_out(progress(age, SLIDE_SECONDS)))
}

/// 揺れ始めてから `age` 秒後の、盤面のずれ。すぐ下がり、戻る。`SHAKE_SECONDS` 後に 0 になる。
pub fn shake_offset(age: f32) -> Vec2 {
    let rest = 1.0 - progress(age, SHAKE_SECONDS);
    Vec2::new(0.0, -SHAKE_DISTANCE * rest * rest)
}

/// 固定したマス `cells` のうち、固定の光を出すマスの、ライン消去のあとの位置。
/// 消える行のマスは除き、残るマスは、下で消えた行の数だけ下がる。`rows` は消える行の番号。
pub fn lock_flash_cells(cells: &[Index], rows: &[usize]) -> Vec<Index> {
    cells
        .iter()
        .filter(|cell| !rows.contains(&(cell.i as usize)))
        .map(|cell| Index {
            i: cell.i + rows.iter().filter(|&&row| row as i32 > cell.i).count() as i32,
            j: cell.j,
        })
        .collect()
}

/// 演出の Sprite の種類。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EffectKind {
    /// 固定したマスの光。
    LockFlash,
    /// ハードドロップの光の筋。
    Streak,
    /// 消える行の光。
    ClearBar,
    /// 消えるときの粒。`velocity` は初速(ワールド座標/秒、y は上が正)。
    Particle { velocity: Vec2 },
}

/// 演出の Sprite の、ある時点の見え方。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectLook {
    pub alpha: f32,
    /// 大きさの倍率。
    pub scale: Vec2,
    /// 元の位置からのずれ。
    pub offset: Vec2,
}

/// 演出が続く時間。
pub fn effect_seconds(kind: EffectKind) -> f32 {
    match kind {
        EffectKind::LockFlash => LOCK_FLASH_SECONDS,
        EffectKind::Streak => STREAK_SECONDS,
        EffectKind::ClearBar => CLEAR_BAR_SECONDS,
        EffectKind::Particle { .. } => PARTICLE_SECONDS,
    }
}

/// 演出を `age` 秒後に見たときの見え方。1回光って、薄くなるだけで、点滅はしない。
pub fn effect_look(kind: EffectKind, age: f32) -> EffectLook {
    let t = progress(age, effect_seconds(kind));
    let fade = 1.0 - t;
    let seconds = t * effect_seconds(kind);
    match kind {
        EffectKind::LockFlash => EffectLook {
            alpha: LOCK_FLASH_ALPHA * fade,
            scale: Vec2::ONE,
            offset: Vec2::ZERO,
        },
        EffectKind::Streak => EffectLook {
            alpha: STREAK_ALPHA * fade,
            scale: Vec2::new(1.0 - 0.5 * t, 1.0),
            offset: Vec2::ZERO,
        },
        // 横に縮みながら薄くなる。
        EffectKind::ClearBar => EffectLook {
            alpha: CLEAR_BAR_ALPHA * fade,
            scale: Vec2::new(1.0 - t * t, 1.0),
            offset: Vec2::ZERO,
        },
        EffectKind::Particle { velocity } => EffectLook {
            alpha: PARTICLE_ALPHA * fade,
            scale: Vec2::splat(1.0 - 0.5 * t),
            offset: velocity * seconds
                + Vec2::new(0.0, -0.5 * PARTICLE_GRAVITY * seconds * seconds),
        },
    }
}

/// 0 以上 1 未満の、`seed` から決まる値。乱数は使わず、ミノの出現順に影響しない。
fn hash_unit(seed: u32) -> f32 {
    let a = seed.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    let b = (a ^ (a >> 15)).wrapping_mul(0x2C1B_3C6D);
    let c = (b ^ (b >> 12)).wrapping_mul(0x297A_2D39);
    ((c ^ (c >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}

/// 行 `row` の `n` 番目の粒の、(行の中心からの横のずれ、初速)。`width` は行の幅。
pub fn particle_launch(row: usize, n: usize, width: f32) -> (f32, Vec2) {
    let seed = (row as u32)
        .wrapping_mul(64)
        .wrapping_add(n as u32)
        .wrapping_mul(4);
    (
        (hash_unit(seed) - 0.5) * width,
        Vec2::new(
            (hash_unit(seed + 1) - 0.5) * 2.0 * PARTICLE_SPEED,
            PARTICLE_LIFT_MIN + hash_unit(seed + 2) * PARTICLE_LIFT_RANGE,
        ),
    )
}

/// 消える `rows` 行のそれぞれに出す粒の数。全体で `CLEAR_PARTICLES_MAX` を超えない。
pub fn particles_per_row(rows: usize) -> usize {
    CLEAR_PARTICLES_PER_ROW.min(CLEAR_PARTICLES_MAX.checked_div(rows).unwrap_or(0))
}

/// 消したライン数に応じた文字。1〜4 ライン以外は `None`。
pub fn clear_label(lines: usize) -> Option<&'static str> {
    match lines {
        1 => Some("SINGLE"),
        2 => Some("DOUBLE"),
        3 => Some("TRIPLE"),
        4 => Some("QUAD"),
        _ => None,
    }
}

/// 消去の文字の大きさ。QUAD だけ大きい。
pub fn clear_label_font(lines: usize) -> f32 {
    if lines >= 4 {
        CLEAR_TEXT_QUAD_FONT
    } else {
        CLEAR_TEXT_FONT
    }
}

/// 消去の文字を `age` 秒後に見たときの、(大きさの倍率、アルファ)。終わったら `None`。
/// 出るときは素早く大きさと濃さが決まり、消えるときはなめらかに薄くなる。
pub fn clear_text_style(age: f32) -> Option<(f32, f32)> {
    let fade_start = CLEAR_TEXT_POP_SECONDS + CLEAR_TEXT_HOLD_SECONDS;
    (age < fade_start + CLEAR_TEXT_FADE_SECONDS).then(|| {
        let pop = progress(age, CLEAR_TEXT_POP_SECONDS);
        let scale = 1.0 + (CLEAR_TEXT_POP_SCALE - 1.0) * (1.0 - ease_out(pop));
        let alpha_in = progress(age, CLEAR_TEXT_POP_SECONDS * 0.5);
        let alpha_out = 1.0 - smooth(progress(age - fade_start, CLEAR_TEXT_FADE_SECONDS));
        (scale, alpha_in * alpha_out)
    })
}
