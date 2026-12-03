//! 演出。`Locked` と、ミノの目標の変化を見て、一時的な Entity(汎用の Component の組み合わせ)を作るだけ。
//! 動かすのは `animation.rs`。座標・色・時間・強さの定数は `style.rs`。ゴーストだけは、持続する Entity を更新する。
use crate::adapter_bevy::core::components::GameOver;
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::events::Locked;
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use crate::adapter_bevy::core::services::BevyPlacementService;
use crate::adapter_bevy::gui::components::{Fade, Lifetime, Scale, Smooth, Trauma, Velocity};
use crate::adapter_bevy::gui::style::*;
use crate::adapter_bevy::gui::systems::output::{Display, ResultLog};
use crate::tetris_core::services::placement::PlacementService;
use bevy::prelude::*;
use bevy::text::FontSize;
use std::collections::BTreeMap;

/// ゴースト(着地位置)。4マスぶんの子のスプライトを持つ、持続する Entity。
#[derive(Component)]
pub struct Ghost;

/// 起動時に、ゴーストを作る。
pub fn setup_effects_system(mut commands: Commands) {
    commands
        .spawn((Ghost, Transform::default(), Visibility::Hidden))
        .with_children(|ghost| {
            for _ in 0..4 {
                ghost.spawn((
                    Sprite::from_color(Color::NONE, Vec2::splat(CELL)),
                    Transform::default(),
                ));
            }
        });
}

