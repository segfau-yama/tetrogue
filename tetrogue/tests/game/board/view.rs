use crate::fixtures::{
    BOTTOM, activate_debuff, app, battle_app_with_relics, block, block_spawn, edited, empty_board,
    frame, frame_held, grounded_t, is_defeated, mino, moving_entity, put, remove_moving, set_board,
    set_life, wait,
};
use bevy::prelude::*;
use num_complex::Complex;
use tetrogue::game::board::component::{
    BlindBoard, Cell, DefeatedCauseText, DefeatedCover, DefeatedHintText, DefeatedTitle, Display,
    Textures,
};
use tetrogue::game::core::models::board::GARBAGE;
use tetrogue::game::core::models::mino::{Direction, MinoKind};
use tetrogue::game::shared::component::{ActiveDebuff, Debuff};

#[test]
fn 見える行の_セルが盤面の大きさぶん作られる() {
    let mut app = app();
    let world = app.world_mut();
    assert_eq!(world.query::<&Cell>().iter(world).count(), 200);
    // 隠し行(0〜19)のセルは作らない。
    assert!(
        world
            .query::<&Cell>()
            .iter(world)
            .all(|cell| cell.index().i >= 20)
    );
}

#[test]
fn セルとテクスチャは起動時に1回だけ作られる() {
    let mut app = app();
    (0..5).for_each(|_| frame(&mut app, 16, &[], &[]));
    let world = app.world_mut();
    assert_eq!(world.query::<&Cell>().iter(world).count(), 200);
    assert!(world.get_resource::<Textures>().is_some());
}

/// セルの `(行, 列)` ごとの色。
fn cell_colors(app: &mut App) -> Vec<((i32, i32), Color)> {
    let world = app.world_mut();
    world
        .query::<(&Cell, &Sprite)>()
        .iter(world)
        .map(|(cell, sprite)| ((cell.index().i, cell.index().j), sprite.color))
        .collect()
}

fn color_at(colors: &[((i32, i32), Color)], i: i32, j: i32) -> Option<Color> {
    colors
        .iter()
        .find(|(index, _)| *index == (i, j))
        .map(|(_, color)| *color)
}

#[test]
fn 固定したブロックは色なしでは同じ灰色() {
    let mut app = app();
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    let colors = cell_colors(&mut app);
    assert_eq!(
        color_at(&colors, BOTTOM, 3),
        Some(Display::of(MinoKind::T, false).color())
    );
    assert_eq!(
        color_at(&colors, BOTTOM, 3),
        Some(Display::of(MinoKind::I, false).color())
    );
    assert_eq!(color_at(&colors, BOTTOM, 0), Some(Color::NONE));
}

#[test]
fn 固定したブロックは色ありでは種類の色() {
    let mut app = battle_app_with_relics(&[("color", 1)]);
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    let colors = cell_colors(&mut app);
    let t = Display::of(MinoKind::T, true).color();
    assert_eq!(color_at(&colors, BOTTOM, 3), Some(t));
    assert_ne!(t, Display::of(MinoKind::T, false).color());
}

#[test]
fn 色の選び方() {
    let off = false;
    let on = true;
    // 色なしは、どの種類も同じ。色ありは、種類ごとに違う。
    assert!(
        MinoKind::ALL
            .iter()
            .all(|&kind| Display::of(kind, off) == Display::of(MinoKind::I, off))
    );
    let colored = MinoKind::ALL
        .iter()
        .map(|&kind| format!("{:?}", Display::of(kind, on).color()))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(colored.len(), MinoKind::ALL.len());
    // せり上がりのセルは、色の設定によらず灰色で、空きは透明。
    let garbage = Complex::new(GARBAGE, 0);
    assert_eq!(
        Display::of_cell(garbage, off),
        Display::of_cell(garbage, on)
    );
    assert_eq!(
        Display::of_cell(Complex::new(0, 0), on).color(),
        Color::NONE
    );
    // 色ありのセルは、種類の色。
    assert_eq!(
        Display::of_cell(Complex::new(MinoKind::S.id(), 0), on),
        Display::of(MinoKind::S, on)
    );
}

#[test]
fn 盤面を空にするとセルの色も戻る() {
    let mut app = app();
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    set_board(&mut app, empty_board());
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    assert!(
        world
            .query::<(&Cell, &Sprite)>()
            .iter(world)
            .all(|(_, sprite)| sprite.color == Color::NONE)
    );
}

fn cover_texts(app: &mut App) -> (String, String, String) {
    let world = app.world_mut();
    let title = world
        .query_filtered::<&Text2d, With<DefeatedTitle>>()
        .single(world)
        .unwrap()
        .0
        .clone();
    let cause = world
        .query_filtered::<&Text2d, With<DefeatedCauseText>>()
        .single(world)
        .unwrap()
        .0
        .clone();
    let hint = world
        .query_filtered::<&Text2d, With<DefeatedHintText>>()
        .single(world)
        .unwrap()
        .0
        .clone();
    (title, cause, hint)
}

