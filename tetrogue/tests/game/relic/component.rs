use bevy::prelude::Entity;
use tetrogue::game::relic::component::Gained;

#[test]
fn 取ったレリックは定義の_entity_と取る前の数を持つ() {
    let definition = Entity::PLACEHOLDER;
    let gained = Gained::new(definition, 2);
    assert_eq!(gained.definition(), definition);
    assert_eq!(gained.before(), 2);
}
