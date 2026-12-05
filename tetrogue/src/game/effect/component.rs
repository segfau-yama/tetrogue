use crate::game::core::models::mino::MinoKind;
use crate::game::shared::layout::{NORMAL_COLOR, Z_EFFECT_TEXT, text_font};
use crate::game::shared::message::LockResult;
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};
use std::time::Duration;

/// 演出 Entity の寿命。満了したら `lifetime_system` が消す。
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Lifetime {
    timer: Timer,
}

impl Lifetime {
    pub fn new(duration: Duration) -> Self {
        Self {
            timer: Timer::new(duration, TimerMode::Once),
        }
    }

    pub fn tick(&mut self, delta: Duration) {
        self.timer.tick(delta);
    }

    pub fn finished(&self) -> bool {
        self.timer.is_finished()
    }

    /// 経過割合(0.0〜1.0)。寿命が 0 なら 1.0。
    pub fn fraction(&self) -> f32 {
        let total = self.timer.duration().as_secs_f32();
        if total <= 0.0 {
            1.0
        } else {
            (self.timer.elapsed_secs() / total).clamp(0.0, 1.0)
        }
    }
}

/// 速度・重力・回転で移動する部品(破片、火花、浮かぶ文字)。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Drift {
    velocity: Vec2,
    gravity: f32,
    spin: f32,
}

impl Drift {
    pub fn new(velocity: Vec2, gravity: f32, spin: f32) -> Self {
        Self {
            velocity,
            gravity,
            spin,
        }
    }

    pub fn velocity(&self) -> Vec2 {
        self.velocity
    }

    /// `dt` 秒だけ進め、(移動量, 回転角)を返す。
    pub fn step(&mut self, dt: f32) -> (Vec2, f32) {
        self.velocity.y -= self.gravity * dt;
        (self.velocity * dt, self.spin * dt)
    }
}

/// 寿命(`Lifetime`)の進行に合わせて不透明度を下げる部品。`Sprite` と `TextColor`・`Text2dShadow` の両方に効く。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FadeOut {
    base_alpha: f32,
    start_at: f32,
}

impl FadeOut {
    /// `start_at`(0.0〜1.0)まで `base_alpha` を保ち、そこから 0.0 へ落とす。
    pub fn new(base_alpha: f32, start_at: f32) -> Self {
        Self {
            base_alpha: base_alpha.clamp(0.0, 1.0),
            start_at: start_at.clamp(0.0, 0.99),
        }
    }

    /// 経過割合 `fraction`(0.0〜1.0)での不透明度。
    pub fn alpha_at(&self, fraction: f32) -> f32 {
        if fraction <= self.start_at {
            self.base_alpha
        } else {
            let t = ((fraction - self.start_at) / (1.0 - self.start_at)).clamp(0.0, 1.0);
            self.base_alpha * (1.0 - t)
        }
    }
}

/// 寿命(`Lifetime`)に合わせて拡大縮小するポップ演出(ダメージ数値、技名、撃破バナー)。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct PopScale {
    from: f32,
    peak: f32,
    to: f32,
    peak_at: f32,
}

impl PopScale {
    pub fn new(from: f32, peak: f32, to: f32, peak_at: f32) -> Self {
        Self {
            from,
            peak,
            to,
            peak_at: peak_at.clamp(0.01, 0.99),
        }
    }

    /// 経過割合 `fraction`(0.0〜1.0)での拡大率。
    pub fn scale_at(&self, fraction: f32) -> f32 {
        let f = fraction.clamp(0.0, 1.0);
        if f <= self.peak_at {
            let t = f / self.peak_at;
            let eased = 1.0 - (1.0 - t) * (1.0 - t);
            self.from + (self.peak - self.from) * eased
        } else {
            let t = ((f - self.peak_at) / (1.0 - self.peak_at)).min(1.0);
            let settle = (t * 2.5).min(1.0);
            let eased = 1.0 - (1.0 - settle) * (1.0 - settle);
            self.peak + (self.to - self.peak) * eased
        }
    }
}

