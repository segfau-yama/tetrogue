use crate::fixtures::{
    LIMITS, TempDir, all_but, battle_app, battle_app_with, battle_app_with_relics, block_spawn,
    count, definition, drop_relics, enemy_of, frame, go, grant_all, grounded_t, kill_enemy, locked,
    moving, next_count, offer_of, player, profile_with_relics, put, relics_of, run_end_to_title,
    run_of, set_cards, set_offer, state_of, tap, title_app, title_app_with, win, win_and_skip,
    win_and_take,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::collections::BTreeSet;
use std::time::Duration;
use tetrogue::game::board::component::Colored;
use tetrogue::game::core::models::mino::{Mino, MinoKind, MinoState};
use tetrogue::game::core::models::score_board::{ScoreBoard, ScoreTable};
use tetrogue::game::hold::component::{Hold, HoldPanel};
use tetrogue::game::mino::component::{Ghost, LockDownRule, Srs};
use tetrogue::game::next::component::{NextCount, NextPanel, SevenBag};
use tetrogue::game::relic::component::{Offer, Skip, Take};
use tetrogue::game::save::component::Profile;
use tetrogue::game::save::store::SaveStore;
use tetrogue::game::shared::component::{BoardSize, InstanceOf, Limit, Player, Relic};
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::{Menu, MenuItem};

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

/// 持っているレリックの一覧(保存名、数)。
fn owned(app: &mut App) -> Vec<(String, u32)> {
    relics_of(app).into_iter().collect()
}

#[test]
fn レリックがなければ_ルールの値は古典ルール() {
    // `battle_app` は、タイトルから戦闘に入り、レリックを持たないまま、`Build` が動いた結果。
    let mut app = battle_app(1);
    assert!(relics_of(&mut app).is_empty());
    assert_eq!(rules(&mut app), Rules::default());
    assert_eq!(Rules::default().lock_down, LockDownRule::new(1, ms(500)));
}

#[test]
fn レリックごとに_持ち主のルールの値が作られ_持たなければ古典ルール() {
    let check = |relics: &[(&str, u32)], expected: Rules| {
        let mut app = battle_app_with_relics(relics);
        assert_eq!(rules(&mut app), expected, "{relics:?}");
    };
    check(
        &[("srs", 1)],
        Rules {
            srs: true,
            ..Rules::default()
        },
    );
    check(
        &[("seven_bag", 1)],
        Rules {
            seven_bag: true,
            ..Rules::default()
        },
    );
    check(
        &[("hold", 1)],
        Rules {
            hold: true,
            ..Rules::default()
        },
    );
    check(
        &[("ghost", 1)],
        Rules {
            ghost: true,
            ..Rules::default()
        },
    );
    check(
        &[("color", 1)],
        Rules {
            colored: true,
            ..Rules::default()
        },
    );
    check(
        &[("lock_down", 1)],
        Rules {
            lock_down: LockDownRule::new(4, ms(500)),
            ..Rules::default()
        },
    );
    check(
        &[("next", 3)],
        Rules {
            next: NextCount::new(3),
            ..Rules::default()
        },
    );
}

#[test]
fn 戦闘の開始を2回流しても_同じ結果になり_レリックを失えば印は外れる() {
    let all = [
        ("srs", 1),
        ("seven_bag", 1),
        ("hold", 1),
        ("ghost", 1),
        ("color", 1),
        ("lock_down", 2),
        ("next", 2),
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
            lock_down: LockDownRule::new(7, ms(500)),
            next: NextCount::new(2),
        }
    );
    // `Build` をもう1回流す(同じ State への遷移でも、`OnEnter` は走る)。
    go(&mut app, AppState::Battle);
    assert_eq!(rules(&mut app), first);
    // レリックを失ったあとに流すと、印は外れ、値は基準に戻る。
    drop_relics(&mut app);
    go(&mut app, AppState::Battle);
    assert_eq!(rules(&mut app), Rules::default());
}

