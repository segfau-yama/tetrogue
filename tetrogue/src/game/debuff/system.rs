use crate::game::run::component::Run;
use crate::game::shared::component::{
    ActiveDebuff, Caption, Debuff, InstanceOf, Instances, Player,
};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use rand::seq::IndexedRandom;

/// デバフの定義を絞るフィルタ(`Debuff` を持ち、`ActiveDebuff` を持たない)。
type DefinitionFilter = (With<Debuff>, Without<ActiveDebuff>);

/// デバフの定義を1つ発動させる命令。定義の Entity に対して使う(`commands.entity(定義).queue(ApplyDebuff)`)。
/// 対象が `Debuff` を持ち、`ActiveDebuff` を持たない(定義である)ときだけ、定義を複製して発動中のデバフを作る。
/// 複製しない部品は、定義だけのもの(`Caption`・`Name`・`Instances`)。複製先には `ActiveDebuff`・`InstanceOf`・`DespawnOnExit(AppState::Battle)` を付ける。
/// 効果の部品を列挙しないので、デバフを足しても、この命令は変わらない(効果の部品は `Clone` を持つ)。
pub struct ApplyDebuff;

impl EntityCommand for ApplyDebuff {
    type Out = ();

    fn apply(self, mut definition: EntityWorldMut) {
        if !definition.contains::<Debuff>() || definition.contains::<ActiveDebuff>() {
            return;
        }
        let id = definition.id();
        let instance = definition.clone_and_spawn_with_opt_out(|clone| {
            clone.deny::<(Caption, Name, Instances)>();
        });
        definition.world_scope(|world| {
            world.entity_mut(instance).insert((
                ActiveDebuff,
                InstanceOf::new(id),
                DespawnOnExit(AppState::Battle),
            ));
        });
    }
}

/// ボスの戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Build`)に、デバフの定義からランダムに1つ選んで発動させる(`ApplyDebuff`)。
/// 通常階(`!run.is_boss()`)や、すでに発動中のデバフがあるときは何もしない(`Build` を2回流しても重複しない)。
/// 定義は `Name` の昇順に並べてから選ぶ(登録の順に左右されない)。定義が0個のときは何もしない。
pub fn debuff_select_system(
    mut commands: Commands,
    run: Single<&Run, With<Player>>,
    active: Query<(), With<ActiveDebuff>>,
    definitions: Query<(Entity, &Name), DefinitionFilter>,
) {
    if !run.is_boss() || !active.is_empty() {
        return;
    }
    let mut candidates = definitions
        .iter()
        .map(|(entity, name)| (name.as_str(), entity))
        .collect::<Vec<_>>();
    candidates.sort();
    let Some(&(_, entity)) = candidates.choose(&mut rand::rng()) else {
        return;
    };
    commands.entity(entity).queue(ApplyDebuff);
}
