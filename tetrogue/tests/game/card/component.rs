use bevy::prelude::Entity;
use tetrogue::game::card::component::Pick;

#[test]
fn 選択肢の項目は定義の_entity_を持つ() {
    let definition = Entity::PLACEHOLDER;
    assert_eq!(Pick::new(definition).definition(), definition);
}