#[test]
fn ロックダウンは0個から5個まで_基準に3回ずつ足した機会と猶予になる() {
    // 機会は `1 + 3 × n`(0個でも機会 1)。猶予は 0.5 秒。
    let expected = [(0, 1, 500), (1, 4, 500), (2, 7, 500), (3, 10, 500)]
        .into_iter()
        .chain([(4, 13, 500), (5, 16, 500)]);
    for (stacks, count, time) in expected {
        let mut app = battle_app_with_relics(&[("lock_down", stacks)]);
        assert_eq!(
            rules(&mut app).lock_down,
            LockDownRule::new(count, ms(time)),
            "{stacks}"
        );
    }
}

#[test]
fn 出たミノにも_ロックダウンの値が効く() {
    let mut app = battle_app_with_relics(&[("lock_down", 2)]);
    assert_eq!(
        moving(&mut app).state(),
        MinoState::Move {
            count: 7,
            timer: ms(500),
            lock_time: ms(500),
            last_rotation: None,
            lowest: 19,
            count_max: 7,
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
        50,
        150,
    );
    let all = all_but("srs", 1);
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
fn 定義は_効果として数えられない() {
    let mut app = battle_app(1);
    // 定義は、効果の部品を持つが、`Player` の子ではないので、ルールには効かない。
    assert_eq!(count::<Relic>(&mut app), 7);
    for kind in [
        count::<Srs>(&mut app),
        count::<Hold>(&mut app),
        count::<Ghost>(&mut app),
        count::<Colored>(&mut app),
        count::<SevenBag>(&mut app),
    ] {
        assert_eq!(kind, 1);
    }
    assert_eq!(rules(&mut app), Rules::default());
    assert_eq!(count::<InstanceOf>(&mut app), 0);
    // 1つ持つと、持っている1つが増える(定義は数が変わらない)。`Player` の印は、Build のあとに付く。
    grant_all(&mut app, &[("srs", 1)]);
    assert_eq!(count::<Relic>(&mut app), 8);
    go(&mut app, AppState::Battle);
    assert_eq!(count::<Srs>(&mut app), 3);
    assert!(rules(&mut app).srs);
}

#[test]
fn grant_は上限を超えず_続けて積んでも正しく数える() {
    let mut app = battle_app(1);
    grant_all(
        &mut app,
        &[("srs", 3), ("next", 10), ("lock_down", 2), ("lock_down", 3)],
    );
    assert_eq!(
        owned(&mut app),
        [
            ("lock_down".to_string(), 5),
            ("next".to_string(), 6),
            ("srs".to_string(), 1),
        ]
    );
    // 持っている1つは、定義の複製から定義だけの部品を除いたもので、`Player` の子。
    let world = app.world_mut();
    let player = world
        .query_filtered::<Entity, With<Player>>()
        .single(world)
        .unwrap();
    let instances = world
        .query_filtered::<(&ChildOf, Has<Limit>, Has<Name>, Has<Relic>), With<InstanceOf>>()
        .iter(world)
        .map(|(child_of, limit, name, relic)| (child_of.parent() == player, limit, name, relic))
        .collect::<Vec<_>>();
    assert_eq!(instances.len(), 12);
    assert!(
        instances
            .iter()
            .all(|&info| info == (true, false, false, true))
    );
}

#[test]
fn 定義の名前は重ならず_いまのセーブの7つの名前がすべて定義にある() {
    let mut app = battle_app(1);
    let world = app.world_mut();
    let names = world
        .query_filtered::<&Name, (With<Relic>, With<Limit>)>()
        .iter(world)
        .map(|name| name.as_str().to_string())
        .collect::<Vec<_>>();
    assert_eq!(names.len(), 7);
    assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), 7);
    for (key, _) in LIMITS {
        assert!(names.iter().any(|name| name == key), "{key}");
        definition(&mut app, key);
    }
}

