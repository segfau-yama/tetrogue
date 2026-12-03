use crate::adapter_bevy::core::components::GameOver;
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::board::{Board, GARBAGE};
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind, MinoState};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::text::FontSize;
use num_complex::Complex;
use std::collections::BTreeMap;

/// 盤面の1マスの大きさ(ワールド座標)。
const CELL: f32 = 80.0;
/// HOLD / NEXT の小さなミノの1マスの大きさ。
const MINI_CELL: f32 = 40.0;
/// HOLD / NEXT の枠の幅。
const PANEL: f32 = 400.0;
/// 盤面と枠の間、画面の端との間の余白。
const GAP: f32 = 40.0;
/// 見出しの高さ(HOLD / NEXT の枠の上端から、ミノを置く部分まで)。
const HEADER: f32 = 56.0;
/// HOLD の枠のミノを置く部分の高さ。
const HOLD_BODY: f32 = 200.0;
/// NEXT の1つ分の高さ。
const SLOT: f32 = 120.0;
/// 見出しと得点の文字の大きさ。
const FONT: f32 = 40.0;
/// ゲームオーバーの文字の大きさ。
const GAME_OVER_FONT: f32 = 80.0;

/// 重なりの順番(`Transform` の z)。大きいほど手前。
const Z_PANEL: f32 = 1.0;
const Z_BLOCK: f32 = 3.0;
const Z_ACTIVE: f32 = 5.0;
const Z_SHADE: f32 = 6.0;
const Z_TEXT: f32 = 7.0;

/// 画面での見た目。ブロックの色を持つ。`Mino` と同じ Entity に付けて、描画に使う。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Display(pub Color);

/// ミノの種類の色。
impl From<MinoKind> for Display {
    fn from(kind: MinoKind) -> Self {
        Self(match kind {
            MinoKind::I => Color::srgb_u8(0x42, 0xaf, 0xe1),
            MinoKind::O => Color::srgb_u8(0xf7, 0xd3, 0x08),
            MinoKind::T => Color::srgb_u8(0xb9, 0x4b, 0xc6),
            MinoKind::S => Color::srgb_u8(0x66, 0xc6, 0x5c),
            MinoKind::Z => Color::srgb_u8(0xef, 0x62, 0x4d),
            MinoKind::J => Color::srgb_u8(0x11, 0x65, 0xb5),
            MinoKind::L => Color::srgb_u8(0xef, 0x95, 0x35),
        })
    }
}

/// 盤面のセル(実部が 0 なら空きで透明、`GARBAGE` ならせり上がりの灰色、それ以外は `MinoKind::id` の色)の色にする。
/// 知らない値は、せり上がりと同じ灰色にする。
impl From<Complex<i32>> for Display {
    fn from(cell: Complex<i32>) -> Self {
        let garbage = Self(Color::srgb(0.5, 0.5, 0.5));
        match cell.re {
            0 => Self(Color::NONE),
            GARBAGE => garbage,
            id => MinoKind::from_id(id).map_or(garbage, Self::from),
        }
    }
}

/// 描く1つの物。矩形か文字。前に描いたものと比べて、変わったときだけ描き直す。
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    shape: Shape,
    center: Vec2,
    z: f32,
    color: Color,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Rect(Vec2),
    Text {
        text: String,
        size: f32,
        anchor: Anchor,
    },
}

/// 描いた物の印。描き直すときに消す。
#[derive(Component)]
pub struct Drawn;

fn rect(color: Color, size: Vec2, center: Vec2, z: f32) -> Block {
    Block {
        shape: Shape::Rect(size),
        center,
        z,
        color,
    }
}

fn text(text: impl Into<String>, size: f32, anchor: Anchor, at: Vec2) -> Block {
    Block {
        shape: Shape::Text {
            text: text.into(),
            size,
            anchor,
        },
        center: at,
        z: Z_TEXT,
        color: Color::WHITE,
    }
}

/// 盤面の大きさ(ワールド座標)。
fn board_size(config: &BoardConfig) -> Vec2 {
    Vec2::new(config.width as f32, config.visible_rows as f32) * CELL
}

/// 盤面のマス `index` の中心。盤面の中心が原点で、y は上が正。隠し行のマスは `None`。
fn cell_center(config: &BoardConfig, index: Index) -> Option<Vec2> {
    let row = index.i - config.hidden_rows as i32;
    (row >= 0).then(|| {
        let size = board_size(config);
        Vec2::new(
            (index.j as f32 + 0.5) * CELL - size.x / 2.0,
            size.y / 2.0 - (row as f32 + 0.5) * CELL,
        )
    })
}

