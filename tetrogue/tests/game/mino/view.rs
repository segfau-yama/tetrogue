use crate::fixtures::{
    BOTTOM, app, battle_app_with_relics, block, edited, empty_board, floating_t, frame, mino,
    mino_with_lock, moving, moving_entity, put, remove_moving, set_board, tap, wait,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetris_core::services::placement::PlacementService;
use tetrogue::game::board::component::Display;
use tetrogue::game::core::adapter::{Active, ActiveMinoReadOnly};
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, MinoKind};
use tetrogue::game::core::services::placement::Placement;
use tetrogue::game::mino::component::{Ghost, GhostMino};
use tetrogue::game::shared::component::Player;
use tetrogue::game::shared::layout::{Z_ACTIVE, Z_GHOST, cell_center};

#[test]
fn すべてのミノに見た目と4マスの子が付く() {
    let mut app = app();
    let world = app.world_mut();
    let minos = world
        .query::<(&MinoKind, Option<&Display>, Option<&Children>)>()
        .iter(world)
        .map(|(&kind, display, children)| (kind, display.copied(), children.map(|c| c.len())))
        .collect::<Vec<_>>();
    assert!(!minos.is_empty());
    for (kind, display, children) in minos {
        assert_eq!(display, Some(Display::of(kind, false)));
        assert_eq!(children, Some(4));
    }
}

#[test]
fn 操作中のミノは盤面の位置に置かれ_ゴーストより手前() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[], &[]);
    let board = crate::fixtures::size_of(&mut app);
    let m = moving(&mut app);
    let world = app.world_mut();
    let (transform, visibility) = world
        .query_filtered::<(&Transform, &Visibility), With<Active>>()
        .single(world)
        .map(|(t, v)| (*t, *v))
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
        .query_filtered::<&Transform, With<Active>>()
        .single(world)
        .unwrap()
        .translation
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
            .query::<(ActiveMinoReadOnly, &Children)>()
            .single(world)
            .map(|(active, c)| (active.mino(), c.to_vec()))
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
fn 接地中のロックダウンの猶予進行だけでは_操作中ミノの描画更新が走らない() {
    let mut app = app();
    put(
        &mut app,
        mino_with_lock(MinoKind::O, BOTTOM - 1, 3, Direction::North, 3, 500, 500),
    );
    frame(&mut app, 16, &[], &[]);
    let timer_before = moving(&mut app).lock_down().timer();
    let tick_before = {
        let world = app.world_mut();
        world
            .query_filtered::<Ref<Transform>, With<Active>>()
            .single(world)
            .unwrap()
            .last_changed()
    };
    // 接地したまま時間が進む: ロックダウンのタイマーは減るが、`Transform` は再書き込みされない。
    frame(&mut app, 100, &[], &[]);
    assert!(moving(&mut app).lock_down().timer() < timer_before);
    let tick_after = {
        let world = app.world_mut();
        world
            .query_filtered::<Ref<Transform>, With<Active>>()
            .single(world)
            .unwrap()
            .last_changed()
    };
    assert_eq!(tick_after, tick_before);
    // 実際に位置が変わると、`Transform` が更新される。
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    let tick_moved = {
        let world = app.world_mut();
        world
            .query_filtered::<Ref<Transform>, With<Active>>()
            .single(world)
            .unwrap()
            .last_changed()
    };
    assert_ne!(tick_moved, tick_before);
}

#[test]
fn 未移動のままホールドして復帰したミノは_位置と大きさと通常色が復元される() {
    let mut app = battle_app_with_relics(&[("hold", 1), ("color", 1)]);
    let first = moving_entity(&mut app);
    let spawn_index = moving(&mut app).index();
    let expected_color = app.world().get::<Display>(first).unwrap().color();
    // 出現位置・北向きのままホールド → 次のミノを固定 → 同じ位置・向きで復帰。
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::Space);
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(moving_entity(&mut app), first);
    let board = crate::fixtures::size_of(&mut app);
    let transform = *app.world().get::<Transform>(first).unwrap();
    assert_eq!(
        transform.translation,
        cell_center(&board, spawn_index).extend(Z_ACTIVE)
    );
    assert_eq!(transform.scale, Vec3::ONE);
    let children = app.world().get::<Children>(first).unwrap().to_vec();
    for child in children {
        assert_eq!(
            app.world().get::<Sprite>(child).unwrap().color,
            expected_color
        );
    }
}

/// ゴーストを出すルールの、1階の戦闘中のアプリ。
fn ghost_app() -> App {
    battle_app_with_relics(&[("ghost", 1)])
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
fn ゴーストの表示は印の有無で切り替わる() {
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
    let player = world
        .query_filtered::<Entity, With<Player>>()
        .single(world)
        .unwrap();
    world.entity_mut(player).remove::<Ghost>();
    frame(&mut app, 16, &[], &[]);
    assert_eq!(visibility(&mut app), Visibility::Hidden);
}

#[test]
fn ゴーストの色は_色ありなら種類の色_色なしなら灰色() {
    for colored in [false, true] {
        let mut app = battle_app_with_relics(&if colored {
            vec![("ghost", 1), ("color", 1)]
        } else {
            vec![("ghost", 1)]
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
        let expected = Display::of(MinoKind::T, colored).color();
        assert_eq!(color, expected.with_alpha(color.alpha()));
        assert!(color.alpha() < 0.5);
    }
}

#[test]
fn ゴーストは着地位置に薄い色で出る() {
    let mut app = ghost_app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[], &[]);
    let size = crate::fixtures::size_of(&mut app);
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
        assert_eq!(*translation, cell_center(&size, cell).extend(Z_GHOST));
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
        .query_filtered::<&Children, With<MinoKind>>()
        .iter(world)
        .flat_map(|children| children.to_vec())
        .map(|child| world.get::<Sprite>(child).unwrap().color)
        .collect::<Vec<_>>();
    assert!(!colors.is_empty());
    assert!(colors.iter().all(|&color| color == colors[0]));
    assert_eq!(colors[0], Display::of(MinoKind::I, false).color());
}

#[test]
fn 色ありでは_ミノのブロックが種類の色() {
    let mut app = battle_app_with_relics(&[("color", 1)]);
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    let minos = world
        .query::<(&MinoKind, &Children)>()
        .iter(world)
        .map(|(&kind, children)| (kind, children.to_vec()))
        .collect::<Vec<_>>();
    for (kind, children) in minos {
        for child in children {
            assert_eq!(
                world.get::<Sprite>(child).unwrap().color,
                Display::of(kind, true).color()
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
