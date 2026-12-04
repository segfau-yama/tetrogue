use std::time::Duration;
use tetrogue::game::battle::component::{AttackQueue, Bout, CountedScore, OffsetRate};

/// 1ラインを打ち消す点数(`battle.toml` の値と同じ。`config` のテストで確かめる)。
const POINTS_PER_LINE: u64 = 200;

fn rate() -> OffsetRate {
    OffsetRate::new(POINTS_PER_LINE)
}

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn lines_of(queue: &AttackQueue) -> Vec<u32> {
    queue
        .entries()
        .iter()
        .map(|incoming| incoming.lines())
        .collect()
}

#[test]
fn キューは空から始まる() {
    let queue = AttackQueue::default();
    assert!(queue.is_empty());
    assert_eq!(queue.total_lines(), 0);
    assert_eq!(queue.due_lines(), 0);
}

#[test]
fn 攻撃は末尾に積まれ_0_ラインは積まない() {
    let queue = AttackQueue::default()
        .push(2, ms(6000))
        .push(0, ms(6000))
        .push(3, ms(5000));
    assert_eq!(lines_of(&queue), vec![2, 3]);
    assert_eq!(queue.total_lines(), 5);
    assert_eq!(queue.entries()[0].remaining(), ms(6000));
    assert_eq!(queue.entries()[1].remaining(), ms(5000));
}

#[test]
fn 時間が進むと残り時間が減り_0_で止まる() {
    let queue = AttackQueue::default().push(2, ms(1000)).push(1, ms(3000));
    let ticked = queue.clone().tick(ms(1500));
    assert_eq!(ticked.entries()[0].remaining(), Duration::ZERO);
    assert!(ticked.entries()[0].is_due());
    assert_eq!(ticked.entries()[1].remaining(), ms(1500));
    assert_eq!(ticked.due_lines(), 2);
    assert_eq!(ticked.total_lines(), 3);
    // 元の値は変わらない。
    assert_eq!(queue.due_lines(), 0);
}

#[test]
fn 時間が来た攻撃だけを取り出す() {
    let queue = AttackQueue::default()
        .push(2, ms(1000))
        .push(1, ms(3000))
        .tick(ms(1000));
    let (rest, lines) = queue.take_due();
    assert_eq!(lines, 2);
    assert_eq!(lines_of(&rest), vec![1]);
    let (same, none) = rest.clone().take_due();
    assert_eq!(none, 0);
    assert_eq!(same, rest);
}

#[test]
fn 打ち消しは_ちょうどの点数でキューを空にし_ダメージは_0() {
    let queue = AttackQueue::default().push(3, ms(1000));
    let (rest, damage) = queue.offset(3 * POINTS_PER_LINE, rate());
    assert!(rest.is_empty());
    assert_eq!(damage, 0);
}

#[test]
fn 打ち消しの余りは_敵へのダメージになる() {
    let queue = AttackQueue::default().push(2, ms(1000));
    let (rest, damage) = queue.offset(2 * POINTS_PER_LINE + 130, rate());
    assert!(rest.is_empty());
    assert_eq!(damage, 130);
}

#[test]
fn キューが空なら_点数はすべてダメージになる() {
    let (rest, damage) = AttackQueue::default().offset(350, rate());
    assert!(rest.is_empty());
    assert_eq!(damage, 350);
    let (_, none) = AttackQueue::default().offset(0, rate());
    assert_eq!(none, 0);
}

#[test]
fn 打ち消しは先頭の攻撃から行い_残りの攻撃の残り時間は変わらない() {
    let queue = AttackQueue::default().push(2, ms(1000)).push(3, ms(2000));
    let (rest, damage) = queue.offset(3 * POINTS_PER_LINE, rate());
    assert_eq!(damage, 0);
    assert_eq!(lines_of(&rest), vec![2]);
    assert_eq!(rest.entries()[0].remaining(), ms(2000));
}

#[test]
fn 打ち消しは時間が来ていない攻撃も打ち消す() {
    let queue = AttackQueue::default().push(1, ms(0)).push(1, ms(9000));
    let (rest, damage) = queue.offset(2 * POINTS_PER_LINE, rate());
    assert!(rest.is_empty());
    assert_eq!(damage, 0);
}

#[test]
fn 一ライン未満の端数は持ち越して_次の打ち消しに足される() {
    let queue = AttackQueue::default().push(2, ms(1000));
    // 150 点では打ち消せない。端数を持ち越し、ダメージにもならない。
    let (queue, damage) = queue.offset(150, rate());
    assert_eq!(damage, 0);
    assert_eq!(lines_of(&queue), vec![2]);
    // 持ち越した 150 点に 60 点を足して 210 点。1 ライン打ち消して、10 点を持ち越す。
    let (queue, damage) = queue.offset(60, rate());
    assert_eq!(damage, 0);
    assert_eq!(lines_of(&queue), vec![1]);
    // 10 点に 190 点を足して 200 点。最後の 1 ラインを、ちょうど打ち消す。
    let (queue, damage) = queue.offset(190, rate());
    assert!(queue.is_empty());
    assert_eq!(damage, 0);
}

#[test]
fn 端数を持ったままキューが空になると_次の点数に足してダメージにする() {
    let queue = AttackQueue::default().push(1, ms(0));
    let (queue, damage) = queue.offset(50, rate());
    assert_eq!((damage, queue.total_lines()), (0, 1));
    // せり上がりで、キューが空になる。端数 50 点は残る。
    let (queue, lines) = queue.take_due();
    assert_eq!(lines, 1);
    let (_, damage) = queue.offset(10, rate());
    assert_eq!(damage, 60);
}

#[test]
fn 点数が_0_なら_何も変わらない() {
    let queue = AttackQueue::default().push(2, ms(1000));
    let (rest, damage) = queue.clone().offset(0, rate());
    assert_eq!(rest, queue);
    assert_eq!(damage, 0);
}

#[test]
fn counted_score_は値を持つ() {
    assert_eq!(CountedScore::default().score(), 0);
    assert_eq!(CountedScore::new(120).score(), 120);
}

#[test]
fn 打ち消しの基準は_offset_rate_の値で決まる() {
    let queue = AttackQueue::default().push(2, ms(1000));
    // 1ライン 50 点なら、100 点でちょうど打ち消せる。
    let (rest, damage) = queue.clone().offset(100, OffsetRate::new(50));
    assert!(rest.is_empty());
    assert_eq!(damage, 0);
    // 1ライン 1000 点なら、200 点では打ち消せない。
    let (rest, damage) = queue.offset(200, OffsetRate::new(1000));
    assert_eq!(rest.total_lines(), 2);
    assert_eq!(damage, 0);
}

#[test]
#[should_panic(expected = "1ラインの点数")]
fn offset_rate_は_0_を拒否する() {
    OffsetRate::new(0);
}

#[test]
fn 戦闘の記録は_時間を足し_最大の_ren_だけを残す() {
    let bout = Bout::default();
    assert_eq!((bout.elapsed(), bout.max_ren()), (Duration::ZERO, 0));
    let bout = bout.ticked(ms(300)).ticked(ms(200)).with_ren(3).with_ren(1);
    assert_eq!(bout.elapsed(), ms(500));
    assert_eq!(bout.max_ren(), 3);
}
