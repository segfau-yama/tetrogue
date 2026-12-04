use crate::fixtures::{
    all_but, battle_app, battle_app_with, battle_app_with_relics, block_spawn, count, enemy_of,
    frame, go, grounded_t, kill_enemy, locked, moving, next_count, offer_of, player,
    profile_with_relics, put, relics_of, run_of, set_offer, state_of, tap, title_app, win,
    win_and_skip, win_and_take,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::board::component::Colored;
use tetrogue::game::core::models::mino::{Mino, MinoKind, MinoState};
use tetrogue::game::core::models::score_board::{ScoreBoard, ScoreTable};
use tetrogue::game::hold::component::{Hold, HoldPanel};
use tetrogue::game::mino::component::{Ghost, LockDownRule, Srs};
use tetrogue::game::next::component::{NextCount, NextPanel, SevenBag};
use tetrogue::game::relic::component::{Offer, RewardItem, RewardMenu};
use tetrogue::game::relic::system::relic_apply_system;
use tetrogue::game::run::component::Relics;
use tetrogue::game::shared::component::{BoardSize, Player};
use tetrogue::game::shared::config::{RelicConfig, RelicKind};
use tetrogue::game::shared::schedule::AppState;

/// レリックが持ち主のルールの値。能力の印は、あるかどうか。`default()` は古典ルール(印なし、ロックダウンなし、Next 表示なし)。
#[derive(Debug, Default, PartialEq)]
struct Rules {
    srs: bool,
    seven_bag: bool,
    hold: bool,
    ghost: bool,
    colored: bool,
    lock_down: LockDownRule,
    next: NextCount,
}

fn rules(app: &mut App) -> Rules {
    let world = app.world_mut();
    let (srs, seven_bag, hold, ghost, colored, lock_down, next) = world
        .query_filtered::<(
            Has<Srs>,
            Has<SevenBag>,
            Has<Hold>,
            Has<Ghost>,
            Has<Colored>,
            &LockDownRule,
            &NextCount,
        ), With<Player>>()
        .single(world)
        .unwrap();
    Rules {
        srs,
        seven_bag,
        hold,
        ghost,
        colored,
        lock_down: *lock_down,
        next: *next,
    }
}

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

#[test]
fn レリックがなければ_ルールの値は古典ルール() {
    // `battle_app` は、タイトルから戦闘に入り、`Relics` が空のまま `relic_apply_system` が動いた結果。
    let mut app = battle_app(1);
    assert_eq!(relics_of(&app), Relics::default());
    assert_eq!(rules(&mut app), Rules::default());
    assert_eq!(
        Rules::default().lock_down,
        LockDownRule::new(0, Duration::ZERO)
    );
}

#[test]
fn レリックごとに_持ち主のルールの値が作られ_持たなければ古典ルール() {
    let check = |relics: &[(RelicKind, u32)], expected: Rules| {
        let mut app = battle_app_with_relics(relics);
        assert_eq!(rules(&mut app), expected, "{relics:?}");
    };
    check(
        &[(RelicKind::Srs, 1)],
        Rules {
            srs: true,
            ..Rules::default()
        },
    );
    check(
        &[(RelicKind::SevenBag, 1)],
        Rules {
            seven_bag: true,
            ..Rules::default()
        },
    );
    check(
        &[(RelicKind::Hold, 1)],
        Rules {
            hold: true,
            ..Rules::default()
        },
    );
    check(
        &[(RelicKind::Ghost, 1)],
        Rules {
            ghost: true,
            ..Rules::default()
        },
    );
    check(
        &[(RelicKind::Color, 1)],
        Rules {
            colored: true,
            ..Rules::default()
        },
    );
    check(
        &[(RelicKind::LockDown, 1)],
        Rules {
            lock_down: LockDownRule::new(1, ms(500)),
            ..Rules::default()
        },
    );
    check(
        &[(RelicKind::Next, 3)],
        Rules {
            next: NextCount::new(3),
            ..Rules::default()
        },
    );
}

#[test]
fn 戦闘の開始を2回流しても_同じ結果になり_レリックを失えば印は外れる() {
    let all = [
        (RelicKind::Srs, 1),
        (RelicKind::SevenBag, 1),
        (RelicKind::Hold, 1),
        (RelicKind::Ghost, 1),
        (RelicKind::Color, 1),
        (RelicKind::LockDown, 2),
        (RelicKind::Next, 2),
    ];
    let mut app = battle_app_with_relics(&all);
    let first = rules(&mut app);
    assert_eq!(
        first,
        Rules {
            srs: true,
            seven_bag: true,
            hold: true,
            ghost: true,
            colored: true,
            lock_down: LockDownRule::new(4, ms(500)),
            next: NextCount::new(2),
        }
    );
    // `Build` をもう1回流す。
    app.world_mut()
        .run_system_cached(relic_apply_system)
        .unwrap();
    assert_eq!(rules(&mut app), first);
    // レリックを失ったあとに流すと、印は外れ、値は基準に戻る。
    *app.world_mut().resource_mut::<Relics>() = Relics::default();
    app.world_mut()
        .run_system_cached(relic_apply_system)
        .unwrap();
    assert_eq!(rules(&mut app), Rules::default());
}

#[test]
fn ロックダウンは重ねるごとに_機会が_4_7_と増え_6つで16になる() {
    for (stacks, count) in [(1, 1), (2, 4), (3, 7), (6, 16)] {
        let mut app = battle_app_with_relics(&[(RelicKind::LockDown, stacks)]);
        assert_eq!(
            rules(&mut app).lock_down,
            LockDownRule::new(count, ms(500)),
            "{stacks}"
        );
        let (count, time) = RelicConfig::load().lock_down(stacks);
        assert_eq!(rules(&mut app).lock_down, LockDownRule::new(count, time));
    }
}

#[test]
fn 出たミノにも_ロックダウンの値が効く() {
    let mut app = battle_app_with_relics(&[(RelicKind::LockDown, 2)]);
    assert_eq!(
        moving(&mut app).state(),
        MinoState::Move {
            count: 4,
            timer: ms(500),
            lock_time: ms(500),
            last_rotation: None,
            lowest: 19,
            count_max: 4,
        }
    );
}

#[test]
fn 点数表と盤面の大きさは_レリックでは変わらない() {
    let table = ScoreTable::new(
        [0, 200, 400, 600, 900],
        [400, 800, 1200, 1600],
        [800, 1200, 1800, 2000],
        3200,
        80,
        200,
    );
    let all = all_but(RelicKind::Srs, 1);
    let mut app = battle_app_with(&all, |player| {
        player.insert(table);
    });
    let world = app.world_mut();
    let size = *world.query::<&BoardSize>().single(world).unwrap();
    let score = *world.query::<&ScoreBoard>().single(world).unwrap();
    assert_eq!(
        (size.width(), size.visible_rows(), size.hidden_rows()),
        (10, 20, 20)
    );
    assert_eq!(score.table(), table);
}

#[test]
fn 永続のレリックは_ランの最初の戦闘から効く() {
    let permanent = [
        (RelicKind::Srs, 1),
        (RelicKind::LockDown, 2),
        (RelicKind::Hold, 1),
        (RelicKind::Next, 2),
        (RelicKind::SevenBag, 1),
        (RelicKind::Ghost, 1),
        (RelicKind::Color, 1),
    ];
    let mut app = title_app();
    app.insert_resource(profile_with_relics(&permanent));
    go(&mut app, AppState::Battle);
    assert_eq!(
        rules(&mut app),
        Rules {
            srs: true,
            seven_bag: true,
            hold: true,
            ghost: true,
            colored: true,
            lock_down: LockDownRule::new(4, ms(500)),
            next: NextCount::new(2),
        }
    );
    // 最初に出るミノのロックダウン、HOLD と NEXT の枠、待ち行列。
    assert!(matches!(
        moving(&mut app).state(),
        MinoState::Move { count: 4, .. }
    ));
    assert_eq!(count::<HoldPanel>(&mut app), 1);
    assert_eq!(count::<NextPanel>(&mut app), 1);
    assert_eq!(
        next_count(&mut app),
        tetrogue::game::core::services::spawn::NEXT_LEN - 1
    );
    // 持ち物は、永続のレリックと同じ。
    let relics = relics_of(&app);
    assert!(permanent.iter().all(|&(kind, n)| relics.count(kind) == n));
}

#[test]
fn 永続のレリックを持っていれば_獲得画面の候補に出ない() {
    let mut app = title_app();
    app.insert_resource(profile_with_relics(&all_but(RelicKind::Hold, 0)));
    go(&mut app, AppState::Battle);
    win(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Reward);
    assert_eq!(offer_of(&mut app), RelicKind::Hold);
}

#[test]
fn 取れるレリックが1つだけなら_その1つが提示される() {
    let mut app = battle_app_with_relics(&all_but(RelicKind::Color, 0));
    win(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Reward);
    assert_eq!(count::<Offer>(&mut app), 1);
    assert_eq!(offer_of(&mut app), RelicKind::Color);
}

#[test]
fn 提示されるのは_取れるレリックのどれか() {
    for _ in 0..20 {
        let mut app = battle_app_with_relics(&[(RelicKind::Srs, 1), (RelicKind::Hold, 1)]);
        win(&mut app, 100);
        let offer = offer_of(&mut app);
        assert!(
            offer != RelicKind::Srs && offer != RelicKind::Hold,
            "{offer:?}"
        );
    }
}

#[test]
fn 取るを決めると_持ち物に増えて_次の階で効く() {
    for kind in RelicKind::ALL {
        let mut app = battle_app(1);
        win(&mut app, 100);
        assert_eq!(state_of(&app), AppState::Reward);
        set_offer(&mut app, kind);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle, "{kind:?}");
        assert_eq!(relics_of(&app).count(kind), 1, "{kind:?}");
        // 次の階の戦闘の開始時に、持ち物からルールの値が作られる。
        let config = RelicConfig::load();
        let mut expected = Rules::default();
        match kind {
            RelicKind::Srs => expected.srs = true,
            RelicKind::LockDown => {
                let (count, time) = config.lock_down(1);
                expected.lock_down = LockDownRule::new(count, time);
            }
            RelicKind::Hold => expected.hold = true,
            RelicKind::Next => expected.next = NextCount::new(1),
            RelicKind::SevenBag => expected.seven_bag = true,
            RelicKind::Ghost => expected.ghost = true,
            RelicKind::Color => expected.colored = true,
        }
        assert_eq!(rules(&mut app), expected, "{kind:?}");
    }
}

