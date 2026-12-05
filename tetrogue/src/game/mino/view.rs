//! 操作中のミノとゴーストの描画。ミノは、出現したときに4マスぶんの子のスプライトを持つ Entity にする(Next のミノも含む)。
//! 位置は、見た目に関わる変化があったときだけ更新する。Next のミノの位置と表示は `next/view.rs`、Hold のミノは `hold/view.rs`。
use crate::game::board::component::{Colored, Defeated, Display, Textures};
use crate::game::core::adapter::{Active, ActiveMinoReadOnly};
use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Direction, Index, LockDownState, Mino, MinoKind};
use crate::game::core::services::placement::Placement;
use crate::game::mino::component::{Ghost, GhostMino, Look};
use crate::game::shared::component::{BoardSize, Player};
use crate::game::shared::layout::{CELL, Z_ACTIVE, Z_GHOST, cell_center};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;
use std::time::Duration;
use tetris_core::services::placement::PlacementService;

/// ゴーストの不透明度(ミノの色のまま、薄くする)。
pub const GHOST_ALPHA: f32 = 0.22;

/// 追加された `MinoKind` の Entity に、種類の `Display`(色は `Colored` で決まる)と、4マスぶんの子のスプライトを付ける。
/// 形と位置は `mino_system`(操作中)・`next_system`(Next)・`hold_mino_system`(Hold)が決める。
pub fn mino_spawn_system(
    mut commands: Commands,
    textures: Res<Textures>,
    colored: Single<Has<Colored>, With<Player>>,
    minos: Query<(Entity, &MinoKind), Added<MinoKind>>,
) {
    for (entity, kind) in &minos {
        let display = Display::of(*kind, *colored);
        commands
            .entity(entity)
            .insert((
                display,
                Look::default(),
                Transform::default(),
                Visibility::Hidden,
            ))
            .with_children(|parent| {
                for _ in 0..4 {
                    parent.spawn(Sprite {
                        image: textures.block().clone(),
                        color: display.color(),
                        custom_size: Some(Vec2::splat(CELL)),
                        ..default()
                    });
                }
            });
    }
}

/// ゴースト。戦闘の開始時に作り、戦闘が終わると消える。4マスぶんの子のスプライトを持つ。位置と色は `ghost_system` が決める。
pub fn ghost_setup_system(mut commands: Commands, textures: Res<Textures>) {
    commands
        .spawn((
            GhostMino,
            Transform::default(),
            Visibility::Hidden,
            DespawnOnExit(AppState::Battle),
        ))
        .with_children(|ghost| {
            for _ in 0..4 {
                ghost.spawn((
                    Sprite {
                        image: textures.block().clone(),
                        color: Color::NONE,
                        custom_size: Some(Vec2::splat(CELL)),
                        ..default()
                    },
                    Transform::default(),
                ));
            }
        });
}

/// `mino_system` が更新する、操作中のミノの Entity の Component。
type MinoLook = (
    &'static MinoKind,
    &'static Index,
    &'static Direction,
    &'static Display,
    &'static mut Look,
    &'static mut Transform,
    &'static mut Visibility,
    &'static Children,
);

/// ミノの子のスプライト(4マスのブロック)。
pub type Blocks<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Transform,
        &'static mut Visibility,
        &'static mut Sprite,
    ),
    Without<MinoKind>,
>;

/// 操作中のミノの見た目が変わったとき、盤面の位置と、子のスプライトの位置と色を更新する。
/// ロックダウン状態(`LockDownState`)は読まない。盤面の上にはみ出した(隠し行の)マスは描かない。
pub fn mino_system(
    board: Single<&BoardSize, With<Player>>,
    mut minos: Query<MinoLook, With<Active>>,
    mut blocks: Blocks,
) {
    let board = *board;
    for (kind, index, direction, display, mut look, mut transform, mut visibility, children) in
        &mut minos
    {
        let key = Mino::new(
            *kind,
            *index,
            *direction,
            LockDownState::new(0, Duration::ZERO, Duration::ZERO, None, 0, 0),
        );
        if !look.update(key, 0) {
            continue;
        }
        transform.translation = cell_center(board, *index).extend(Z_ACTIVE);
        transform.scale = Vec3::ONE;
        visibility.set_if_neq(Visibility::Inherited);
        let cells = kind.offsets(*direction).into_iter().map(|offset| Index {
            i: index.i + offset.i,
            j: index.j + offset.j,
        });
        for ((child, cell), offset) in children.iter().zip(cells).zip(offsets(*kind, *direction)) {
            let Ok((mut block_transform, mut block_visibility, mut sprite)) = blocks.get_mut(child)
            else {
                continue;
            };
            block_transform.translation = offset.extend(0.0);
            block_visibility.set_if_neq(if cell.i < board.hidden_rows() as i32 {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
            // ホールドから戻ったミノの、暗くした色(`hold_mino_system`)を元に戻す。
            if sprite.color != display.color() {
                sprite.color = display.color();
            }
        }
    }
}

/// 形の左上のマスからの、4マスの位置(world の向き)。
pub fn offsets(kind: MinoKind, direction: Direction) -> Vec<Vec2> {
    kind.offsets(direction)
        .into_iter()
        .map(|offset| Vec2::new(offset.j as f32, -offset.i as f32) * CELL)
        .collect()
}

/// ゴーストの更新が要るかを見るための、操作中のミノの(種類、位置、向き)。
type GhostKey = Option<(MinoKind, Index, Direction)>;

/// 操作中のミノの着地位置を、ミノの色で薄く出す。盤面か操作中のミノの位置・向きが変わったときだけ更新する。
/// 操作中のミノがないとき(敗北を含む)と、ゴーストの印(`Ghost`)がないときは、隠す。
pub fn ghost_system(
    field: Single<(Ref<Board>, Has<Defeated>)>,
    rules: Single<(Has<Ghost>, Has<Colored>), With<Player>>,
    size: Single<&BoardSize, With<Player>>,
    active: Option<Single<ActiveMinoReadOnly>>,
    ghost: Single<(&Children, &mut Visibility), With<GhostMino>>,
    mut blocks: Query<(&mut Transform, &mut Sprite, &mut Visibility), Without<GhostMino>>,
    mut last: Local<Option<(GhostKey, bool)>>,
) {
    let (board, defeated) = field.into_inner();
    let (ghost_visible, colored) = rules.into_inner();
    let moving = active.map(|active| active.mino()).filter(|_| !defeated);
    let key = moving.map(|mino| (mino.kind(), mino.index(), mino.direction()));
    if !board.is_changed() && *last == Some((key, ghost_visible)) {
        return;
    }
    *last = Some((key, ghost_visible));
    let (children, mut visibility) = ghost.into_inner();
    let Some(mino) = moving.filter(|_| ghost_visible) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    let landed = Placement::ghost(mino, &board);
    let color = Display::of(mino.kind(), colored)
        .color()
        .with_alpha(GHOST_ALPHA);
    for (child, cell) in children.iter().zip(landed.cells()) {
        let Ok((mut transform, mut sprite, mut shown)) = blocks.get_mut(child) else {
            continue;
        };
        transform.translation = cell_center(&size, cell).extend(Z_GHOST);
        sprite.color = color;
        shown.set_if_neq(if cell.i < board.hidden_rows() as i32 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}