#[test]
fn 定義の上限は_ロックダウンが5_next_が6_ほかは1() {
    let mut app = battle_app(1);
    let world = app.world_mut();
    let limits = world
        .query_filtered::<(&Name, &Limit), With<Relic>>()
        .iter(world)
        .map(|(name, limit)| (name.as_str().to_string(), limit.get()))
        .collect::<BTreeSet<_>>();
    let expected = LIMITS
        .into_iter()
        .map(|(name, limit)| (name.to_string(), limit))
        .collect::<BTreeSet<_>>();
    assert_eq!(limits, expected);
}

#[test]
fn 永続のレリックは_ランの最初の戦闘から効く() {
    let permanent = [
        ("srs", 1),
        ("lock_down", 2),
        ("hold", 1),
        ("next", 2),
        ("seven_bag", 1),
        ("ghost", 1),
        ("color", 1),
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
            lock_down: LockDownRule::new(7, ms(500)),
            next: NextCount::new(2),
        }
    );
    // 最初に出るミノのロックダウン、HOLD と NEXT の枠、待ち行列。
    assert!(matches!(
        moving(&mut app).state(),
        MinoState::Move { count: 7, .. }
    ));
    assert_eq!(count::<HoldPanel>(&mut app), 1);
    assert_eq!(count::<NextPanel>(&mut app), 1);
    assert_eq!(
        next_count(&mut app),
        tetrogue::game::core::services::spawn::NEXT_LEN - 1
    );
    // 持ち物は、永続のレリックと同じ。
    let owned = relics_of(&mut app);
    assert!(permanent.iter().all(|&(key, n)| owned[key] == n));
}

#[test]
fn 永続のレリックの数は_上限で切られる() {
    let mut app = title_app();
    app.insert_resource(profile_with_relics(&[
        ("srs", 3),
        ("next", 99),
        ("lock_down", 7),
    ]));
    go(&mut app, AppState::Battle);
    assert_eq!(
        owned(&mut app),
        [
            ("lock_down".to_string(), 5),
            ("next".to_string(), 6),
            ("srs".to_string(), 1),
        ]
    );
}

#[test]
fn 知らない名前の永続のレリックは_飛ばし_ほかのレリックとゴールドは戻る() {
    let mut app = title_app();
    let profile: Profile =
        toml::from_str("gold = 7\n[relics]\nsrs = 1\nfuture_relic = 2").expect("読める");
    app.insert_resource(profile);
    go(&mut app, AppState::Battle);
    assert_eq!(app.world().resource::<Profile>().gold(), 7);
    assert_eq!(owned(&mut app), [("srs".to_string(), 1)]);
    assert!(rules(&mut app).srs);
}

#[test]
fn 知らない名前の永続のレリックは_保存しても消えない() {
    let dir = TempDir::new();
    std::fs::create_dir_all(dir.path()).unwrap();
    std::fs::write(
        dir.save(),
        "gold = 0\n[relics]\nfuture_relic = 2\nsrs = 1\n",
    )
    .unwrap();
    let mut app = title_app_with(Some(SaveStore::File(dir.save())));
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(owned(&mut app), [("srs".to_string(), 1)]);
    // 勝って保存させる。
    win(&mut app, 100);
    let saved = std::fs::read_to_string(dir.save()).unwrap();
    assert!(saved.contains("future_relic = 2"), "{saved}");
    assert!(saved.contains("srs = 1"), "{saved}");
    assert!(!dir.path().join("save.toml.broken").exists());
}

#[test]
fn 永続のレリックを持っていれば_獲得画面の候補に出ない() {
    let mut app = title_app();
    app.insert_resource(profile_with_relics(&all_but("hold", 0)));
    go(&mut app, AppState::Battle);
    win(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Reward);
    assert_eq!(offer_of(&mut app), "hold");
}

#[test]
fn 取れるレリックが1つだけなら_その1つが提示される() {
    let mut app = battle_app_with_relics(&all_but("color", 0));
    win(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Reward);
    assert_eq!(count::<Offer>(&mut app), 1);
    assert_eq!(offer_of(&mut app), "color");
}