#[test]
fn 取るを2回続けると_重ねられるレリックは数が増える() {
    let mut app = battle_app(1);
    for _ in 0..2 {
        win(&mut app, 100);
        set_offer(&mut app, RelicKind::Next);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
    }
    assert_eq!(relics_of(&app).count(RelicKind::Next), 2);
    assert_eq!(rules(&mut app).next, NextCount::new(2));
}

#[test]
fn 取らないを決めると_持ち物もルールも変わらない() {
    let mut app = battle_app(1);
    win(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Reward);
    frame(
        &mut app,
        16,
        &[KeyCode::ArrowDown, KeyCode::Enter],
        &[KeyCode::ArrowDown, KeyCode::Enter],
    );
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(relics_of(&app), Relics::default());
    assert_eq!(rules(&mut app), Rules::default());
}

#[test]
fn 獲得画面で選ぶ項目は_上下のキーで変わり_戦闘の操作のキーでは変わらない() {
    let mut app = battle_app(1);
    win(&mut app, 100);
    let selected = |app: &mut App| {
        let world = app.world_mut();
        world
            .query::<&RewardMenu>()
            .single(world)
            .unwrap()
            .selected()
    };
    use tetrogue::game::relic::component::Decision;
    assert_eq!(selected(&mut app), Decision::Take);
    // 戦闘で連打するキー(ソフトドロップ、ハードドロップ)では動かない。
    tap(&mut app, KeyCode::KeyS);
    tap(&mut app, KeyCode::KeyW);
    tap(&mut app, KeyCode::Space);
    assert_eq!(selected(&mut app), Decision::Take);
    assert_eq!(state_of(&app), AppState::Reward);
    tap(&mut app, KeyCode::ArrowDown);
    assert_eq!(selected(&mut app), Decision::Skip);
    tap(&mut app, KeyCode::ArrowUp);
    assert_eq!(selected(&mut app), Decision::Take);
    tap(&mut app, KeyCode::ArrowUp);
    assert_eq!(selected(&mut app), Decision::Skip);
}

