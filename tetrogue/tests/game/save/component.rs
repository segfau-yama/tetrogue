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
    use tetrogue::game::save::component::Profile;

    #[test]
    fn 新しい保存データに永続のレリックはない() {
        assert!(Profile::default().relics().is_empty());
    }

    #[test]
    fn 永続のレリックは_保存名ごとの数を読み書きできる() {
        let profile: Profile =
            toml::from_str("[relics]\nsrs = 1\nlock_down = 3\nseven_bag = 1").expect("読める");
        assert_eq!(profile.relics().get("srs"), Some(&1));
        assert_eq!(profile.relics().get("lock_down"), Some(&3));
        assert_eq!(profile.relics().get("seven_bag"), Some(&1));
        assert_eq!(profile.relics().get("hold"), None);
        let written = toml::to_string(&profile).expect("書ける");
        let again: Profile = toml::from_str(&written).expect("読み直せる");
        assert_eq!(again, profile);
        assert!(written.contains("lock_down = 3"), "{written}");
    }

    #[test]
    fn 永続のレリックの項目がない保存データは_空で読める() {
        let profile: Profile = toml::from_str("gold = 7").expect("読める");
        assert!(profile.relics().is_empty());
    }

    #[test]
    fn 知らない名前のレリックを含む保存データも読め_書き出しても消えない() {
        let profile: Profile =
            toml::from_str("gold = 7\n[relics]\nunknown_relic = 2\nsrs = 1").expect("読める");
        assert_eq!(profile.gold(), 7);
        assert_eq!(profile.relics().get("unknown_relic"), Some(&2));
        let again: Profile =
            toml::from_str(&toml::to_string(&profile).expect("書ける")).expect("読み直せる");
        assert_eq!(again.relics().get("unknown_relic"), Some(&2));
        assert_eq!(again.relics().get("srs"), Some(&1));
    }

    #[test]
    fn 数でない値のレリックは読めない() {
        assert!(toml::from_str::<Profile>("[relics]\nsrs = \"many\"").is_err());
    }
}

#[test]
fn 持っていないレリックの数は_0() {
    assert_eq!(Profile::default().relic("srs"), 0);
}

#[test]
fn 買うと_ゴールドが減り_数が1つ増える() {
    let profile = Profile::default().earn(500).buy("next", 100, 6).unwrap();
    assert_eq!((profile.gold(), profile.relic("next")), (400, 1));
    let profile = profile.buy("next", 200, 6).unwrap();
    assert_eq!((profile.gold(), profile.relic("next")), (200, 2));
    // ほかのレリックの数は変わらない。ちょうどのゴールドでも買える。
    let profile = profile.buy("srs", 200, 1).unwrap();
    assert_eq!((profile.gold(), profile.relic("srs")), (0, 1));
    assert_eq!(profile.relic("next"), 2);
}

#[test]
fn ゴールドが足りないと_買えない() {
    assert_eq!(Profile::default().earn(99).buy("srs", 100, 1), None);
}

#[test]
fn 上限に達していると_買えない() {
    let profile = Profile::default().earn(1000).buy("srs", 100, 1).unwrap();
    assert_eq!(profile.clone().buy("srs", 100, 1), None);
    // 上限より多く持っていても(セーブの書き換えなど)、買えない。
    assert_eq!(profile.buy("srs", 100, 0), None);
}

#[test]
fn 買うと保存データに書かれ_読み戻せる() {
    let profile = Profile::default().earn(300).buy("hold", 200, 1).unwrap();
    let text = toml::to_string(&profile).unwrap();
    let loaded: Profile = toml::from_str(&text).unwrap();
    assert_eq!(loaded, profile);
    assert_eq!(loaded.relic("hold"), 1);
}
