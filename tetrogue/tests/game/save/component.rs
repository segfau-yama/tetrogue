use tetrogue::game::save::component::{Profile, VERSION};

#[test]
fn 新しい保存データは空() {
    let profile = Profile::default();
    assert_eq!(profile.gold(), 0);
    assert_eq!(profile.best_floor(), 0);
    assert_eq!(profile.version(), VERSION);
}

#[test]
fn ゴールドは足される_あふれたら最大で止まる() {
    assert_eq!(Profile::default().earn(10).earn(5).gold(), 15);
    assert_eq!(Profile::default().earn(u64::MAX).earn(1).gold(), u64::MAX);
}

#[test]
fn 到達した階は最高の値だけが残る() {
    let profile = Profile::default().reach(5).reach(3).reach(8).reach(8);
    assert_eq!(profile.best_floor(), 8);
}

#[test]
fn 項目が足りない保存データは_足りない項目を既定値で補って読める() {
    let profile: Profile = toml::from_str("gold = 7").expect("読める");
    assert_eq!(profile.gold(), 7);
    assert_eq!(profile.best_floor(), 0);
    assert_eq!(profile.version(), VERSION);
}

#[test]
fn 知らない項目があっても読める() {
    let profile: Profile = toml::from_str("gold = 7\nrelics = [1]").expect("読める");
    assert_eq!(profile.gold(), 7);
}
