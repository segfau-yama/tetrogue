use crate::game::enemy::component::{AttackBar, Bounty, Enemy, EnemyStats, Health};
use crate::game::run::component::Run;
use crate::game::shared::component::Player;
use crate::game::shared::config::EnemyConfig;
use crate::game::shared::message::Attacked;
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;

/// 戦闘の開始時(`OnEnter(Battle)`)に、いまの階の敵の Entity を作る。能力値は `EnemyStats::of` で決める。戦闘が終わると消える。
pub fn enemy_spawn_system(
    mut commands: Commands,
    run: Single<&Run, With<Player>>,
    config: Res<EnemyConfig>,
) {
    let stats = EnemyStats::of(&config, run.floor(), run.is_boss());
    commands.spawn((
        Enemy::new(run.floor(), run.is_boss()),
        Health::new(stats.hp),
        AttackBar::new(stats.interval, stats.lines, stats.delay),
        Bounty::new(stats.gold),
        DespawnOnExit(AppState::Battle),
    ));
}

/// 攻撃バーの時間を進め、満ちるたびに `Attacked` を出す。
pub fn attack_system(
    time: Res<Time>,
    mut bar: Single<&mut AttackBar, With<Enemy>>,
    mut attacked: MessageWriter<Attacked>,
) {
    let (next, times) = bar.tick(time.delta());
    for _ in 0..times {
        attacked.write(Attacked {
            lines: bar.lines(),
            delay: bar.delay(),
        });
    }
    bar.set_if_neq(next);
}