/// `Shake` と `Kick` が共有する元の座標。両方が同じ Entity に同時に付いても位置がズレないように1つだけ保存し、両方終わったら外す。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Origin(Vec3);

impl Origin {
    pub fn new(translation: Vec3) -> Self {
        Self(translation)
    }

    pub fn translation(&self) -> Vec3 {
        self.0
    }
}

/// 減衰する振動(敵の被弾、せり上がりの盤面揺れ)。`Origin` と組にして `motion_system` が反映する。
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Shake {
    amplitude: Vec2,
    frequency: f32,
    timer: Timer,
}

impl Shake {
    pub fn new(amplitude: Vec2, frequency: f32, duration: Duration) -> Self {
        Self {
            amplitude,
            frequency,
            timer: Timer::new(duration, TimerMode::Once),
        }
    }

    pub fn tick(&mut self, delta: Duration) {
        self.timer.tick(delta);
    }

    pub fn finished(&self) -> bool {
        self.timer.is_finished()
    }

    /// 現在の揺れオフセット。満了時は 0。
    pub fn offset(&self) -> Vec2 {
        let total = self.timer.duration().as_secs_f32();
        if total <= 0.0 || self.timer.is_finished() {
            return Vec2::ZERO;
        }
        let elapsed = self.timer.elapsed_secs();
        let decay = (1.0 - elapsed / total).clamp(0.0, 1.0);
        Vec2::new(
            (elapsed * self.frequency * TAU).sin() * self.amplitude.x * decay,
            (elapsed * self.frequency * 1.3 * TAU).cos() * self.amplitude.y * decay,
        )
    }
}

/// 単発の押し込みと戻り(ハードドロップの盤面バウンス、敵の攻撃踏み込み)。`Origin` と組にして `motion_system` が反映する。
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Kick {
    impulse: Vec2,
    timer: Timer,
}

impl Kick {
    pub fn new(impulse: Vec2, duration: Duration) -> Self {
        Self {
            impulse,
            timer: Timer::new(duration, TimerMode::Once),
        }
    }

    pub fn tick(&mut self, delta: Duration) {
        self.timer.tick(delta);
    }

    pub fn finished(&self) -> bool {
        self.timer.is_finished()
    }

    /// 現在の押し込みオフセット。直後に最大で、満了時は 0。
    pub fn offset(&self) -> Vec2 {
        let total = self.timer.duration().as_secs_f32();
        if total <= 0.0 || self.timer.is_finished() {
            return Vec2::ZERO;
        }
        let t = (self.timer.elapsed_secs() / total).clamp(0.0, 1.0);
        let factor = (1.0 - t) * (1.0 - t);
        self.impulse * factor
    }
}

/// スプライトの色を一時的に光らせて元の色(`base`)へ戻す部品。連続ヒット時は元の `base` を引き継ぐ。
#[derive(Component, Clone, Debug, PartialEq)]
pub struct HitFlash {
    base: Color,
    flash: Color,
    timer: Timer,
}

impl HitFlash {
    pub fn new(base: Color, flash: Color, duration: Duration) -> Self {
        Self {
            base,
            flash,
            timer: Timer::new(duration, TimerMode::Once),
        }
    }

    pub fn base(&self) -> Color {
        self.base
    }

    pub fn tick(&mut self, delta: Duration) {
        self.timer.tick(delta);
    }

    pub fn finished(&self) -> bool {
        self.timer.is_finished()
    }

    /// 現在の色。満了時は元の `base`。
    pub fn color(&self) -> Color {
        let total = self.timer.duration().as_secs_f32();
        if total <= 0.0 || self.timer.is_finished() {
            return self.base;
        }
        let t = (self.timer.elapsed_secs() / total).clamp(0.0, 1.0);
        self.flash.mix(&self.base, t)
    }
}

/// 始点から終点へ弧を描いて飛ぶ弾。`duration` が 0 のときは即到着(進行率 1.0)として扱う。
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Projectile {
    start: Vec2,
    end: Vec2,
    arc: f32,
    z: f32,
    timer: Timer,
}

