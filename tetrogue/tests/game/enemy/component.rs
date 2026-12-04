use std::time::Duration;
use tetrogue::game::enemy::component::{AttackBar, EnemyStats, Health};
use tetrogue::game::shared::config::EnemyConfig;

fn stats(floor: u32, boss: bool) -> EnemyStats {
    EnemyStats::of(&EnemyConfig::load(), floor, boss)
}

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

#[test]
fn 能力値は階とボスで決まる() {
    // 1階: 基礎の値。
    assert_eq!(
        stats(1, false),
        EnemyStats {
            hp: 1000,
            interval: ms(14_000),
            lines: 1,
            delay: ms(6_000),
            gold: 20,
        }
    );
    // 2階: HP は 1000 + 200 + 10、間隔は 200 ミリ秒短い。
    let second = stats(2, false);
    assert_eq!(second.hp, 1210);
    assert_eq!(second.interval, ms(13_800));
    assert_eq!(second.lines, 1);
    // 4階: ライン数はまだ 1(5 階ごとに 1 増える)。
    let fourth = stats(4, false);
    assert_eq!(fourth.hp, 1690);
    assert_eq!(fourth.interval, ms(13_400));
    assert_eq!(fourth.lines, 1);
    // 6階: ライン数が 2 になる。
    let sixth = stats(6, false);
    assert_eq!(sixth.hp, 2250);
    assert_eq!(sixth.interval, ms(13_000));
    assert_eq!(sixth.lines, 2);
}

#[test]
fn ボスは能力値が高い() {
    // 10階のボス: HP は通常の3倍、間隔は7割、ライン数は 1 多く、せり上がりまでの時間は短い。
    let boss = stats(10, true);
    let normal = stats(10, false);
    assert_eq!(normal.hp, 3610);
    assert_eq!(boss.hp, 10_830);
    assert_eq!(normal.interval, ms(12_200));
    assert_eq!(boss.interval, ms(8_540));
    assert_eq!(normal.lines, 2);
    assert_eq!(boss.lines, 3);
    assert_eq!(boss.delay, ms(4_000));
    assert!(boss.delay < normal.delay);
}

#[test]
fn 階が上がるほど強くなる() {
    let all = (1..=300)
        .map(|floor| stats(floor, false))
        .collect::<Vec<_>>();
    assert!(all.windows(2).all(|pair| pair[0].hp < pair[1].hp));
    assert!(all.windows(2).all(|pair| pair[0].lines <= pair[1].lines));
    assert!(
        all.windows(2)
            .all(|pair| pair[0].interval >= pair[1].interval)
    );
    assert!(all.last().unwrap().lines > all[0].lines);
}

#[test]
fn 攻撃の間隔には下限がある() {
    assert_eq!(
        stats(1000, false).interval,
        ms(EnemyConfig::load().min_interval_ms)
    );
    // ボスも、下限より短くならない。
    assert_eq!(
        stats(1000, true).interval,
        ms(EnemyConfig::load().min_interval_ms)
    );
}

#[test]
fn 非常に高い階でもあふれない() {
    let big = stats(u32::MAX, true);
    assert!(big.hp > stats(1000, true).hp);
    assert!(big.lines > 1000);
    assert!(!big.interval.is_zero());
}

#[test]
fn 階が_0_でも1階と同じ() {
    assert_eq!(stats(0, false), stats(1, false));
}

#[test]
fn health_は満タンで始まり_0_で止まる() {
    let health = Health::new(100);
    assert_eq!((health.current(), health.max()), (100, 100));
    assert!(!health.is_dead());
    let hit = health.damage(30);
    assert_eq!(hit.current(), 70);
    assert_eq!(hit.max(), 100);
    assert!((hit.fraction() - 0.7).abs() < 1e-6);
    let dead = hit.damage(1000);
    assert_eq!(dead.current(), 0);
    assert!(dead.is_dead());
    // 元の値は変わらない。
    assert_eq!(health.current(), 100);
}

#[test]
#[should_panic(expected = "最大 HP")]
fn health_は最大値_0_を拒否する() {
    Health::new(0);
}

#[test]
#[should_panic(expected = "攻撃の間隔")]
fn attack_bar_は間隔_0_を拒否する() {
    AttackBar::new(Duration::ZERO, 1, ms(1000));
}

#[test]
#[should_panic(expected = "ライン数")]
fn attack_bar_はライン数_0_を拒否する() {
    AttackBar::new(ms(1000), 0, ms(1000));
}

#[test]
fn 攻撃バーは時間がたまると満ちて_1回出す() {
    let bar = AttackBar::new(ms(1000), 2, ms(5000));
    assert_eq!(bar.remaining(), ms(1000));
    assert_eq!(bar.fraction(), 0.0);
    let (bar, times) = bar.tick(ms(400));
    assert_eq!(times, 0);
    assert_eq!(bar.remaining(), ms(600));
    assert!((bar.fraction() - 0.4).abs() < 1e-6);
    let (bar, times) = bar.tick(ms(600));
    assert_eq!(times, 1);
    // 満ちたら空に戻る。
    assert_eq!(bar.remaining(), ms(1000));
    assert_eq!(bar.fraction(), 0.0);
}

#[test]
fn 攻撃バーは余りの時間を持ち越す() {
    let bar = AttackBar::new(ms(1000), 1, ms(5000));
    let (bar, times) = bar.tick(ms(1300));
    assert_eq!(times, 1);
    assert_eq!(bar.remaining(), ms(700));
    let (_, times) = bar.tick(ms(700));
    assert_eq!(times, 1);
}

#[test]
fn 攻撃バーは1回の更新で複数回満ちることがある() {
    let bar = AttackBar::new(ms(1000), 1, ms(5000));
    let (bar, times) = bar.tick(ms(2500));
    assert_eq!(times, 2);
    assert_eq!(bar.remaining(), ms(500));
}

#[test]
fn 攻撃バーは出すライン数と時間を持つ() {
    let bar = AttackBar::new(ms(1000), 3, ms(4000));
    assert_eq!(bar.lines(), 3);
    assert_eq!(bar.delay(), ms(4000));
    assert_eq!(bar.interval(), ms(1000));
}

#[test]
fn 倒したときのゴールドは階とボスで決まる() {
    assert_eq!(stats(1, false).gold, 20);
    assert_eq!(stats(9, false).gold, 60);
    // ボスの10階: (20 + 5 * 9) * 300%。
    assert_eq!(stats(10, true).gold, 195);
}

#[test]
fn ゴールドの計算はあふれない() {
    let config = EnemyConfig {
        base_gold: u64::MAX,
        ..EnemyConfig::load()
    };
    assert_eq!(EnemyStats::of(&config, 10, true).gold, u64::MAX);
}
