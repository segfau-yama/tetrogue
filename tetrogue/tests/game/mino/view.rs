use crate::fixtures::{
    app, battle_app_with_relics, block, edited, empty_board, floating_t, frame, mino,
    mino_with_lock, moving, put, remove_moving, set_board, wait,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetris_core::services::placement::PlacementService;
use tetrogue::game::board::component::{Display, MinoColors};
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Mino, MinoKind, MinoState};
use tetrogue::game::core::services::placement::Placement;
use tetrogue::game::mino::component::{GhostMino, GhostVisible, Look};
use tetrogue::game::shared::config::RelicKind;
use tetrogue::game::shared::layout::{Z_ACTIVE, Z_GHOST, cell_center};

#[test]
fn すべてのミノに見た目と4マスの子が付く() {
    let mut app = app();
    let world = app.world_mut();
    let minos = world
        .query::<(&Mino, Option<&Display>, Option<&Children>)>()
        .iter(world)
        .map(|(mino, display, children)| (mino.kind(), display.copied(), children.map(|c| c.len())))
        .collect::<Vec<_>>();
    assert!(!minos.is_empty());
    for (kind, display, children) in minos {
        assert_eq!(display, Some(Display::of(kind, &MinoColors::default())));
        assert_eq!(children, Some(4));
    }
}

#[test]
fn 操作中のミノは盤面の位置に置かれ_ゴーストより手前() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[], &[]);
    let board = {
        let world = app.world_mut();
        world.query::<&Board>().single(world).unwrap().clone()
    };
    let m = moving(&mut app);
    let world = app.world_mut();
    let (transform, visibility) = world
        .query::<(&Mino, &Transform, &Visibility)>()
        .iter(world)
        .find(|(mino, _, _)| matches!(mino.state(), MinoState::Move { .. }))
        .map(|(_, t, v)| (*t, *v))
        .unwrap();
    assert_eq!(
        transform.translation,
        cell_center(&board, m.index()).extend(Z_ACTIVE)
    );
    assert_eq!(visibility, Visibility::Inherited);
    const { assert!(Z_ACTIVE > Z_GHOST) };
}

#[test]
fn ミノが動くと位置が更新される() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[], &[]);
    let before = position(&mut app);
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    let after = position(&mut app);
    assert_eq!(before.x - after.x, tetrogue::game::shared::layout::CELL);
    assert_eq!(before.y, after.y);
}

fn position(app: &mut App) -> Vec3 {
    let world = app.world_mut();
    world
        .query::<(&Mino, &Transform)>()
        .iter(world)
        .find(|(mino, _)| matches!(mino.state(), MinoState::Move { .. }))
        .map(|(_, t)| t.translation)
        .unwrap()
}

#[test]
fn 隠し行のマスは描かない() {
    // 種類を固定して、隠し行(行 19)にかかる位置に置く。出現するミノの種類には左右されない。
    for kind in MinoKind::ALL {
        let mut app = app();
        put(&mut app, mino(kind, 19, 3, Direction::North));
        frame(&mut app, 16, &[], &[]);
        let world = app.world_mut();
        let (mino, children) = world
            .query::<(&Mino, &Children)>()
            .iter(world)
            .find(|(mino, _)| matches!(mino.state(), MinoState::Move { .. }))
            .map(|(m, c)| (*m, c.to_vec()))
            .unwrap();
        let hidden = children
            .iter()
            .zip(mino.cells())
            .map(|(child, cell)| {
                (
                    cell.i < 20,
                    *world.get::<Visibility>(*child).unwrap() == Visibility::Hidden,
                )
            })
            .collect::<Vec<_>>();
        assert!(
            hidden
                .iter()
                .all(|(is_hidden_row, hidden)| is_hidden_row == hidden),
            "{kind:?}"
        );
        if kind == MinoKind::T {
            // T は上の段(行 19)が隠し行、下の段(行 20)が見える行。
            assert!(hidden.iter().any(|(is_hidden_row, _)| *is_hidden_row));
            assert!(hidden.iter().any(|(is_hidden_row, _)| !*is_hidden_row));
        }
    }
}

#[test]
fn ロックダウンのタイマーだけの変化では更新しない() {
    let mut look = Look::default();
    let key = mino(MinoKind::T, 5, 3, Direction::North);
    assert!(look.update(key, 0));
    assert!(!look.update(key, 0));
    // 位置が変わる、または Next の表示数が変わると更新する。
    assert!(look.update(mino(MinoKind::T, 6, 3, Direction::North), 0));
    assert!(look.update(mino(MinoKind::T, 6, 3, Direction::North), 3));
}

/// ゴーストを出すルールの、1階の戦闘中のアプリ。
fn ghost_app() -> App {
    battle_app_with_relics(&[(RelicKind::Ghost, 1)])
}

