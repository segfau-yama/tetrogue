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
    let profile: Profile = toml::from_str("gold = 7\nunknown = [1]").expect("読める");
    assert_eq!(profile.gold(), 7);
}

mod relics {
    use std::collections::BTreeMap;
    use tetrogue::game::save::component::Profile;
    use tetrogue::game::shared::config::RelicKind;

    #[test]
    fn 新しい保存データに永続のレリックはない() {
        let profile = Profile::default();
        assert!(
            RelicKind::ALL
                .iter()
                .all(|&kind| profile.relic_count(kind) == 0)
        );
    }

    #[test]
    fn 永続のレリックは_種類ごとの数を_snake_case_の名前で読み書きできる() {
        let profile: Profile =
            toml::from_str("[relics]\nsrs = 1\nlock_down = 3\nseven_bag = 1").expect("読める");
        assert_eq!(profile.relic_count(RelicKind::Srs), 1);
        assert_eq!(profile.relic_count(RelicKind::LockDown), 3);
        assert_eq!(profile.relic_count(RelicKind::SevenBag), 1);
        assert_eq!(profile.relic_count(RelicKind::Hold), 0);
        let written = toml::to_string(&profile).expect("書ける");
        let again: Profile = toml::from_str(&written).expect("読み直せる");
        assert_eq!(again, profile);
        assert!(written.contains("lock_down = 3"), "{written}");
    }

    #[test]
    fn すべての種類が保存名で往復できる() {
        let all = RelicKind::ALL
            .into_iter()
            .map(|kind| (kind, 1))
            .collect::<BTreeMap<_, u32>>();
        let text = format!("[relics]\n{}", toml::to_string(&all).expect("書ける"));
        let profile: Profile = toml::from_str(&text).expect("読める");
        assert!(
            RelicKind::ALL
                .iter()
                .all(|&kind| profile.relic_count(kind) == 1)
        );
    }

    #[test]
    fn 永続のレリックの項目がない保存データは_空で読める() {
        let profile: Profile = toml::from_str("gold = 7").expect("読める");
        assert!(
            RelicKind::ALL
                .iter()
                .all(|&kind| profile.relic_count(kind) == 0)
        );
    }

    #[test]
    fn 知らない種類のレリックを含む保存データは読めない() {
        assert!(toml::from_str::<Profile>("[relics]\nunknown_relic = 1").is_err());
    }
}