#[test]
fn 提示されるのは_取れるレリックのどれか() {
    for _ in 0..20 {
        let mut app = battle_app_with_relics(&[("srs", 1), ("hold", 1)]);
        win(&mut app, 100);
        let offer = offer_of(&mut app);
        assert!(offer != "srs" && offer != "hold", "{offer}");
    }
}

#[test]
fn 重ねられるレリックは_上限に達するまで候補に残る() {
    let mut app = battle_app_with_relics(&all_but("lock_down", 4));
    win(&mut app, 100);
    assert_eq!(offer_of(&mut app), "lock_down");
    let mut app = battle_app_with_relics(&all_but("lock_down", 5));
    win(&mut app, 100);
    assert_eq!(count::<Offer>(&mut app), 0);
}

#[test]
fn 取るを決めると_持ち物に増えて_次の階で効く() {
    for (key, _) in LIMITS {
        let mut app = battle_app(1);
        win(&mut app, 100);
        assert_eq!(state_of(&app), AppState::Reward);
        set_offer(&mut app, key);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle, "{key}");
        assert_eq!(owned(&mut app), [(key.to_string(), 1)], "{key}");
        // 次の階の戦闘の開始時に、持ち物からルールの値が作られる。
        let mut expected = Rules::default();
        match key {
            "srs" => expected.srs = true,
            "lock_down" => expected.lock_down = LockDownRule::new(4, ms(500)),
            "hold" => expected.hold = true,
            "next" => expected.next = NextCount::new(1),
            "seven_bag" => expected.seven_bag = true,
            "ghost" => expected.ghost = true,
            "color" => expected.colored = true,
            _ => unreachable!(),
        }
        assert_eq!(rules(&mut app), expected, "{key}");
    }
}

#[test]
fn 決定の動作は_項目の印に従い_並びの位置には従わない() {
    // 「取る」を2番目に並べ替える。先頭(取らない)を決めても取らず、2番目(取る)を決めると取る。
    let reorder = |app: &mut App| {
        let world = app.world_mut();
        let take = world
            .query_filtered::<Entity, With<Take>>()
            .single(world)
            .unwrap();
        let skip = world
            .query_filtered::<Entity, With<Skip>>()
            .single(world)
            .unwrap();
        let menu = world
            .query_filtered::<Entity, With<Menu>>()
            .single(world)
            .unwrap();
        world.entity_mut(menu).replace_children(&[skip, take]);
    };
    let mut app = battle_app(1);
    win(&mut app, 100);
    set_offer(&mut app, "srs");
    reorder(&mut app);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert!(owned(&mut app).is_empty());

    let mut app = battle_app(1);
    win(&mut app, 100);
    set_offer(&mut app, "srs");
    reorder(&mut app);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(owned(&mut app), [("srs".to_string(), 1)]);
}

#[test]
fn 取るを2回続けると_重ねられるレリックは数が増える() {
    let mut app = battle_app(1);
    for _ in 0..2 {
        win(&mut app, 100);
        set_offer(&mut app, "next");
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
    }
    assert_eq!(owned(&mut app), [("next".to_string(), 2)]);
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
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert!(relics_of(&mut app).is_empty());
    assert_eq!(rules(&mut app), Rules::default());
}

#[test]
fn 獲得画面の項目は_取ると取らないの印を持ち_上下のキーで選びが変わり_戦闘の操作のキーでは変わらない()
 {
    let mut app = battle_app(1);
    win(&mut app, 100);
    assert_eq!(count::<Take>(&mut app), 1);
    assert_eq!(count::<Skip>(&mut app), 1);
    let selected = |app: &mut App| {
        let world = app.world_mut();
        world.query::<&Menu>().single(world).unwrap().selected()
    };
    assert_eq!(selected(&mut app), 0);
    // 戦闘で連打するキー(ソフトドロップ、ハードドロップ)では動かない。
    tap(&mut app, KeyCode::KeyS);
    tap(&mut app, KeyCode::KeyW);
    tap(&mut app, KeyCode::Space);
    assert_eq!(selected(&mut app), 0);
    assert_eq!(state_of(&app), AppState::Reward);
    tap(&mut app, KeyCode::ArrowDown);
    assert_eq!(selected(&mut app), 1);
    tap(&mut app, KeyCode::ArrowUp);
    assert_eq!(selected(&mut app), 0);
    tap(&mut app, KeyCode::ArrowUp);
    assert_eq!(selected(&mut app), 1);
}