/// HOLD 枠の(中心、大きさ)。盤面の左で、上端をそろえる。
fn hold_panel(config: &BoardConfig) -> (Vec2, Vec2) {
    let size = board_size(config);
    let panel = Vec2::new(PANEL, HEADER + HOLD_BODY);
    (
        Vec2::new(
            -(size.x / 2.0 + GAP + PANEL / 2.0),
            size.y / 2.0 - panel.y / 2.0,
        ),
        panel,
    )
}

/// NEXT 枠の(中心、大きさ)。盤面の右で、上端をそろえる。
fn next_panel(config: &BoardConfig) -> (Vec2, Vec2) {
    let size = board_size(config);
    let panel = Vec2::new(PANEL, HEADER + config.next_visible_count as f32 * SLOT);
    (
        Vec2::new(
            size.x / 2.0 + GAP + PANEL / 2.0,
            size.y / 2.0 - panel.y / 2.0,
        ),
        panel,
    )
}

/// 北向きのミノの4マスの、形全体の中心からの位置(単位はマス、y は上が正)。
fn mini_offsets(kind: MinoKind) -> Vec<Vec2> {
    let cells: Vec<(usize, usize)> = kind
        .shape()
        .iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter()
                .enumerate()
                .filter(|&(_, &filled)| filled == 1)
                .map(move |(col, _)| (row, col))
        })
        .collect();
    let rows = cells.iter().map(|&(row, _)| row as f32);
    let cols = cells.iter().map(|&(_, col)| col as f32);
    let center = Vec2::new(
        (cols.clone().fold(f32::MAX, f32::min) + cols.fold(f32::MIN, f32::max)) / 2.0,
        (rows.clone().fold(f32::MAX, f32::min) + rows.fold(f32::MIN, f32::max)) / 2.0,
    );
    cells
        .into_iter()
        .map(|(row, col)| Vec2::new(col as f32 - center.x, center.y - row as f32))
        .collect()
}

/// 使用済みのホールドに使う、暗くした色。
fn dimmed(color: Color) -> Color {
    let c = color.to_srgba();
    Color::srgba(c.red * 0.35, c.green * 0.35, c.blue * 0.35, c.alpha)
}