#[test]
fn 獲得画面をまたいでも_プレイヤーの_entity_は同じ() {
    let mut app = battle_app(1);
    let before = player(&mut app);
    win(&mut app, 100);
    assert_eq!(
        count::<tetrogue::game::shared::component::Player>(&mut app),
        1
    );
    assert_eq!(player(&mut app), before);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(player(&mut app), before);
}

#[test]
fn 獲得画面を出ると_画面の_entity_が消える() {
    let mut app = battle_app(1);
    win(&mut app, 100);
    assert_eq!(count::<Offer>(&mut app), 1);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(count::<Offer>(&mut app), 0);
    assert_eq!(count::<RewardMenu>(&mut app), 0);
}

#[test]
fn 取れるレリックがなければ_獲得画面の_entity_は作られず_次の階に進む() {
    let full = RelicKind::ALL
        .into_iter()
        .map(|kind| (kind, RelicConfig::load().limit(kind)))
        .collect::<Vec<_>>();
    let mut app = battle_app_with_relics(&full);
    kill_enemy(&mut app, 100);
    // 判定の更新(1回目): 階は進むが、戦闘はまだ前の階のまま。
    frame(&mut app, 16, &[], &[]);
    assert!(matches!(
        app.world().resource::<NextState<AppState>>(),
        NextState::Pending(AppState::Reward)
    ));
    assert_eq!(run_of(&mut app).floor(), 2);
    assert_eq!(enemy_of(&mut app).floor(), 1);
    // 遷移の更新(2回目): 獲得画面に入るが、候補がないので、画面の Entity は作らずに、戦闘へ進む予約をする。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Reward);
    assert_eq!(count::<Offer>(&mut app), 0);
    assert_eq!(count::<RewardMenu>(&mut app), 0);
    assert_eq!(count::<RewardItem>(&mut app), 0);
    // 遷移の更新(3回目): 次の階の戦闘が始まる。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(run_of(&mut app).floor(), 2);
    assert_eq!(enemy_of(&mut app).floor(), 2);
    assert_eq!(count::<Offer>(&mut app), 0);
}

