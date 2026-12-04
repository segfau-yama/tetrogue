use crate::game::board::component::{Defeated, Field};
use crate::game::enemy::component::{AttackBar, Enemy};
use crate::game::shared::message::Attacked;
use bevy::prelude::*;

/// 攻撃バーの時間を進め、満ちるたびに `Attacked` を出す。ミスで止まっている間(`Defeated`)は、バーも進めない。
pub fn attack_system(
    time: Res<Time>,
    _field: Single<(), (With<Field>, Without<Defeated>)>,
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