#[test]
fn ゴーストは既定では出ない() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    let visibility = *world
        .query_filtered::<&Visibility, With<GhostMino>>()
        .single(world)
        .unwrap();
    assert_eq!(visibility, Visibility::Hidden);
}

#[test]
fn ゴーストの表示は値で切り替わる() {
    let mut app = ghost_app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[], &[]);
    let visibility = |app: &mut App| {
        let world = app.world_mut();
        *world
            .query_filtered::<&Visibility, With<GhostMino>>()
            .single(world)
            .unwrap()
    };
    assert_eq!(visibility(&mut app), Visibility::Inherited);
    let world = app.world_mut();
    *world
        .query::<&mut GhostVisible>()
        .single_mut(world)
        .unwrap() = GhostVisible::new(false);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(visibility(&mut app), Visibility::Hidden);
}

#[test]
fn ゴーストの色は_色ありなら種類の色_色なしなら灰色() {
    for colored in [false, true] {
        let mut app = battle_app_with_relics(&if colored {
            vec![(RelicKind::Ghost, 1), (RelicKind::Color, 1)]
        } else {
            vec![(RelicKind::Ghost, 1)]
        });
        put(&mut app, floating_t());
        frame(&mut app, 16, &[], &[]);
        let world = app.world_mut();
        let children = world
            .query_filtered::<&Children, With<GhostMino>>()
            .single(world)
            .unwrap()
            .to_vec();
        let color = world.get::<Sprite>(children[0]).unwrap().color;
        let expected = Display::of(MinoKind::T, &MinoColors::new(colored)).color();
        assert_eq!(color, expected.with_alpha(color.alpha()));
        assert!(color.alpha() < 0.5);
    }
}

#[test]
fn ゴーストは着地位置に薄い色で出る() {
    let mut app = ghost_app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[], &[]);
    let (board, m) = {
        let m = moving(&mut app);
        let world = app.world_mut();
        (world.query::<&Board>().single(world).unwrap().clone(), m)
    };
    let landed = Placement::ghost(m, &board);
    let world = app.world_mut();
    let (children, visibility) = world
        .query_filtered::<(&Children, &Visibility), With<GhostMino>>()
        .single(world)
        .map(|(c, v)| (c.to_vec(), *v))
        .unwrap();
    assert_eq!(visibility, Visibility::Inherited);
    let translations = children
        .iter()
        .map(|child| world.get::<Transform>(*child).unwrap().translation)
        .collect::<Vec<_>>();
    for (translation, cell) in translations.iter().zip(landed.cells()) {
        assert_eq!(*translation, cell_center(&board, cell).extend(Z_GHOST));
    }
    let color = world.get::<Sprite>(children[0]).unwrap().color;
    assert!(color.alpha() < 0.5);
}

#[test]
fn 敗北するとゴーストは隠れる() {
    let mut app = ghost_app();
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
    remove_moving(&mut app);
    wait(&mut app, 100);
    let world = app.world_mut();
    let visibility = *world
        .query_filtered::<&Visibility, With<GhostMino>>()
        .single(world)
        .unwrap();
    assert_eq!(visibility, Visibility::Hidden);
}

#[test]
fn 色なしでは_操作中のミノのブロックも同じ灰色() {
    let mut app = app();
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    let colors = world
        .query::<(&Mino, &Children)>()
        .iter(world)
        .flat_map(|(_, children)| children.to_vec())
        .map(|child| world.get::<Sprite>(child).unwrap().color)
        .collect::<Vec<_>>();
    assert!(!colors.is_empty());
    assert!(colors.iter().all(|&color| color == colors[0]));
    assert_eq!(
        colors[0],
        Display::of(MinoKind::I, &MinoColors::default()).color()
    );
}

#[test]
fn 色ありでは_ミノのブロックが種類の色() {
    let mut app = battle_app_with_relics(&[(RelicKind::Color, 1)]);
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    let minos = world
        .query::<(&Mino, &Children)>()
        .iter(world)
        .map(|(mino, children)| (mino.kind(), children.to_vec()))
        .collect::<Vec<_>>();
    for (kind, children) in minos {
        for child in children {
            assert_eq!(
                world.get::<Sprite>(child).unwrap().color,
                Display::of(kind, &MinoColors::new(true)).color()
            );
        }
    }
}

#[test]
fn ロックダウンの猶予が進んでも_ミノの位置は変わらない() {
    let mut app = app();
    put(
        &mut app,
        mino_with_lock(MinoKind::O, 30, 3, Direction::North, 3, 500, 500),
    );
    frame(&mut app, 16, &[], &[]);
    let before = position(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(position(&mut app), before);
}
