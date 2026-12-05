use crate::fixtures::{count, frame, go, is_selected, item_texts, tap, texts, title_app};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::save::component::Profile;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::{HeaderBar, Menu};
use tetrogue::game::shop::component::Leave;

fn shop_app(gold: u64) -> App {
    let mut app = title_app();
    *app.world_mut().resource_mut::<Profile>() = Profile::default().earn(gold);
    go(&mut app, AppState::Shop);
    frame(&mut app, 16, &[], &[]);
    app
}

fn menu_children(app: &mut App) -> Vec<Entity> {
    let world = app.world_mut();
    world
        .query_filtered::<&Children, With<Menu>>()
        .single(world)
        .expect("メニューは1つ")
        .to_vec()
}

#[test]
fn すべてのレリックが_4列のカードで値段と持っている数つきで並び_最後が全幅のもどる() {
    let mut app = shop_app(120);
    assert_eq!(count::<HeaderBar>(&mut app), 1);
    let columns = {
        let world = app.world_mut();
        world.query::<&Menu>().single(world).unwrap().columns()
    };
    assert_eq!(columns, 4);

    let children = menu_children(&mut app);
    assert_eq!(children.len(), 8);
    assert!(is_selected(&mut app, children[0]));
    assert!(
        children[1..]
            .iter()
            .all(|&item| !is_selected(&mut app, item))
    );

    let cards = children
        .iter()
        .map(|&item| item_texts(&mut app, item))
        .collect::<Vec<_>>();
    assert_eq!(
        cards,
        vec![
            vec![
                "COLOR",
                "所持 0/1",
                "ミノの色",
                "ミノが種類ごとの色になる",
                "100 G",
            ],
            vec![
                "GHOST",
                "所持 0/1",
                "ゴースト",
                "落ちる位置が影で見える",
                "100 G",
            ],
            vec!["HOLD", "所持 0/1", "Hold", "ミノを1つ取っておける", "200 G",],
            vec![
                "LD",
                "所持 0/5",
                "ロックダウン",
                "接地後のやり直しが3回増える",
                "100 G",
            ],
            vec![
                "NEXT",
                "所持 0/6",
                "Next 表示",
                "次に出るミノが見える。重ねるごとに1つ増える",
                "100 G",
            ],
            vec![
                "7BAG",
                "所持 0/1",
                "7種1巡",
                "ミノが7種ずつ1巡して出る",
                "200 G",
            ],
            vec!["SRS", "所持 0/1", "SRS", "回転で壁蹴りができる", "300 G",],
            vec!["もどる"],
        ]
    );

    let leave = children[7];
    assert!(app.world().entity(leave).contains::<Leave>());
    assert_eq!(
        app.world().entity(leave).get::<Node>().unwrap().grid_column,
        GridPlacement::span(4)
    );

    let shown = texts(&mut app);
    assert!(shown.contains(&"ショップ(永続レリック)".to_string()));
    assert!(shown.contains(&"GOLD 120".to_string()));
    assert!(shown.contains(&"購入したレリックは、すべてのランで最初から有効。".to_string()));
}

#[test]
fn 買うと_その項目の所持数と値段とゴールドが書き換わり_選択はそのまま() {
    let mut app = shop_app(400);
    // Next 表示(5つ目)まで右へ進める。
    for _ in 0..4 {
        tap(&mut app, KeyCode::ArrowRight);
    }
    tap(&mut app, KeyCode::Enter);
    let children = menu_children(&mut app);
    assert!(is_selected(&mut app, children[4]));
    assert!(!is_selected(&mut app, children[0]));
    assert_eq!(
        item_texts(&mut app, children[4]),
        vec![
            "NEXT",
            "所持 1/6",
            "Next 表示",
            "次に出るミノが見える。重ねるごとに1つ増える",
            "200 G",
        ]
    );
    assert_eq!(
        item_texts(&mut app, children[0]),
        vec![
            "COLOR",
            "所持 0/1",
            "ミノの色",
            "ミノが種類ごとの色になる",
            "100 G",
        ]
    );
    let shown_texts = texts(&mut app);
    assert!(shown_texts.contains(&"GOLD 300".to_string()));
    assert!(!shown_texts.contains(&"GOLD 400".to_string()));
}

#[test]
fn 上限まで買うと_売り切れと出て_ゴールドが足りなくても並んだまま() {
    let mut app = shop_app(100);
    tap(&mut app, KeyCode::Enter);
    let children = menu_children(&mut app);
    assert_eq!(children.len(), 8);
    assert_eq!(
        item_texts(&mut app, children[0]),
        vec![
            "COLOR",
            "所持 1/1",
            "ミノの色",
            "ミノが種類ごとの色になる",
            "売り切れ",
        ]
    );
    // 足りない(0 G)ものも、並んだまま。
    assert_eq!(
        item_texts(&mut app, children[6]),
        vec!["SRS", "所持 0/1", "SRS", "回転で壁蹴りができる", "300 G",]
    );
}
