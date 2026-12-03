use std::time::Duration;
use tetrogue::adapter_bevy::core::config::HandlingConfig;

#[test]
fn handling_toml_can_be_loaded() {
    let config = HandlingConfig::load();
    assert_eq!(
        (config.das_ms, config.arr_ms, config.dcd_ms, config.sdf),
        (150, 30, 0, 20.0)
    );
}

#[test]
fn handling_converts_to_duration() {
    let config = HandlingConfig::load();
    assert_eq!(config.das(), Duration::from_millis(150));
    assert_eq!(config.arr(), Duration::from_millis(30));
    assert_eq!(config.dcd(), Duration::ZERO);
}