impl Projectile {
    pub fn new(start: Vec2, end: Vec2, arc: f32, z: f32, duration: Duration) -> Self {
        Self {
            start,
            end,
            arc,
            z,
            timer: Timer::new(duration, TimerMode::Once),
        }
    }

    pub fn tick(&mut self, delta: Duration) {
        self.timer.tick(delta);
    }

    pub fn finished(&self) -> bool {
        self.timer.duration().is_zero() || self.timer.is_finished()
    }

    /// 進行率(0.0〜1.0)。`duration == 0` でも `NaN` にしない。
    pub fn progress(&self) -> f32 {
        let total = self.timer.duration().as_secs_f32();
        if total <= 0.0 {
            1.0
        } else {
            (self.timer.elapsed_secs() / total).clamp(0.0, 1.0)
        }
    }

    /// 現在の world 座標。
    pub fn position(&self) -> Vec3 {
        let t = self.progress();
        let linear = self.start.lerp(self.end, t);
        let lift = 4.0 * t * (1.0 - t) * self.arc;
        Vec3::new(linear.x, linear.y + lift, self.z)
    }

    /// 進行方向の角度(ラジアン)。弾のスプライトの向きに使う。
    pub fn angle(&self) -> f32 {
        let t = self.progress();
        let tangent = (self.end - self.start) + Vec2::new(0.0, 4.0 * (1.0 - 2.0 * t) * self.arc);
        if tangent.length_squared() <= f32::EPSILON {
            0.0
        } else {
            tangent.y.atan2(tangent.x)
        }
    }
}

/// 盤面から敵へ飛ぶダメージ弾の着弾情報。`Projectile` が完了したときに `damage_impact_system` が着弾・撃破演出を出す。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageImpact {
    damage: u64,
    lethal: bool,
}

impl DamageImpact {
    pub fn new(damage: u64, lethal: bool) -> Self {
        Self { damage, lethal }
    }

    pub fn damage(&self) -> u64 {
        self.damage
    }

    pub fn is_lethal(&self) -> bool {
        self.lethal
    }

    /// ダメージの大きさに応じた段階(0〜3)。
    pub fn tier(&self) -> u8 {
        match self.damage {
            0..300 => 0,
            300..800 => 1,
            800..1500 => 2,
            _ => 3,
        }
    }

    /// 段階に応じたダメージ数値の文字の大きさ。
    pub fn font_size(&self) -> f32 {
        match self.tier() {
            0 => 38.0,
            1 => 50.0,
            2 => 64.0,
            _ => 78.0,
        }
    }

    /// 段階に応じたダメージ数値と火花の色。
    pub fn color(&self) -> Color {
        match self.tier() {
            0 => Color::srgb(1.0, 0.96, 0.8),
            1 => Color::srgb(1.0, 0.84, 0.28),
            2 => Color::srgb(1.0, 0.56, 0.18),
            _ => Color::srgb(1.0, 0.34, 0.22),
        }
    }

    /// ダメージ数値の表記。大きいダメージほど感嘆符で強調する。
    pub fn label(&self) -> String {
        match self.tier() {
            0 | 1 => format!("-{}", self.damage),
            2 => format!("-{}!", self.damage),
            _ => format!("-{}!!", self.damage),
        }
    }

    /// 敵ヒットシェイクの振幅。
    pub fn shake_amplitude(&self) -> Vec2 {
        match self.tier() {
            0 => Vec2::new(8.0, 5.0),
            1 => Vec2::new(14.0, 9.0),
            2 => Vec2::new(22.0, 14.0),
            _ => Vec2::new(30.0, 18.0),
        }
    }

    /// 着弾時の火花の数。
    pub fn spark_count(&self) -> usize {
        match self.tier() {
            0 => 8,
            1 => 12,
            2 => 16,
            _ => 22,
        }
    }

    /// ダメージ量に応じた弾の本数(1〜5)。
    pub fn bolt_count(damage: u64) -> usize {
        match damage {
            0..300 => 1,
            300..700 => 2,
            700..1300 => 3,
            1300..2000 => 4,
            _ => 5,
        }
    }

