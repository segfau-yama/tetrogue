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
    let run = Run::default().won(300).won(200);
    assert_eq!(run.floor(), 3);
    assert_eq!(run.defeated_enemies(), 2);
    assert_eq!(run.total_score(), 500);
    assert_eq!(run.cause(), None);
}

#[test]
fn 負けると原因とスコアが残り_階は進まない() {
    let run = Run::default().won(300).lost(40, DefeatCause::TopOut);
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
                .fold(Run::default(), |run, _| run.won(0))
                .is_boss()
        })
        .collect::<Vec<_>>();
    assert_eq!(BOSS_EVERY, 10);
    assert_eq!(boss_floors, vec![10, 20, 30, 40]);
}

#[test]
fn ボスまでの階数() {
    let at = |floor: u32| (1..floor).fold(Run::default(), |run, _| run.won(0));
    assert_eq!(at(1).floors_to_boss(), 9);
    assert_eq!(at(9).floors_to_boss(), 1);
    // ボスの階では 0。
    assert_eq!(at(10).floors_to_boss(), 0);
    assert_eq!(at(11).floors_to_boss(), 9);
    assert_eq!(at(25).floors_to_boss(), 5);
}

#[test]
fn スコアの合計はあふれない() {
    let run = Run::default().won(u64::MAX).won(1);
    assert_eq!(run.total_score(), u64::MAX);
}
