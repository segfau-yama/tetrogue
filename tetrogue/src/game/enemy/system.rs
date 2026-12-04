use crate::game::enemy::component::{AttackBar, Enemy};
use crate::game::shared::message::Attacked;
use bevy::prelude::*;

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
