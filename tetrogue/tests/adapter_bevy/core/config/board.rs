use tetrogue::adapter_bevy::core::config::BoardConfig;

#[test]
fn board_toml_can_be_loaded() {
    let config = BoardConfig::load();
    assert_eq!(
        (config.width, config.visible_rows, config.hidden_rows),
        (10, 20, 20)
    );
    assert_eq!(config.next_visible_count, 5);
}
