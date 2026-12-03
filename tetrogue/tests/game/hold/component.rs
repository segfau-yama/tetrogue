use tetrogue::game::hold::component::HoldEnabled;

#[test]
fn ホールドの既定値はできない() {
    assert!(!HoldEnabled::default().enabled());
    assert!(HoldEnabled::new(true).enabled());
}
