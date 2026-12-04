use tetrogue::game::board::component::DefeatCause;
use tetrogue::game::run::component::{BOSS_EVERY, Run};

#[test]
fn 新しいランは1階から始まる() {
    let run = Run::default();
    assert_eq!(run.floor(), 1);
    assert_eq!(run.defeated_enemies(), 0);
    assert_eq!(run.total_score(), 0);
    assert_eq!(run.cause(), None);
}

#[test]
fn 勝つと階と倒した数とスコアが進む() {
    let run = Run::default().won(300, 0).won(200, 0);
    assert_eq!(run.floor(), 3);
    assert_eq!(run.defeated_enemies(), 2);
    assert_eq!(run.total_score(), 500);
    assert_eq!(run.cause(), None);
}

#[test]
fn 勝つとゴールドが数えられ_負けても残る() {
    let run = Run::default()
        .won(0, 10)
        .won(0, 12)
        .lost(0, DefeatCause::TopOut);
    assert_eq!(run.gold_earned(), 22);
    assert_eq!(Run::default().gold_earned(), 0);
    assert_eq!(
        Run::default().won(0, u64::MAX).won(0, 1).gold_earned(),
        u64::MAX
    );
}

#[test]
fn 負けると原因とスコアが残り_階は進まない() {
    let run = Run::default().won(300, 0).lost(40, DefeatCause::TopOut);
    assert_eq!(run.floor(), 2);
    assert_eq!(run.defeated_enemies(), 1);
    assert_eq!(run.total_score(), 340);
    assert_eq!(run.cause(), Some(DefeatCause::TopOut));
}

#[test]
fn ボスは10階ごと() {
    let boss_floors = (1..=40)
        .filter(|&floor| {
            (1..floor)
                .fold(Run::default(), |run, _| run.won(0, 0))
                .is_boss()
        })
        .collect::<Vec<_>>();
    assert_eq!(BOSS_EVERY, 10);
    assert_eq!(boss_floors, vec![10, 20, 30, 40]);
}

#[test]
fn ボスまでの階数() {
    let at = |floor: u32| (1..floor).fold(Run::default(), |run, _| run.won(0, 0));
    assert_eq!(at(1).floors_to_boss(), 9);
    assert_eq!(at(9).floors_to_boss(), 1);
    // ボスの階では 0。
    assert_eq!(at(10).floors_to_boss(), 0);
    assert_eq!(at(11).floors_to_boss(), 9);
    assert_eq!(at(25).floors_to_boss(), 5);
}

#[test]
fn スコアの合計はあふれない() {
    let run = Run::default().won(u64::MAX, 0).won(1, 0);
    assert_eq!(run.total_score(), u64::MAX);
}

mod relics {
    use tetrogue::game::run::component::Relics;
    use tetrogue::game::save::component::Profile;
    use tetrogue::game::shared::config::{RelicConfig, RelicKind};

    fn profile(relics: &str) -> Profile {
        toml::from_str(&format!("[relics]\n{relics}")).expect("読める")
    }

    #[test]
    fn 空の持ち物は何も持たず_すべてが候補になる() {
        let relics = Relics::default();
        assert!(RelicKind::ALL.iter().all(|&kind| relics.count(kind) == 0));
        assert_eq!(relics.candidates(&RelicConfig::load()), RelicKind::ALL);
    }

    #[test]
    fn 増やすと数が増える() {
        let relics = Relics::default()
            .add(RelicKind::Next)
            .add(RelicKind::Next)
            .add(RelicKind::Srs);
        assert_eq!(relics.count(RelicKind::Next), 2);
        assert_eq!(relics.count(RelicKind::Srs), 1);
        assert_eq!(relics.count(RelicKind::Hold), 0);
    }

    #[test]
    fn 重ねられないものは_持っていれば候補に出ない() {
        let config = RelicConfig::load();
        let relics = Relics::default().add(RelicKind::Srs).add(RelicKind::Color);
        let candidates = relics.candidates(&config);
        assert!(!candidates.contains(&RelicKind::Srs));
        assert!(!candidates.contains(&RelicKind::Color));
        assert_eq!(candidates.len(), 5);
    }

    #[test]
    fn 重ねられるものは_上限までは候補に出て_上限に達すると出ない() {
        let config = RelicConfig::load();
        let stacked = |kind, count| (0..count).fold(Relics::default(), |r, _| r.add(kind));
        let lock_down = stacked(RelicKind::LockDown, config.lock_down_max - 1);
        assert!(lock_down.candidates(&config).contains(&RelicKind::LockDown));
        let lock_down = lock_down.add(RelicKind::LockDown);
        assert!(!lock_down.candidates(&config).contains(&RelicKind::LockDown));
        let next = stacked(RelicKind::Next, config.next_max);
        assert!(!next.candidates(&config).contains(&RelicKind::Next));
    }

    #[test]
    fn すべてが上限なら_候補は空() {
        let config = RelicConfig::load();
        let full = RelicKind::ALL
            .into_iter()
            .fold(Relics::default(), |r, kind| {
                (0..config.limit(kind)).fold(r, |r, _| r.add(kind))
            });
        assert!(full.candidates(&config).is_empty());
    }

    #[test]
    fn 永続のレリックから作ると_ラン中の持ち物の初期値になり_永続を持つものは候補に出ない() {
        let config = RelicConfig::load();
        let relics = Relics::permanent(&profile("srs = 1\nlock_down = 2"), &config);
        assert_eq!(relics.count(RelicKind::Srs), 1);
        assert_eq!(relics.count(RelicKind::LockDown), 2);
        let candidates = relics.candidates(&config);
        assert!(!candidates.contains(&RelicKind::Srs));
        // 重ねられるものは、永続とラン中の合計が上限まで。
        assert!(candidates.contains(&RelicKind::LockDown));
        let relics = (0..4).fold(relics, |r, _| r.add(RelicKind::LockDown));
        assert_eq!(relics.count(RelicKind::LockDown), 6);
        assert!(!relics.candidates(&config).contains(&RelicKind::LockDown));
    }

    #[test]
    fn 永続の数が上限を超えていれば_上限で切る() {
        let config = RelicConfig::load();
        let relics = Relics::permanent(&profile("srs = 3\nnext = 99\nlock_down = 7"), &config);
        assert_eq!(relics.count(RelicKind::Srs), 1);
        assert_eq!(relics.count(RelicKind::Next), config.next_max);
        assert_eq!(relics.count(RelicKind::LockDown), config.lock_down_max);
    }

    #[test]
    fn 永続のレリックがなければ空() {
        let relics = Relics::permanent(&Profile::default(), &RelicConfig::load());
        assert_eq!(relics, Relics::default());
    }
}