    /// 着弾時に浮かび上がるダメージ数値の Bundle。
    pub fn number_bundle(&self, pos: Vec2, jitter_x: f32) -> impl Bundle {
        (
            DamageNumber,
            Text2d::new(self.label()),
            text_font(self.font_size()),
            TextColor(self.color()),
            Transform::from_translation(pos.extend(Z_EFFECT_TEXT)).with_scale(Vec3::splat(0.45)),
            Drift::new(Vec2::new(jitter_x * 0.25, 78.0), 0.0, 0.0),
            Lifetime::new(Duration::from_millis(760)),
            PopScale::new(0.45, 1.4, 1.0, 0.16),
            FadeOut::new(1.0, 0.45),
            DespawnOnExit(AppState::Battle),
        )
    }
}

/// 敵から被弾予定ゲージへ飛ぶ攻撃弾の着弾印。完了時に `attack_impact_system` が赤い火花を出す。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttackImpact;

/// 敵 HP バーの後ろを遅れて追う白い残像バー。`Enemy` の子として `Gauge` と一緒に持つ。
#[derive(Component, Clone, Debug, PartialEq)]
pub struct HealthTrail {
    fraction: f32,
    last_target: f32,
    hold: Timer,
}

impl Default for HealthTrail {
    fn default() -> Self {
        Self::new()
    }
}

impl HealthTrail {
    /// ダメージ直後に残像が一瞬留まる時間。
    pub const HOLD: Duration = Duration::from_millis(180);
    /// 留まったあと、残像が追いつく速さ(1秒あたりの割合)。
    pub const DRAIN_PER_SEC: f32 = 1.6;

    pub fn new() -> Self {
        let mut hold = Timer::new(Self::HOLD, TimerMode::Once);
        hold.finish();
        Self {
            fraction: 1.0,
            last_target: 1.0,
            hold,
        }
    }

    pub fn fraction(&self) -> f32 {
        self.fraction
    }

    /// 敵の現在 HP 割合 `target` へ追従させ、更新後の残像割合を返す。
    pub fn sync(&mut self, target: f32, delta: Duration) -> f32 {
        let target = target.clamp(0.0, 1.0);
        if target > self.fraction {
            self.fraction = target;
            self.last_target = target;
            self.hold.finish();
            return self.fraction;
        }
        if target < self.last_target {
            self.last_target = target;
            self.hold.reset();
        }
        if !self.hold.is_finished() {
            self.hold.tick(delta);
            return self.fraction;
        }
        self.fraction = (self.fraction - Self::DRAIN_PER_SEC * delta.as_secs_f32()).max(target);
        self.fraction
    }
}

/// 盤面上部の技名・コンボ表示の印。新しい消去が起きたら前の `Callout` を消して差し替える。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Callout;

impl Callout {
    /// 固定結果から主な技名を作る(通常消去・スピン)。表示不要なら `None`。
    pub fn move_label(kind: MinoKind, result: LockResult) -> Option<String> {
        if result.spin {
            let prefix = match kind {
                MinoKind::I => "I-SPIN",
                MinoKind::O => "O-SPIN",
                MinoKind::T => "T-SPIN",
                MinoKind::S => "S-SPIN",
                MinoKind::Z => "Z-SPIN",
                MinoKind::J => "J-SPIN",
                MinoKind::L => "L-SPIN",
            };
            let suffix = match result.lines {
                0 => String::new(),
                1 => " SINGLE".to_string(),
                2 => " DOUBLE".to_string(),
                3 => " TRIPLE".to_string(),
                4 => " QUAD".to_string(),
                n => format!(" {n} LINES"),
            };
            return Some(format!("{prefix}{suffix}"));
        }
        match result.lines {
            0 => None,
            1 => Some("SINGLE".to_string()),
            2 => Some("DOUBLE".to_string()),
            3 => Some("TRIPLE".to_string()),
            4 => Some("QUAD".to_string()),
            n => Some(format!("{n} LINES")),
        }
    }

    /// 技名の色。スピンと 4 ライン以上を強調する。
    pub fn move_color(result: LockResult) -> Color {
        if result.spin {
            Color::srgb(0.86, 0.56, 1.0)
        } else if result.lines >= 4 {
            Color::srgb(0.38, 0.88, 1.0)
        } else {
            Color::srgb(0.95, 0.96, 0.98)
        }
    }

