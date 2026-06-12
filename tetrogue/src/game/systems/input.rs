use crate::game::components::{
    Active, Board, Gravity, HoldRequest, LockDown, Mino, Move, Player, Rotate, RotateDirection,
};
use bevy::prelude::*;
use controller_plugin::Controller;
use std::time::Duration;

const GRAVITY_SECONDS: f32 = 1.0;
const SOFT_DROP_MULTIPLIER: f32 = 20.0;
const HARD_DROP_SECONDS: f32 = 0.001;

pub(crate) fn input_system(
    mut commands: Commands,
    mut app_exit: MessageWriter<AppExit>,
    controller: Res<Controller>,
    mut gravity_query: Query<(&Player, &mut Gravity), With<Board>>,
    mut active_query: Query<
        (Entity, &Player, &mut Move, &mut Rotate, Option<&LockDown>),
        (With<Mino>, With<Active>),
    >,
) {
    if controller.quit.input {
        app_exit.write(AppExit::Success);
        return;
    }

    for (entity, player, mut movement, mut rotate, lock_down) in &mut active_query {
        movement.di = 0;
        movement.dj = 0;
        rotate.0 = RotateDirection::None;

        let Some((_, mut gravity)) = gravity_query.iter_mut().find(|(owner, _)| *owner == player)
        else {
            continue;
        };

        if gravity.hard_drop {
            if lock_down.is_none() {
                continue;
            }
            gravity.hard_drop = false;
        }

        if lock_down.is_none() && controller.hard_drop.input {
            gravity.hard_drop = true;
            let gravity_duration = Duration::from_secs_f32(HARD_DROP_SECONDS);
            if gravity.timer.duration() != gravity_duration {
                gravity.timer.set_duration(gravity_duration);
            }
            continue;
        }

        let gravity_duration = if controller.soft_drop.input {
            Duration::from_secs_f32(GRAVITY_SECONDS / SOFT_DROP_MULTIPLIER)
        } else {
            Duration::from_secs_f32(GRAVITY_SECONDS)
        };

        if gravity.timer.duration() != gravity_duration {
            gravity.timer.set_duration(gravity_duration);
        }

        if controller.left.input {
            movement.dj = -1;
        } else if controller.right.input {
            movement.dj = 1;
        } else if controller.rotate_cw.input {
            rotate.0 = RotateDirection::Cw;
        } else if controller.rotate_ccw.input {
            rotate.0 = RotateDirection::Ccw;
        } else if controller.rotate_half.input {
            rotate.0 = RotateDirection::Half;
        } else if controller.hold.input {
            commands.entity(entity).insert(HoldRequest);
        }
    }
}
