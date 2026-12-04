use crate::game::core::models::score_board::ScoreTable;
use crate::game::score::component::{B2bBonus, ComboBonus, PerfectClearBonus, SpinBonus};
use crate::game::shared::component::{Caption, Card, Limit, Player};
use bevy::prelude::*;

/// 1レベルごとに増えるパーセント(4枚とも同じ)。効果の部品に持たせ、system は部品から読む。
const PERCENT_PER_LEVEL: u64 = 20;
/// カードの最大レベル。
const MAX_LEVEL: u32 = 5;

/// プレイヤーに、点数表(`ScoreTable`)の既定値を付ける。`Player` が追加されたときに動く。
/// カードの効果(`EnterSet::Build`)は、この表の項目を、戦闘の開始時に既定値から作り直す。
pub fn rule_setup_system(add: On<Add<Player>>, mut commands: Commands) {
    commands.entity(add.entity).insert(ScoreTable::default());
}

/// カードの定義(スピン強化、REN 強化、B2B 強化、パーフェクトクリア強化)を作る(`Startup`)。アプリの間ずっと残る。
/// カードはラン中だけ持つ(保存しない)ので、`Name` はセーブに関係しない。
pub fn card_define_system(mut commands: Commands) {
    commands.spawn((
        Card,
        SpinBonus::new(PERCENT_PER_LEVEL),
        Limit::new(MAX_LEVEL),
        Caption::new("スピン強化", "SPIN", "スピンの点数が1レベルごとに +20%"),
        Name::new("spin_bonus"),
    ));
    commands.spawn((
        Card,
        ComboBonus::new(PERCENT_PER_LEVEL),
        Limit::new(MAX_LEVEL),
        Caption::new("REN 強化", "REN", "REN の加点が1レベルごとに +20%"),
        Name::new("combo_bonus"),
    ));
    commands.spawn((
        Card,
        B2bBonus::new(PERCENT_PER_LEVEL),
        Limit::new(MAX_LEVEL),
        Caption::new("B2B 強化", "B2B", "B2B の倍率の上乗せが1レベルごとに +20%"),
        Name::new("b2b_bonus"),
    ));
    commands.spawn((
        Card,
        PerfectClearBonus::new(PERCENT_PER_LEVEL),
        Limit::new(MAX_LEVEL),
        Caption::new(
            "PC 強化",
            "PC",
            "パーフェクトクリアの点数が1レベルごとに +20%",
        ),
        Name::new("perfect_clear_bonus"),
    ));
}

/// 戦闘の開始時(`EnterSet::Build`)に、`Player` の点数表のスピンの点数を、既定値から作り直す。
/// `Player` の子のスピン強化の数がレベルで、レベル L のとき、既定値の (100 + 20×L)% になる(子の分のパーセントを足す)。0 個なら既定値。定義(親を持たない)は数えない。
/// 現在の値からは計算しない(何回流しても同じ結果になる)。
pub fn spin_bonus_system(
    player: Single<(Entity, &mut ScoreTable), With<Player>>,
    bonuses: Query<(&ChildOf, &SpinBonus)>,
) {
    let (player, mut table) = player.into_inner();
    let percent = 100
        + bonuses
            .iter()
            .filter(|(child_of, _)| child_of.parent() == player)
            .map(|(_, bonus)| bonus.percent())
            .sum::<u64>();
    let base = ScoreTable::default();
    table.set_if_neq(
        table.with_spin_points(base.spin_points().map(|points| points * percent / 100)),
    );
}

/// 戦闘の開始時(`EnterSet::Build`)に、コンボの加点を、既定値から作り直す。規則は `spin_bonus_system` と同じ。
pub fn combo_bonus_system(
    player: Single<(Entity, &mut ScoreTable), With<Player>>,
    bonuses: Query<(&ChildOf, &ComboBonus)>,
) {
    let (player, mut table) = player.into_inner();
    let percent = 100
        + bonuses
            .iter()
            .filter(|(child_of, _)| child_of.parent() == player)
            .map(|(_, bonus)| bonus.percent())
            .sum::<u64>();
    let base = ScoreTable::default();
    table.set_if_neq(table.with_combo_points(base.combo_points() * percent / 100));
}

/// 戦闘の開始時(`EnterSet::Build`)に、Back-to-Back の倍率を、既定値から作り直す。上乗せの部分(既定の 150% のうちの 50)だけが増える。
/// レベル L のとき、`100 + 50 × (100 + 20×L) / 100`(L = 0 で 150、L = 5 で 200)。
pub fn b2b_bonus_system(
    player: Single<(Entity, &mut ScoreTable), With<Player>>,
    bonuses: Query<(&ChildOf, &B2bBonus)>,
) {
    let (player, mut table) = player.into_inner();
    let percent = 100
        + bonuses
            .iter()
            .filter(|(child_of, _)| child_of.parent() == player)
            .map(|(_, bonus)| bonus.percent())
            .sum::<u64>();
    let extra = ScoreTable::default().b2b_percent() - 100;
    table.set_if_neq(table.with_b2b_percent(100 + extra * percent / 100));
}

/// 戦闘の開始時(`EnterSet::Build`)に、パーフェクトクリアの点数(通常と、Back-to-Back の 4 ライン消去の両方)を、既定値から作り直す。規則は `spin_bonus_system` と同じ。
pub fn perfect_clear_bonus_system(
    player: Single<(Entity, &mut ScoreTable), With<Player>>,
    bonuses: Query<(&ChildOf, &PerfectClearBonus)>,
) {
    let (player, mut table) = player.into_inner();
    let percent = 100
        + bonuses
            .iter()
            .filter(|(child_of, _)| child_of.parent() == player)
            .map(|(_, bonus)| bonus.percent())
            .sum::<u64>();
    let base = ScoreTable::default();
    table.set_if_neq(
        table.with_perfect_clear_points(
            base.perfect_clear_points()
                .map(|points| points * percent / 100),
            base.perfect_clear_b2b_quad_points() * percent / 100,
        ),
    );
}