    /// REN 数に応じたコンボ文字の色。
    pub fn ren_color(ren: u32) -> Color {
        match ren {
            0..=2 => Color::srgb(0.45, 0.9, 1.0),
            3..=5 => Color::srgb(1.0, 0.85, 0.3),
            _ => Color::srgb(1.0, 0.45, 0.25),
        }
    }

    /// ポップ表示する技名・コンボのテキスト Bundle。
    pub fn bundle(
        text: impl Into<String>,
        font_size: f32,
        color: Color,
        pos: Vec2,
        duration: Duration,
    ) -> impl Bundle {
        (
            Self,
            Text2d::new(text),
            text_font(font_size),
            TextColor(color),
            Transform::from_translation(pos.extend(Z_EFFECT_TEXT)),
            Lifetime::new(duration),
            PopScale::new(0.6, 1.25, 1.0, 0.16),
            FadeOut::new(1.0, 0.55),
            DespawnOnExit(AppState::Battle),
        )
    }
}

/// 浮かび上がるダメージ数値の印。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageNumber;

/// 敵撃破バナー(「撃破！」 / 「ボス撃破！」)の印。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefeatBanner;

impl DefeatBanner {
    /// 撃破バナー本体(「撃破！」または「ボス撃破！」)の Bundle。
    pub fn title_bundle(is_boss: bool, pos: Vec2) -> impl Bundle {
        let (text, color) = if is_boss {
            ("ボス撃破！", Color::srgb(1.0, 0.48, 0.32))
        } else {
            ("撃破！", Color::srgb(1.0, 0.88, 0.32))
        };
        (
            Self,
            Text2d::new(text),
            text_font(72.0),
            TextColor(color),
            Transform::from_translation(pos.extend(Z_EFFECT_TEXT)).with_scale(Vec3::splat(0.4)),
            Lifetime::new(Duration::from_millis(1200)),
            PopScale::new(0.4, 1.32, 1.0, 0.18),
            DespawnOnExit(AppState::Battle),
        )
    }

    /// 撃破余韻中のスキップ案内(「Enter でスキップ」)の Bundle。
    pub fn hint_bundle(pos: Vec2) -> impl Bundle {
        (
            Self,
            Text2d::new("Enter でスキップ"),
            text_font(24.0),
            TextColor(NORMAL_COLOR),
            Transform::from_translation(pos.extend(Z_EFFECT_TEXT)),
            Lifetime::new(Duration::from_millis(1200)),
            DespawnOnExit(AppState::Battle),
        )
    }
}

/// 飛散する火花・破片の共通生成補助(型に属する Bundle コンストラクタ)。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Particle;

impl Particle {
    /// 角度 `angle`(ラジアン)・速さ `speed` で飛び散る四角い粒子 Bundle。
    pub fn spark(
        pos: Vec3,
        size: Vec2,
        color: Color,
        angle: f32,
        speed: f32,
        gravity: f32,
        duration: Duration,
    ) -> impl Bundle {
        let velocity = Vec2::from_angle(angle) * speed;
        (
            Self,
            Sprite::from_color(color, size),
            Transform::from_translation(pos).with_rotation(Quat::from_rotation_z(angle)),
            Drift::new(velocity, gravity, (angle - PI) * 2.5),
            Lifetime::new(duration),
            FadeOut::new(color.alpha(), 0.2),
            DespawnOnExit(AppState::Battle),
        )
    }

    /// 速度・重力・回転(`Drift`)つきで飛散する四角い破片(敵撃破の破片など)の Bundle。
    pub fn shard(
        pos: Vec3,
        size: Vec2,
        color: Color,
        drift: Drift,
        duration: Duration,
        fade_start: f32,
    ) -> impl Bundle {
        (
            Self,
            Sprite::from_color(color, size),
            Transform::from_translation(pos),
            drift,
            Lifetime::new(duration),
            FadeOut::new(color.alpha(), fade_start),
            DespawnOnExit(AppState::Battle),
        )
    }
}
