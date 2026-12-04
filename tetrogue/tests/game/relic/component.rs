use bevy::prelude::Entity;
use tetrogue::game::relic::component::Offer;

#[test]
fn 提示は定義の_entity_を持つ() {
    let definition = Entity::PLACEHOLDER;
    assert_eq!(Offer::new(definition).definition(), definition);
}