#[test]
fn 獲得画面に入ったとき候補が空なら_画面を作らず戦闘へ進む() {
    let full = RelicKind::ALL
        .into_iter()
        .map(|kind| (kind, RelicConfig::load().limit(kind)))
        .collect::<Vec<_>>();
    let mut app = battle_app_with_relics(&full);
    go(&mut app, AppState::Reward);
    assert_eq!(count::<Offer>(&mut app), 0);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
}

#[test]
fn ランが終わると_ラン中のレリックは消え_次のランは永続のレリックだけで始まる() {
    let mut app = title_app();
    app.insert_resource(profile_with_relics(&[
        (RelicKind::Srs, 1),
        (RelicKind::Next, 1),
    ]));
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    // ラン中に、永続でないレリックを取る。
    win(&mut app, 100);
    set_offer(&mut app, RelicKind::Color);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(relics_of(&app).count(RelicKind::Color), 1);
    assert!(rules(&mut app).colored);
    // 負けてタイトルへ戻り、新しいランを始める。
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::RunEnd);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    let relics = relics_of(&app);
    assert_eq!(relics.count(RelicKind::Color), 0);
    assert_eq!(relics.count(RelicKind::Srs), 1);
    assert_eq!(relics.count(RelicKind::Next), 1);
    let rules = rules(&mut app);
    assert!(rules.srs);
    assert!(!rules.colored);
    assert_eq!(rules.next, NextCount::new(1));
}

#[test]
fn 取らずに進み続けても_次の階の戦闘は毎回始まる() {
    let mut app = battle_app(1);
    for floor in 2..=4 {
        win_and_skip(&mut app, 100);
        assert_eq!(state_of(&app), AppState::Battle);
        assert_eq!(
            count::<tetrogue::game::shared::component::Player>(&mut app),
            1
        );
        assert_eq!(run_of(&mut app).floor(), floor);
    }
}

#[test]
fn 取るを決めると_持ち物がちょうど1つ増え_次の階の戦闘に入る() {
    let mut app = battle_app(1);
    win_and_take(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Battle);
    let relics = relics_of(&app);
    assert_eq!(
        RelicKind::ALL
            .iter()
            .map(|&kind| relics.count(kind))
            .sum::<u32>(),
        1
    );
}

#[test]
fn ロックダウンのレリック1つ_やり直し0回では_接地中に動かすとすぐ固定される() {
    let mut app = battle_app_with_relics(&[(RelicKind::LockDown, 1)]);
    let state = moving(&mut app).state();
    assert!(matches!(state, MinoState::Move { count: 1, .. }));
    let grounded = grounded_t();
    put(
        &mut app,
        Mino::new(MinoKind::T, grounded.index(), grounded.direction(), state),
    );
    // 入力なし: 接地しただけでは固定されない(古典ルールなら、ここで固定される)。
    frame(&mut app, 16, &[], &[]);
    assert!(locked(&mut app).is_empty());
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    assert_eq!(locked(&mut app).len(), 1);
}
