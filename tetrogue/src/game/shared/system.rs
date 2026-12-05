//! 複数のフォルダが使う system と命令。定義(レリックかカード)を持たせる `Grant` と、能力の印を `Player` に付け外しする `flag_system`。
use crate::game::shared::component::{Caption, Group, InstanceOf, Instances, Limit, Player, Price};
use bevy::ecs::relationship::RelationshipTarget;
use bevy::prelude::*;

/// 能力や制限の印 `T` を、戦闘の開始時(`EnterSet::Build`)に `Player` へ付け外しする。`Player` の子のレリックやカードに `T` があれば付け、なければ外す(ないのが古典ルール)。
/// 数える対象は `Player` の子だけ。定義(親を持たない)の `T` は数えない。印を持つフォルダが、自分の印の分を登録する。
pub fn flag_system<T: Component + Clone>(
    mut commands: Commands,
    player: Single<Entity, With<Player>>,
    sources: Query<(&ChildOf, &T)>,
) {
    let owned = sources
        .iter()
        .find(|(child_of, _)| child_of.parent() == *player);
    match owned {
        Some((_, flag)) => commands.entity(*player).insert(flag.clone()),
        None => commands.entity(*player).remove::<T>(),
    };
}

/// 定義(レリックかカード)を1つ持たせる命令。定義の Entity に対して使う(`commands.entity(定義).queue(Grant::new(player))`)。
/// 持っている数(`Instances`。ないなら 0)が上限(`Limit`)未満のときだけ、定義を複製して、`player` の子にする。複製しない部品は、定義だけのもの(`Limit`・`Price`・`Caption`・`Name`・`Group`・`Instances`)。
/// 効果の部品を列挙しないので、効果を足しても、この命令は変わらない(効果の部品は `Clone` を持つ)。
/// 続けて積んだ `Grant` は、前の `Grant` の結果(`Instances`)を見る。
pub struct Grant {
    player: Entity,
}

impl Grant {
    pub fn new(player: Entity) -> Self {
        Self { player }
    }
}

impl EntityCommand for Grant {
    type Out = ();

    fn apply(self, mut definition: EntityWorldMut) {
        let owned = definition
            .get::<Instances>()
            .map_or(0, |instances| instances.len());
        let Some(limit) = definition.get::<Limit>().copied() else {
            return;
        };
        if owned >= limit.get() as usize {
            return;
        }
        let id = definition.id();
        let instance = definition.clone_and_spawn_with_opt_out(|clone| {
            clone.deny::<(Limit, Price, Caption, Name, Group, Instances)>();
        });
        definition.world_scope(|world| {
            world
                .entity_mut(instance)
                .insert((InstanceOf::new(id), ChildOf(self.player)));
        });
    }
}
