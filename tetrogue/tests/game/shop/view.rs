use crate::fixtures::{frame, go, tap, texts, title_app};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::save::component::Profile;
use tetrogue::game::shared::layout::{NORMAL_COLOR, SELECTED_COLOR};
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::Menu;

fn shop_app(gold: u64) -> App {
    let mut app = title_app();
    *app.world_mut().resource_mut::<Profile>() = Profile::default().earn(gold);
    go(&mut app, AppState::Shop);
    frame(&mut app, 16, &[], &[]);
    app
}

/// メニューの各項目の(文字、色)。
fn shown(app: &mut App) -> Vec<(String, Color)> {
    let world = app.world_mut();
    let children = world.query::<(&Menu, &Children)>().single(world).unwrap().1;
    children
        .iter()
        .map(|child| {
            let entity = world.entity(child);
            (
                entity.get::<Text>().unwrap().0.clone(),
                entity.get::<TextColor>().unwrap().0,
            )
        })
        .collect()
}

#[test]
fn すべてのレリックが_値段と持っている数つきで並び_最後がもどる() {
    let mut app = shop_app(120);
    let labels = shown(&mut app)
        .into_iter()
        .map(|(text, _)| text)
        .collect::<Vec<_>>();
    assert_eq!(
        labels,
        vec![
            "> ミノの色  100 G  所持 0/1",
            "ゴースト  100 G  所持 0/1",
            "Hold  200 G  所持 0/1",
            "ロックダウン  100 G  所持 0/6",
            "Next 表示  100 G  所持 0/6",
            "7種1巡  200 G  所持 0/1",
            "SRS  300 G  所持 0/1",
            "もどる",
        ]
    );
    assert!(texts(&mut app).contains(&"GOLD 120".to_string()));
}

#[test]
fn 買うと_その項目の文字とゴールドが書き換わり_選択はそのまま() {
    let mut app = shop_app(400);
    // Next 表示(5つ目)まで下げる。
    for _ in 0..4 {
        tap(&mut app, KeyCode::ArrowDown);
    }
    tap(&mut app, KeyCode::Enter);
    let items = shown(&mut app);
    assert_eq!(
        items[4],
        ("> Next 表示  200 G  所持 1/6".to_string(), SELECTED_COLOR)
    );
    assert_eq!(
        items[0],
        ("ミノの色  100 G  所持 0/1".to_string(), NORMAL_COLOR)
    );
    let shown_texts = texts(&mut app);
    assert!(shown_texts.contains(&"GOLD 300".to_string()));
    assert!(!shown_texts.contains(&"GOLD 400".to_string()));
}

#[test]
fn 上限まで買うと_売り切れと出て_ゴールドが足りなくても並んだまま() {
    let mut app = shop_app(100);
    tap(&mut app, KeyCode::Enter);
    let items = shown(&mut app);
    assert_eq!(items[0].0, "> ミノの色  売り切れ  所持 1/1");
    // 足りない(0 G)ものも、並んだまま。
    assert_eq!(items[6].0, "SRS  300 G  所持 0/1");
    assert_eq!(items.len(), 8);
}
