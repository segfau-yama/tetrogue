use bevy::input::keyboard::KeyCode;
use std::time::Duration;
use tetrogue::game::core::services::spawn::NEXT_LEN;
use tetrogue::game::mino::component::LockDown;
use tetrogue::game::shared::config::{
    BattleConfig, BoardConfig, ControlConfig, EnemyConfig, HandlingConfig, RelicConfig, RelicKind,
};

#[test]
fn board_config_は盤面の初期値と重力を読む() {
    let config = BoardConfig::load();
    assert_eq!(config.width, 10);
    assert_eq!(config.visible_rows, 20);
    assert_eq!(config.hidden_rows, 20);
    assert!(config.gravity_seconds > 0.0);
}

#[test]
fn control_config_は複数のキーを割り当てられる() {
    let config = ControlConfig::load();
    assert_eq!(config.hard_drop, vec![KeyCode::KeyW, KeyCode::Space]);
    assert_eq!(config.quit, vec![KeyCode::Escape]);
    assert_eq!(config.hold, vec![KeyCode::ShiftLeft, KeyCode::KeyC]);
    assert!(!config.shift_left.is_empty() && !config.rotate_cw.is_empty());
}

#[test]
fn handling_config_は時間をミリ秒から変える() {
    let config = HandlingConfig::load();
    assert_eq!(config.das(), Duration::from_millis(config.das_ms.into()));
    assert_eq!(config.arr(), Duration::from_millis(config.arr_ms.into()));
    assert_eq!(config.dcd(), Duration::from_millis(config.dcd_ms.into()));
    assert!(config.sdf >= 0.0);
}

#[test]
fn control_config_はメニューのキーを持ち_決定にハードドロップのキーを使わない() {
    let config = ControlConfig::load();
    assert!(!config.menu_up.is_empty() && !config.menu_down.is_empty());
    assert_eq!(config.menu_confirm, vec![KeyCode::Enter]);
    assert!(
        config
            .menu_confirm
            .iter()
            .all(|key| !config.hard_drop.contains(key))
    );
}

#[test]
fn enemy_config_は敵の能力値の係数を読む() {
    let config = EnemyConfig::load();
    assert_eq!(config.base_hp, 1000);
    assert_eq!(config.hp_per_floor, 300);
    assert_eq!(config.hp_per_floor_squared, 20);
    assert_eq!(config.boss_hp_percent, 300);
    assert_eq!(config.base_interval_ms, 12_000);
    assert_eq!(config.interval_step_ms, 300);
    assert_eq!(config.min_interval_ms, 3_000);
    assert_eq!(config.boss_interval_percent, 70);
    assert_eq!(config.floors_per_extra_line, 3);
    assert_eq!(config.boss_extra_lines, 1);
    assert_eq!(config.delay_ms, 6_000);
    assert_eq!(config.boss_delay_ms, 4_000);
}

#[test]
fn battle_config_は相殺の基準を読む() {
    assert_eq!(BattleConfig::load().points_per_line, 200);
}

#[test]
#[should_panic(expected = "盤面の幅")]
fn board_config_は幅が小さすぎると読み込めない() {
    BoardConfig::parse("width = 3\nvisible_rows = 20\nhidden_rows = 20\ngravity_seconds = 1.0");
}

#[test]
#[should_panic(expected = "隠し行")]
fn board_config_は隠し行が0だと読み込めない() {
    BoardConfig::parse("width = 10\nvisible_rows = 20\nhidden_rows = 0\ngravity_seconds = 1.0");
}

#[test]
#[should_panic(expected = "gravity_seconds")]
fn board_config_は重力が0だと読み込めない() {
    BoardConfig::parse("width = 10\nvisible_rows = 20\nhidden_rows = 20\ngravity_seconds = 0.0");
}

#[test]
#[should_panic(expected = "board.toml の形式")]
fn board_config_は知らない項目があると読み込めない() {
    BoardConfig::parse(
        "width = 10\nvisible_rows = 20\nhidden_rows = 20\ngravity_seconds = 1.0\nextra = 1",
    );
}