#[test]
fn 敗北の覆いは敗北したときだけ表示され_通常ミスはミスと敗因を出す() {
    let mut app = app();
    let cover = |app: &mut App| {
        let world = app.world_mut();
        *world
            .query_filtered::<&Visibility, With<DefeatedCover>>()
            .single(world)
            .unwrap()
    };
    assert_eq!(cover(&mut app), Visibility::Hidden);
    block_spawn(&mut app);
    frame_held(&mut app, 16, &[], &[]);
    assert_eq!(cover(&mut app), Visibility::Inherited);
    assert_eq!(
        cover_texts(&mut app),
        (
            "ミス".to_string(),
            "ブロックアウト".to_string(),
            String::new()
        )
    );
}

#[test]
fn 最後のミスでは覆いにゲームオーバーと敗因と案内が出る() {
    let mut app = app();
    set_life(&mut app, 1);
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    let visibility = *world
        .query_filtered::<&Visibility, With<DefeatedCover>>()
        .single(world)
        .unwrap();
    assert_eq!(visibility, Visibility::Inherited);
    assert_eq!(
        cover_texts(&mut app),
        (
            "ゲームオーバー".to_string(),
            "ブロックアウト".to_string(),
            "Enter で結果へ".to_string()
        )
    );
}

// ボスのデバフ(盤面隠し)

#[test]
fn 盤面隠しのデバフの定義がある() {
    let mut app = app();
    let world = app.world_mut();
    let mut definitions =
        world.query_filtered::<(), (With<BlindBoard>, With<Debuff>, Without<ActiveDebuff>)>();
    assert_eq!(definitions.iter(world).count(), 1);
}

#[test]
fn 盤面隠しが発動していると_積んだブロックが見えなくなり_操作中のミノは見える() {
    let mut app = app();
    // 先にブロックを固定した状態から発動させても、すべて隠れる。
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    assert_ne!(
        color_at(&cell_colors(&mut app), BOTTOM, 3),
        Some(Color::NONE)
    );

    activate_debuff(&mut app, "blind_board");
    frame(&mut app, 16, &[], &[]);
    assert!(
        cell_colors(&mut app)
            .iter()
            .all(|(_, color)| *color == Color::NONE)
    );

    // 発動中に別の場所へ新しくブロックを固定しても、見えないまま。
    put(&mut app, mino(MinoKind::O, BOTTOM - 1, 0, Direction::North));
    frame(&mut app, 16, &[], &[]);
    assert!(!is_defeated(&mut app));
    assert!(
        cell_colors(&mut app)
            .iter()
            .all(|(_, color)| *color == Color::NONE)
    );

    // 操作中のミノ自身は見える。
    let active = moving_entity(&mut app);
    assert_eq!(
        *app.world().get::<Visibility>(active).unwrap(),
        Visibility::Inherited
    );
}

#[test]
fn 盤面隠しはミス中に盤面を見せ_復活するとまた隠す() {
    let mut app = app();
    activate_debuff(&mut app, "blind_board");
    // 操作中のミノを出現位置から離しておき、出現位置をブロックでふさぐ。
    put(&mut app, mino(MinoKind::O, 28, 0, Direction::North));
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if (19..=20).contains(&i) && (3..=5).contains(&j) {
                block()
            } else {
                cell
            }
        }),
    );
    // ミスする前は隠れている。
    frame(&mut app, 16, &[], &[]);
    assert!(!is_defeated(&mut app));
    assert_eq!(color_at(&cell_colors(&mut app), 20, 3), Some(Color::NONE));

    // 次のミノが出現位置と重なってミスすると、止まっている間は盤面が見える。
    remove_moving(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));
    assert_ne!(color_at(&cell_colors(&mut app), 20, 3), Some(Color::NONE));

    // 1.5 秒後に復活すると盤面隠しは続いたままで、新しく固定したブロックもまた隠れる。
    wait(&mut app, 1600);
    assert!(!is_defeated(&mut app));
    assert_eq!(
        crate::fixtures::count::<ActiveDebuff>(&mut app),
        1,
        "復活してもデバフは残る"
    );
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    assert!(
        cell_colors(&mut app)
            .iter()
            .all(|(_, color)| *color == Color::NONE)
    );
}

#[test]
fn 盤面隠しは定義があるだけでは効かない() {
    let mut app = app();
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    assert_ne!(
        color_at(&cell_colors(&mut app), BOTTOM, 3),
        Some(Color::NONE)
    );
}
