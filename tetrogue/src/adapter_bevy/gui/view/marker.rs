use super::effect::SHAKE_SECONDS;
use super::motion::EffectKind;
use crate::adapter_bevy::core::models::mino::Mino;
use bevy::prelude::*;

/// 固定済みのブロック。盤面が変わったときに作り直す。
#[derive(Component)]
pub struct LockedBlock;

/// 着地位置のブロック。
#[derive(Component)]
pub struct GhostBlock;

/// 操作中のミノのブロック。
#[derive(Component)]
pub struct ActiveBlock;

/// HOLD 枠のブロック。
#[derive(Component)]
pub struct HoldBlock;

/// NEXT 枠のブロック。
#[derive(Component)]
pub struct NextBlock;

/// ゲームオーバーで盤面を暗くする覆い。
#[derive(Component)]
pub struct ShadeCover;

/// HOLD / NEXT の見出しの白い帯。
#[derive(Component)]
pub struct HeaderBand;

/// HOLD / NEXT の見出しの文字。
#[derive(Component)]
pub struct HeaderLabel;

/// 統計の項目。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatKind {
    Pieces,
    Lines,
    Time,
}

/// 統計の項目名の文字。
#[derive(Component)]
pub struct StatLabel;

/// 統計の数字の文字。
#[derive(Component)]
pub struct StatValue(pub StatKind);

/// 数字の横の小さい文字(`Pieces` は1秒あたりの数、`Time` はミリ秒)。`StatValue` の子。
#[derive(Component)]
pub struct StatSub(pub StatKind);

/// ブロックの画像。白に近い灰色で、Sprite の色を掛けて使う。
#[derive(Resource, Default)]
pub struct BlockImages {
    pub block: Handle<Image>,
}

/// 盤面の枠、グリッド、ブロック、演出の親。ハードドロップで、これを動かして全体を揺らす。
/// HOLD / NEXT と文字は子にしないので、揺れない。
#[derive(Component)]
#[require(Transform, Visibility, BoardShake)]
pub struct BoardRoot;

/// 盤面の揺れの経過時間(秒)。`SHAKE_SECONDS` 以上なら揺れていない。
#[derive(Component)]
pub struct BoardShake {
    pub age: f32,
}

impl Default for BoardShake {
    fn default() -> Self {
        Self { age: SHAKE_SECONDS }
    }
}

/// 操作中のミノのブロックの親。左右移動と落下で、本来の位置からのずれを `Transform` で持つ。
#[derive(Component)]
#[require(Transform, Visibility, ActiveSlide)]
pub struct ActiveRoot;

/// 操作中のミノの滑りの状態。
#[derive(Component, Default)]
pub struct ActiveSlide {
    /// 前の更新のミノ。種類と向きが同じで位置だけが変わったときに限って滑らせる。
    pub last: Option<Mino>,
    /// 最後に動いた時点の、本来の位置からのずれ(ワールド座標)。
    pub start: Vec2,
    /// 最後に動いてからの時間(秒)。
    pub age: f32,
}

/// 固定、ハードドロップ、ライン消去の演出の Sprite。時間が過ぎたら消す。
#[derive(Component)]
pub struct Effect {
    pub kind: EffectKind,
    pub age: f32,
    /// アルファを掛ける前の色。
    pub color: Color,
    /// 動く前の中心。
    pub origin: Vec2,
}

/// 消去の文字(SINGLE など)。常に1つだけ。
#[derive(Component)]
pub struct ClearText {
    pub age: f32,
    pub lines: usize,
}

/// T-SPIN / T-SPIN MINI の文字。`ClearText` と同じ寿命で、続けて演出が起きたら置き換える。
#[derive(Component)]
pub struct SpinText;

/// BACK-TO-BACK の文字。`ClearText` と同じ寿命で、続けて演出が起きたら置き換える。
#[derive(Component)]
pub struct BackToBackText;

/// `SpinText` と `BackToBackText` の動き。`color` はアルファを掛ける前の色。
#[derive(Component)]
pub struct ResultText {
    pub age: f32,
    pub color: Color,
}

/// REN の文字(`n REN`)。常に1つだけ。1 REN 以上の間は出したままにする。
#[derive(Component)]
pub struct RenText {
    pub ren: u32,
    /// 最後に REN が増えてからの時間(秒)。強調に使う。
    pub age: f32,
    /// 途切れてからの時間(秒)。途切れていなければ `None`。
    pub fade: Option<f32>,
}

/// PERFECT CLEAR の文字。常に1つだけ。
#[derive(Component)]
pub struct PerfectClearText {
    pub age: f32,
}

/// スコアの項目名の文字。
#[derive(Component)]
pub struct ScoreLabel;

/// スコアの数字の文字。
#[derive(Component)]
pub struct ScoreValue;
