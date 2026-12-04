use bevy::prelude::Component;

/// ホールドできるか(ルールの値)。ランの間ずっと残り、既定はできない。
/// 戦闘の開始時の値で、HOLD の枠を作るかも決まる(戦闘中は変えない)。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HoldEnabled(bool);

impl HoldEnabled {
    pub fn new(enabled: bool) -> Self {
        Self(enabled)
    }

    pub fn enabled(&self) -> bool {
        self.0
    }
}

/// HOLD の枠の Entity の印。地、外枠、見出し(`Text2d`)を持つ。`HoldEnabled` が真の戦闘でだけ作る。
#[derive(Component)]
pub struct HoldPanel;
