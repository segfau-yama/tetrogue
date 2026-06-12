use crate::game::components::{Active, Board, Fix, Gravity, LockDown, Mino, Move, Player};
use bevy::prelude::*;
use std::time::Duration;

const GRAVITY_SECONDS: f32 = 1.0;

pub(crate) fn gravity_system(
    time: Res<Time>,
    mut gravity_query: Query<(&Player, &mut Gravity), With<Board>>,
    mut active_query: Query<
        (&Player, &mut Move, Option<&LockDown>),
        (With<Mino>, With<Active>, Without<Fix>),
    >,
) {
    for (player, mut gravity) in &mut gravity_query {
        let drops = gravity.timer.tick(time.delta()).times_finished_this_tick();
        let mut has_active_mino = false;

        for (owner, mut movement, lock_down) in &mut active_query {
            if owner != player {
                continue;
            }

            has_active_mino = true;

            if lock_down.is_some() {
                if gravity.hard_drop {
                    gravity.hard_drop = false;
                    gravity
                        .timer
                        .set_duration(Duration::from_secs_f32(GRAVITY_SECONDS));
                }
                continue;
            }

            if drops > 0 {
                movement.di += drops as i32;
            }
        }

        if !has_active_mino && gravity.hard_drop {
            gravity.hard_drop = false;
            gravity
                .timer
                .set_duration(Duration::from_secs_f32(GRAVITY_SECONDS));
        }
    }
}