#[test]
fn 獲得画面をまたいでも_プレイヤーの_entity_は同じ() {
    let mut app = battle_app(1);
    let before = player(&mut app);
    win(&mut app, 100);
    assert_eq!(count::<Player>(&mut app), 1);
    assert_eq!(player(&mut app), before);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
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
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(count::<Offer>(&mut app), 0);
    assert_eq!(count::<Menu>(&mut app), 0);
}

#[test]
fn 取れるレリックがなければ_獲得画面の_entity_は作られず_次の階に進む() {
    let mut app = battle_app_with_relics(&LIMITS);
    // カードもないので、カードの段もすぐ戦闘へ進む。
    set_cards(&mut app, &[]);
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
    assert_eq!(count::<Menu>(&mut app), 0);
    assert_eq!(count::<MenuItem>(&mut app), 0);
    // 遷移の更新(3回目): カードの段に入る。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Reward);
    // 遷移の更新(4回目): 次の階の戦闘が始まる。
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(run_of(&mut app).floor(), 2);
    assert_eq!(enemy_of(&mut app).floor(), 2);
    assert_eq!(count::<Offer>(&mut app), 0);
}

#[test]
fn 獲得画面に入ったとき候補が空なら_画面を作らず戦闘へ進む() {
    let mut app = battle_app_with_relics(&LIMITS);
    set_cards(&mut app, &[]);
    go(&mut app, AppState::Reward);
    assert_eq!(count::<Offer>(&mut app), 0);
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
}

#[test]
fn ランが終わると_ラン中のレリックは消え_次のランは永続のレリックだけで始まる() {
    let mut app = title_app();
    app.insert_resource(profile_with_relics(&[("srs", 1), ("next", 1)]));
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    // ラン中に、永続でないレリックを取る。
    win(&mut app, 100);
    set_offer(&mut app, "color");
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(relics_of(&mut app)["color"], 1);
    assert!(rules(&mut app).colored);
    // 負けてタイトルへ戻り、新しいランを始める。
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::RunEnd);
    run_end_to_title(&mut app);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(
        owned(&mut app),
        [("next".to_string(), 1), ("srs".to_string(), 1)]
    );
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
        assert_eq!(count::<Player>(&mut app), 1);
        assert_eq!(run_of(&mut app).floor(), floor);
    }
}

#[test]
fn 取るを決めると_持ち物がちょうど1つ増え_次の階の戦闘に入る() {
    let mut app = battle_app(1);
    win_and_take(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(relics_of(&mut app).values().sum::<u32>(), 1);
}

#[test]
fn 基準のルールでは_接地中に動かすとすぐ固定され_レリックがあればやり直せる() {
    // (持っているロックダウン、1回動かしたあとに固定されたミノの数)。
    for (relics, stacks, locks) in [(&[][..], 0, 1), (&[("lock_down", 1)][..], 1, 0)] {
        let mut app = battle_app_with_relics(relics);
        let state = moving(&mut app).state();
        assert!(
            matches!(state, MinoState::Move { count, .. } if count == 1 + 3 * stacks),
            "{stacks}"
        );
        let grounded = grounded_t();
        put(
            &mut app,
            Mino::new(MinoKind::T, grounded.index(), grounded.direction(), state),
        );
        // 入力なし: 接地しただけでは固定されない。
        frame(&mut app, 16, &[], &[]);
        assert!(locked(&mut app).is_empty(), "{stacks}");
        frame(&mut app, 16, &[KeyCode::KeyA], &[]);
        assert_eq!(locked(&mut app).len(), locks, "{stacks}");
    }
}