/// 操作中のミノの着地位置を、ミノの色で薄く出す。盤面か操作中のミノの位置・向きが変わったときだけ更新する。
/// 操作中のミノがないとき(ゲームオーバーを含む)は、隠す。
pub fn ghost_system(
    config: Res<BoardConfig>,
    player: Single<(Ref<Board>, Has<GameOver>)>,
    minos: Query<&Mino>,
    ghost: Single<(&Children, &mut Visibility), With<Ghost>>,
    mut blocks: Query<(&mut Transform, &mut Sprite, &mut Visibility), Without<Ghost>>,
    mut last: Local<Option<Option<(MinoKind, Index, Direction)>>>,
) {
    let (board, game_over) = player.into_inner();
    let moving = minos
        .iter()
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
        .filter(|_| !game_over);
    let key = moving.map(|mino| (mino.kind(), mino.index(), mino.direction()));
    if !board.is_changed() && *last == Some(key) {
        return;
    }
    *last = Some(key);
    let (children, mut visibility) = ghost.into_inner();
    let Some(mino) = moving else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    let landed = BevyPlacementService::ghost(*mino, &board);
    let color = Display::from(mino.kind()).0.with_alpha(GHOST_ALPHA);
    for (child, cell) in children.iter().zip(landed.cells()) {
        let Ok((mut transform, mut sprite, mut shown)) = blocks.get_mut(child) else {
            continue;
        };
        transform.translation = cell_center(&config, cell).extend(Z_GHOST);
        sprite.color = color;
        shown.set_if_neq(if cell.i < config.hidden_rows as i32 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// 固定したマスに、白いフラッシュを出す。少し大きくなりながら消える。
pub fn flash_system(
    mut commands: Commands,
    mut locked: MessageReader<Locked>,
    config: Res<BoardConfig>,
) {
    for locked in locked.read() {
        for cell in locked
            .cells
            .iter()
            .filter(|c| c.i >= config.hidden_rows as i32)
        {
            commands.spawn((
                Sprite::from_color(FLASH_COLOR.with_alpha(FLASH_ALPHA), Vec2::splat(CELL)),
                Transform::from_translation(cell_center(&config, *cell).extend(Z_EFFECT)),
                Lifetime::new(FLASH_SECONDS),
                Fade::new(FLASH_ALPHA, 0.0),
                Scale::new(Vec2::ONE, Vec2::splat(FLASH_GROW)),
            ));
        }
    }
}

/// 消えたラインに、光る帯を出す。縦に細くなりながら消える。
pub fn line_system(
    mut commands: Commands,
    mut locked: MessageReader<Locked>,
    config: Res<BoardConfig>,
) {
    let width = board_size(&config).x;
    for locked in locked.read() {
        for &row in locked.rows.iter().filter(|&&row| row >= config.hidden_rows) {
            let y = cell_center(
                &config,
                Index {
                    i: row as i32,
                    j: 0,
                },
            )
            .y;
            commands.spawn((
                Sprite::from_color(LINE_COLOR.with_alpha(LINE_ALPHA), Vec2::new(width, CELL)),
                Transform::from_xyz(0.0, y, Z_EFFECT),
                Lifetime::new(LINE_SECONDS),
                Fade::new(LINE_ALPHA, 0.0),
                Scale::new(Vec2::ONE, Vec2::new(1.0, LINE_SHRINK)),
            ));
        }
    }
}

/// 固定したマスと、消えたラインのマスから、粒子を出す。重力で落ちながら、小さくなって消える。
pub fn particle_system(
    mut commands: Commands,
    mut locked: MessageReader<Locked>,
    config: Res<BoardConfig>,
) {
    for locked in locked.read() {
        let color = Display::from(locked.mino.kind()).0;
        let locked_cells = locked
            .cells
            .iter()
            .filter(|c| c.i >= config.hidden_rows as i32)
            .map(|&cell| (cell, PARTICLES_PER_LOCKED_CELL));
        let cleared_cells = locked
            .rows
            .iter()
            .filter(|&&row| row >= config.hidden_rows)
            .flat_map(|&row| {
                (0..config.width as i32)
                    .map(move |j| (Index { i: row as i32, j }, PARTICLES_PER_CLEARED_CELL))
            });
        for (cell, count) in locked_cells.chain(cleared_cells) {
            let at = cell_center(&config, cell);
            for n in 0..count {
                // 乱数は使わない。黄金角で、方向と速さをばらす。
                let seed = (cell.i * config.width as i32 + cell.j) as usize * count + n;
                let angle = seed as f32 * 2.399_963;
                let speed = PARTICLE_SPEED.0
                    + (seed as f32 * 0.618_034).fract() * (PARTICLE_SPEED.1 - PARTICLE_SPEED.0);
                commands.spawn((
                    Sprite::from_color(
                        color.with_alpha(PARTICLE_ALPHA),
                        Vec2::splat(PARTICLE_SIZE),
                    ),
                    Transform::from_translation(at.extend(Z_EFFECT)),
                    Velocity::new(
                        Vec2::from_angle(angle) * speed,
                        Vec2::new(0.0, -PARTICLE_GRAVITY),
                    ),
                    Lifetime::new(PARTICLE_SECONDS),
                    Fade::new(PARTICLE_ALPHA, 0.3),
                    Scale::new(Vec2::ONE, Vec2::splat(0.3)),
                ));
            }
        }
    }
}

/// 消去ライン数・スピン・パーフェクトクリアに応じて、`Trauma` を足す。
pub fn shake_system(mut locked: MessageReader<Locked>, mut trauma: Single<&mut Trauma>) {
    for locked in locked.read() {
        let result = locked.result;
        let amount = LINE_TRAUMA[result.lines.min(LINE_TRAUMA.len() - 1)]
            + if result.spin { SPIN_TRAUMA } else { 0.0 }
            + if result.perfect_clear {
                PERFECT_CLEAR_TRAUMA
            } else {
                0.0
            };
        if amount > 0.0 {
            trauma.add(amount);
        }
    }
}

/// 結果の文字。パーフェクトクリア、スピンとライン数、Back-to-Back、REN の順。
pub fn labels(locked: &Locked) -> Vec<String> {
    let result = locked.result;
    let lines = match result.lines {
        0 => None,
        1 => Some("SINGLE"),
        2 => Some("DOUBLE"),
        3 => Some("TRIPLE"),
        _ => Some("TETRIS"),
    };
    let mut labels = Vec::new();
    if result.perfect_clear {
        labels.push("PERFECT CLEAR".to_owned());
    }
    match (result.spin, lines) {
        (true, Some(lines)) => labels.push(format!("{:?}-SPIN {lines}", locked.mino.kind())),
        (true, None) => labels.push(format!("{:?}-SPIN", locked.mino.kind())),
        (false, Some(lines)) => labels.push(lines.to_owned()),
        (false, None) => {}
    }
    if result.back_to_back {
        labels.push("BACK-TO-BACK".to_owned());
    }
    if result.ren >= 1 {
        labels.push(format!("REN {}", result.ren));
    }
    labels
}

/// 結果を、UI の文字で出す。しばらく保ってから、薄くなって消える。
pub fn result_system(
    mut commands: Commands,
    mut locked: MessageReader<Locked>,
    log: Single<Entity, With<ResultLog>>,
) {
    for locked in locked.read() {
        for label in labels(locked) {
            commands.entity(*log).with_child((
                Text::new(label),
                TextFont::from_font_size(FontSize::Px(RESULT_FONT)),
                TextColor(RESULT_COLOR),
                Lifetime::new(RESULT_SECONDS),
                Fade::new(1.0, RESULT_HOLD),
            ));
        }
    }
}

/// 各列の一番上のマス(`cells` は着地した位置)から、`jump` だけ上までの残像を出し、`Trauma` を足す。
fn spawn_trail(
    commands: &mut Commands,
    config: &BoardConfig,
    trauma: &mut Trauma,
    cells: &[Index],
    color: Color,
    jump: Vec2,
) {
    trauma.add(HARD_DROP_TRAUMA);
    let mut tops = BTreeMap::new();
    for cell in cells {
        tops.entry(cell.j)
            .and_modify(|i: &mut i32| *i = (*i).min(cell.i))
            .or_insert(cell.i);
    }
    for (j, i) in tops {
        let new = cell_center(config, Index { i, j });
        let old = new - jump;
        commands.spawn((
            Sprite::from_color(
                color.with_alpha(TRAIL_ALPHA),
                Vec2::new(CELL, old.y - new.y + CELL),
            ),
            Transform::from_translation(((old + new) / 2.0).extend(Z_TRAIL)),
            Lifetime::new(TRAIL_SECONDS),
            Fade::new(TRAIL_ALPHA, 0.0),
        ));
    }
}

/// 真下への大きな落下(`TRAIL_MIN` 以上、ほぼ真下)か。`jump` は (着地 - 元) の位置。
fn is_drop(jump: Vec2) -> bool {
    jump.y <= -TRAIL_MIN && jump.x.abs() < CELL / 2.0
}

/// 操作中のミノが、1フレームで真下に大きく落ちたとき(ハードドロップ、無限ソフトドロップ)、残像を出す。
/// - 固定されずに目標が飛んだ(`Smooth` の `previous` から `target`)とき。
/// - ハードドロップのように、同じ更新で固定された(Entity はもうない)ときは、`Locked` のミノの位置と、
///   前の更新で見ていた操作中のミノの位置(`last`)の差。
pub fn trail_system(
    mut commands: Commands,
    mut locked: MessageReader<Locked>,
    config: Res<BoardConfig>,
    minos: Query<(Ref<Smooth>, &Mino, &Display)>,
    mut trauma: Single<&mut Trauma>,
    mut last: Local<Option<Vec2>>,
) {
    for locked in locked.read() {
        let landed = cell_center(&config, locked.mino.index());
        if let Some(from) = *last
            && is_drop(landed - from)
        {
            let color = Display::from(locked.mino.kind()).0;
            spawn_trail(
                &mut commands,
                &config,
                &mut trauma,
                &locked.cells,
                color,
                landed - from,
            );
        }
        *last = None;
    }
    for (smooth, mino, display) in &minos {
        if !matches!(mino.state(), MinoState::Move { .. }) {
            continue;
        }
        let jump = (smooth.target() - smooth.previous()).truncate();
        if smooth.is_changed() && is_drop(jump) {
            spawn_trail(
                &mut commands,
                &config,
                &mut trauma,
                &mino.cells(),
                display.0,
                jump,
            );
        }
        *last = Some(smooth.target().truncate());
    }
}