/// 画面に描く物を作る。盤面、操作中のミノ、HOLD、NEXT、得点、ゲームオーバー。
/// `minos` は、操作中のミノ、Next、Hold を、`Display` と組にしたもの。操作中のミノは盤面に重ねて描き、`board` は変更しない。
fn scene(
    config: &BoardConfig,
    board: &Board,
    score: u64,
    minos: &[(Mino, Display)],
    game_over: bool,
) -> Vec<Block> {
    let panel_color = Color::srgb(0.02, 0.02, 0.03);
    let board_size = board_size(config);
    let mut blocks = vec![rect(panel_color, board_size, Vec2::ZERO, Z_PANEL)];

    // 固定済みのブロック。隠し行は描かない。
    for (i, line) in board.rows().iter().enumerate() {
        for (j, &cell) in line.iter().enumerate() {
            let index = Index {
                i: i as i32,
                j: j as i32,
            };
            if let (true, Some(center)) = (cell.re != 0, cell_center(config, index)) {
                blocks.push(rect(
                    Display::from(cell).0,
                    Vec2::splat(CELL),
                    center,
                    Z_BLOCK,
                ));
            }
        }
    }
    // 操作中のミノ。
    for (mino, display) in minos {
        if matches!(mino.state(), MinoState::Move { .. }) {
            for index in mino.cells() {
                if let Some(center) = cell_center(config, index) {
                    blocks.push(rect(display.0, Vec2::splat(CELL), center, Z_ACTIVE));
                }
            }
        }
    }

    // HOLD。使用済みなら暗くする。
    let (center, size) = hold_panel(config);
    blocks.push(rect(panel_color, size, center, Z_PANEL));
    blocks.push(text(
        "HOLD",
        FONT,
        Anchor::TOP_LEFT,
        center + Vec2::new(-size.x / 2.0 + 20.0, size.y / 2.0 - 8.0),
    ));
    let body = center - Vec2::new(0.0, HEADER / 2.0);
    for (mino, display) in minos {
        if let MinoState::Hold { locked } = mino.state() {
            let color = if locked { dimmed(display.0) } else { display.0 };
            for offset in mini_offsets(mino.kind()) {
                blocks.push(rect(
                    color,
                    Vec2::splat(MINI_CELL),
                    body + offset * MINI_CELL,
                    Z_BLOCK,
                ));
            }
        }
    }

    // NEXT。順番(count)の小さい順に、`next_visible_count` 個だけ縦に並べる。
    let (center, size) = next_panel(config);
    blocks.push(rect(panel_color, size, center, Z_PANEL));
    blocks.push(text(
        "NEXT",
        FONT,
        Anchor::TOP_LEFT,
        center + Vec2::new(-size.x / 2.0 + 20.0, size.y / 2.0 - 8.0),
    ));
    let next = minos
        .iter()
        .filter_map(|(mino, display)| match mino.state() {
            MinoState::Next { count } => Some((count, (mino.kind(), *display))),
            _ => None,
        })
        .collect::<BTreeMap<_, _>>();
    for (slot, (kind, display)) in next
        .into_values()
        .take(config.next_visible_count)
        .enumerate()
    {
        let slot_center =
            center + Vec2::new(0.0, size.y / 2.0 - HEADER - (slot as f32 + 0.5) * SLOT);
        for offset in mini_offsets(kind) {
            blocks.push(rect(
                display.0,
                Vec2::splat(MINI_CELL),
                slot_center + offset * MINI_CELL,
                Z_BLOCK,
            ));
        }
    }

    // 得点。盤面の右下。
    let corner = Vec2::new(board_size.x / 2.0 + GAP, -board_size.y / 2.0);
    blocks.push(text(
        "SCORE",
        FONT,
        Anchor::BOTTOM_LEFT,
        corner + Vec2::new(0.0, FONT * 1.5),
    ));
    blocks.push(text(
        score.to_string(),
        FONT * 1.5,
        Anchor::BOTTOM_LEFT,
        corner,
    ));

    if game_over {
        blocks.push(rect(
            Color::srgba(0.0, 0.0, 0.0, 0.6),
            board_size,
            Vec2::ZERO,
            Z_SHADE,
        ));
        blocks.push(text(
            "GAME OVER",
            GAME_OVER_FONT,
            Anchor::CENTER,
            Vec2::ZERO,
        ));
    }
    blocks
}

/// 起動時に、全体が収まるようにカメラを作る。盤面、左右の枠、余白を含む。
pub fn camera_system(mut commands: Commands, config: Res<BoardConfig>) {
    let size = board_size(&config);
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: size.x + 2.0 * (PANEL + 2.0 * GAP),
                min_height: size.y + 2.0 * GAP,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// 追加された `Mino` の Entity に、その種類の `Display` を付ける。
pub fn display_system(mut commands: Commands, minos: Query<(Entity, &Mino), Added<Mino>>) {
    for (entity, mino) in &minos {
        commands.entity(entity).insert(Display::from(mino.kind()));
    }
}

/// 描く物が前と変わったときだけ、描いた物を消して、描き直す。
/// 接地中は、ロックダウンのタイマーで `Mino` が毎フレーム変わるが、画面は変わらないので、描き直さない。
pub fn output_system(
    mut commands: Commands,
    mut last: Local<Vec<Block>>,
    config: Res<BoardConfig>,
    old: Query<Entity, With<Drawn>>,
    game: Single<(&Board, &ScoreBoard, Has<GameOver>)>,
    minos: Query<(&Mino, &Display)>,
) {
    let (board, score_board, game_over) = *game;
    let minos = minos
        .iter()
        .map(|(mino, display)| (*mino, *display))
        .collect::<Vec<_>>();
    let blocks = scene(&config, board, score_board.score(), &minos, game_over);
    if *last == blocks {
        return;
    }
    old.iter()
        .for_each(|entity| commands.entity(entity).despawn());
    for block in &blocks {
        let transform = Transform::from_translation(block.center.extend(block.z));
        match &block.shape {
            Shape::Rect(size) => {
                commands.spawn((Drawn, Sprite::from_color(block.color, *size), transform));
            }
            Shape::Text { text, size, anchor } => {
                commands.spawn((
                    Drawn,
                    Text2d::new(text.clone()),
                    TextFont::from_font_size(FontSize::Px(*size)),
                    TextColor(block.color),
                    *anchor,
                    transform,
                ));
            }
        }
    }
    *last = blocks;
}