fn enemy_toml(replace: (&str, &str)) -> String {
    include_str!("../../../config/enemy.toml")
        .lines()
        .map(|line| {
            if line.starts_with(replace.0) {
                replace.1.to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
#[should_panic(expected = "boss_hp_percent")]
fn enemy_config_はボスの_hp_の割合が0だと読み込めない() {
    EnemyConfig::parse(&enemy_toml(("boss_hp_percent", "boss_hp_percent = 0")));
}

#[test]
#[should_panic(expected = "base_hp")]
fn enemy_config_は基準の_hp_が0だと読み込めない() {
    EnemyConfig::parse(&enemy_toml(("base_hp", "base_hp = 0")));
}

#[test]
#[should_panic(expected = "HP が0")]
fn 敵の能力値の確認は_ボスの_hp_が0になる設定を拒否する() {
    let config = EnemyConfig {
        base_hp: 1,
        hp_per_floor: 0,
        hp_per_floor_squared: 0,
        boss_hp_percent: 50,
        ..EnemyConfig::load()
    };
    tetrogue::game::enemy::component::EnemyStats::check(&config);
}

#[test]
fn 敵の能力値の確認は_既定の設定を通す() {
    tetrogue::game::enemy::component::EnemyStats::check(&EnemyConfig::load());
}

#[test]
#[should_panic(expected = "points_per_line")]
fn battle_config_は相殺の基準が0だと読み込めない() {
    BattleConfig::parse("points_per_line = 0");
}

#[test]
fn enemy_config_はゴールドの係数を読む() {
    let config = EnemyConfig::load();
    assert_eq!(config.base_gold, 10);
    assert_eq!(config.gold_per_floor, 2);
    assert_eq!(config.boss_gold_percent, 300);
}

#[test]
#[should_panic(expected = "boss_gold_percent")]
fn enemy_config_はボスのゴールドの割合が0だと読み込めない() {
    EnemyConfig::parse(&enemy_toml(("boss_gold_percent", "boss_gold_percent = 0")));
}

#[test]
fn enemy_config_は基準のゴールドが0でも読み込める() {
    assert_eq!(
        EnemyConfig::parse(&enemy_toml(("base_gold", "base_gold = 0"))).base_gold,
        0
    );
}

#[test]
fn メニューのキーは_戦闘の操作のキーと重ならない() {
    let config = ControlConfig::load();
    let battle = [
        &config.shift_left,
        &config.shift_right,
        &config.soft_drop,
        &config.hard_drop,
        &config.rotate_ccw,
        &config.rotate_cw,
        &config.rotate_half,
        &config.hold,
    ];
    for menu in [&config.menu_up, &config.menu_down, &config.menu_confirm] {
        for keys in battle {
            assert!(
                menu.iter().all(|key| !keys.contains(key)),
                "{menu:?} と {keys:?} が重なる"
            );
        }
    }
}

#[test]
fn relic_config_は上限とロックダウンの係数を読む() {
    let config = RelicConfig::load();
    assert_eq!(config.lock_down_max, 6);
    assert_eq!(config.next_max, 6);
    assert_eq!(config.lock_time_ms, 500);
    assert_eq!(config.lock_resets_per_stack, 3);
}

#[test]
fn 重ねられる上限は_ロックダウンと_next_だけ設定で決まり_ほかは1() {
    let config = RelicConfig::load();
    assert_eq!(config.limit(RelicKind::LockDown), config.lock_down_max);
    assert_eq!(config.limit(RelicKind::Next), config.next_max);
    for kind in [
        RelicKind::Srs,
        RelicKind::Hold,
        RelicKind::SevenBag,
        RelicKind::Ghost,
        RelicKind::Color,
    ] {
        assert_eq!(config.limit(kind), 1, "{kind:?}");
    }
    assert_eq!(RelicKind::ALL.len(), 7);
}

#[test]
fn ロックダウンの式は_1つ目がやり直し0回で_2つ目から3回ずつ増える() {
    let config = RelicConfig::load();
    let ms = Duration::from_millis(500);
    assert_eq!(config.lock_down(0), LockDown::default());
    assert_eq!(config.lock_down(1), LockDown::new(1, ms));
    assert_eq!(config.lock_down(2), LockDown::new(4, ms));
    assert_eq!(config.lock_down(3), LockDown::new(7, ms));
    // 上限(6つ目)は、機会 16 回(やり直し 15 回)。
    assert_eq!(config.lock_down(6), LockDown::new(16, ms));
}

#[test]
fn relic_config_の係数を変えると_式にも上限にも反映される() {
    let config = RelicConfig::parse(
        "lock_down_max = 3\nnext_max = 2\nlock_time_ms = 800\nlock_resets_per_stack = 5",
    );
    assert_eq!(config.limit(RelicKind::LockDown), 3);
    assert_eq!(config.limit(RelicKind::Next), 2);
    assert_eq!(
        config.lock_down(3),
        LockDown::new(11, Duration::from_millis(800))
    );
}

#[test]
fn relic_config_は_next_の上限が待ち行列の長さと同じでも読める() {
    let text = format!(
        "lock_down_max = 1\nnext_max = {NEXT_LEN}\nlock_time_ms = 1\nlock_resets_per_stack = 0"
    );
    let config = RelicConfig::parse(&text);
    assert_eq!(
        config.lock_down(1),
        LockDown::new(1, Duration::from_millis(1))
    );
}

fn relic_text(max: u32, next: usize, time: u32, resets: u32) -> String {
    format!(
        "lock_down_max = {max}\nnext_max = {next}\nlock_time_ms = {time}\nlock_resets_per_stack = {resets}"
    )
}

#[test]
#[should_panic(expected = "lock_down_max")]
fn relic_config_はロックダウンの上限0を拒否する() {
    RelicConfig::parse(&relic_text(0, 6, 500, 3));
}

#[test]
#[should_panic(expected = "next_max は1以上")]
fn relic_config_は_next_の上限0を拒否する() {
    RelicConfig::parse(&relic_text(6, 0, 500, 3));
}

#[test]
#[should_panic(expected = "NEXT_LEN")]
fn relic_config_は_next_の上限が待ち行列より長いのを拒否する() {
    RelicConfig::parse(&relic_text(6, NEXT_LEN + 1, 500, 3));
}

#[test]
#[should_panic(expected = "lock_time_ms")]
fn relic_config_は猶予0を拒否する() {
    RelicConfig::parse(&relic_text(6, 6, 0, 3));
}

#[test]
#[should_panic(expected = "lock_time_ms")]
fn relic_config_は長すぎる猶予を拒否する() {
    RelicConfig::parse(&relic_text(6, 6, 60001, 3));
}

#[test]
#[should_panic(expected = "u32")]
fn relic_config_は回数の式があふれる値を拒否する() {
    RelicConfig::parse(&relic_text(6, 6, 500, u32::MAX));
}

#[test]
#[should_panic(expected = "relic.toml")]
fn relic_config_は知らない項目を拒否する() {
    RelicConfig::parse(&format!("{}\nunknown = 1", relic_text(6, 6, 500, 3)));
}
