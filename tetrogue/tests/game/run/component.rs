use tetrogue::game::board::component::DefeatCause;
use tetrogue::game::run::component::{BOSS_EVERY, Life, Run, START_LIFE};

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
    // 直前の勝ちのゴールドは、負けても残る。
    assert_eq!(run.last_gold(), 12);
    assert_eq!(Run::default().last_gold(), 0);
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

#[test]
fn ライフは_ミスで1減り_0より下がらない() {
    let life = Life::new(START_LIFE);
    assert_eq!(life.get(), 3);
    assert_eq!(life.missed().get(), 2);
    assert_eq!(Life::new(0).missed().get(), 0);
}

#[test]
fn 戦闘の記録は_時間を足し_最大の_ren_だけを残す() {
    use std::time::Duration;
    let run = Run::default()
        .record(Duration::from_secs(30), 2)
        .won(0, 0)
        .record(Duration::from_secs(45), 1)
        .lost(0, DefeatCause::TopOut);
    assert_eq!(run.play_time(), Duration::from_secs(75));
    assert_eq!(run.max_ren(), 2);
    assert_eq!(Run::default().play_time(), Duration::ZERO);
    assert_eq!(Run::default().max_ren(), 0);
}
