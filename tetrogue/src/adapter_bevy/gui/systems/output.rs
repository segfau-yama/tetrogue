//! 見た目の定数と、`Index` から world 座標を求める式は、この先頭にまとめる。world は、盤面の中心が原点、x は右が正、y は上が正。
//! 画面全体(設計解像度)は `design_size`。カメラはこの大きさが収まるように拡縮し、UI も同じ倍率にそろえる。
//! 複数のファイルで使うようになったら、切り出す。
use crate::adapter_bevy::core::components::GameOver;
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::board::{Board, GARBAGE};
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind, MinoState};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::gui::components::Smooth;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::window::PrimaryWindow;
use num_complex::Complex;

/// 盤面の1マスの大きさ。
pub const CELL: f32 = 80.0;
/// HOLD / NEXT の小さなミノの1マスの大きさ。
pub const MINI_CELL: f32 = 40.0;
/// HOLD / NEXT の枠の幅。
pub const PANEL: f32 = 400.0;
/// 盤面と枠の間、画面の端との間の余白。
pub const GAP: f32 = 40.0;
/// 枠の見出しの帯の高さ(UI)。
pub const HEADER: f32 = 56.0;
/// HOLD の枠のミノを置く部分の高さ。
const HOLD_BODY: f32 = 200.0;
/// NEXT の1つ分の高さ。
const SLOT: f32 = 120.0;
/// 見出しと得点の文字の大きさ。
pub const FONT: f32 = 40.0;
/// ゲームオーバーの文字の大きさ。
pub const GAME_OVER_FONT: f32 = 80.0;

/// 重なりの順番(`Transform` の z)。大きいほど手前。
pub const Z_PANEL: f32 = 1.0;
pub const Z_BLOCK: f32 = 3.0;
pub const Z_ACTIVE: f32 = 5.0;

pub const BACKGROUND: Color = Color::BLACK;
/// 盤面と枠の地の色。
pub const PANEL_COLOR: Color = Color::srgb(0.02, 0.02, 0.03);
/// 見出しの帯の色。
pub const HEADER_COLOR: Color = Color::srgb(0.12, 0.14, 0.22);
/// ゲームオーバーの覆いの色。
pub const SHADE_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
/// 使用済みのホールドに掛ける明るさの倍率。
pub const DIM: f32 = 0.35;

/// 盤面(見える行だけ)の大きさ。
pub fn board_size(config: &BoardConfig) -> Vec2 {
    Vec2::new(config.width as f32, config.visible_rows as f32) * CELL
}

/// 設計解像度。盤面、左右の枠、余白を含む全体の大きさ。
pub fn design_size(config: &BoardConfig) -> Vec2 {
    let size = board_size(config);
    Vec2::new(size.x + 2.0 * (PANEL + 2.0 * GAP), size.y + 2.0 * GAP)
}

/// 盤面のマス `index`(隠し行を含む行番号)の中心。隠し行のマスは、盤面の上にはみ出した位置になる。
pub fn cell_center(config: &BoardConfig, index: Index) -> Vec2 {
    let size = board_size(config);
    let row = index.i - config.hidden_rows as i32;
    Vec2::new(
        (index.j as f32 + 0.5) * CELL - size.x / 2.0,
        size.y / 2.0 - (row as f32 + 0.5) * CELL,
    )
}

/// HOLD 枠の(中心、大きさ)。盤面の左で、上端をそろえる。
pub fn hold_panel(config: &BoardConfig) -> (Vec2, Vec2) {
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
pub fn next_panel(config: &BoardConfig) -> (Vec2, Vec2) {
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

/// HOLD のミノの中心。
pub fn hold_slot(config: &BoardConfig) -> Vec2 {
    let (center, _) = hold_panel(config);
    center - Vec2::new(0.0, HEADER / 2.0)
}

/// NEXT の、順番 `count`(0 が次)のミノの中心。
pub fn next_slot(config: &BoardConfig, count: u32) -> Vec2 {
    let (center, size) = next_panel(config);
    center + Vec2::new(0.0, size.y / 2.0 - HEADER - (count as f32 + 0.5) * SLOT)
}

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

/// 盤面の親。盤面の地とセルの親になる。後で、揺れをこの Entity の `Transform` で表す。
#[derive(Component)]
pub struct Field;

/// 盤面の1マス。起動時に、見える行ぶんを作る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    index: Index,
}

impl Cell {
    pub fn new(index: Index) -> Self {
        Self { index }
    }

    /// 盤面上の座標(隠し行を含む行番号)。
    pub fn index(&self) -> Index {
        self.index
    }
}

/// 得点の数字の文字(UI)。
#[derive(Component)]
pub struct ScoreText;

/// ゲームオーバーの覆い(UI)。起動時は非表示。
#[derive(Component)]
pub struct GameOverCover;

/// 起動時に、カメラ、盤面の親とセル、HOLD・NEXT の枠、HUD(UI)を作る。
/// カメラは設計解像度が収まるように拡縮する。UI は、同じ大きさの `Node`(設計解像度)の中に並べ、
/// `ui_scale_system` が `UiScale` を同じ倍率にするので、world と UI の位置は、ウィンドウの大きさによらずそろう。
pub fn setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    let design = design_size(&config);
    commands.insert_resource(ClearColor(BACKGROUND));
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: design.x,
                min_height: design.y,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));

    commands
        .spawn((Field, Transform::default(), Visibility::default()))
        .with_children(|field| {
            field.spawn((
                Sprite::from_color(PANEL_COLOR, board_size(&config)),
                Transform::from_xyz(0.0, 0.0, Z_PANEL),
            ));
            // 見える行だけ。隠し行のセルは作らない。
            for i in config.hidden_rows..config.hidden_rows + config.visible_rows {
                for j in 0..config.width {
                    let index = Index {
                        i: i as i32,
                        j: j as i32,
                    };
                    field.spawn((
                        Cell::new(index),
                        Sprite::from_color(Color::NONE, Vec2::splat(CELL)),
                        Transform::from_translation(cell_center(&config, index).extend(Z_BLOCK)),
                    ));
                }
            }
        });
    // 枠の地。ミノは world なので、地も world に置き、見出しの帯(UI)がその上に重なる。
    for (center, size) in [hold_panel(&config), next_panel(&config)] {
        commands.spawn((
            Sprite::from_color(PANEL_COLOR, size),
            Transform::from_translation(center.extend(Z_PANEL)),
        ));
    }

    // 設計解像度の `Node` を画面の中央に置き、その中に、world の座標を左上原点に直して並べる。
    let top_left = |center: Vec2, size: Vec2| {
        Vec2::new(
            center.x - size.x / 2.0 + design.x / 2.0,
            design.y / 2.0 - (center.y + size.y / 2.0),
        )
    };
    let font = |size: f32| TextFont::from_font_size(FontSize::Px(size));
    let board = board_size(&config);
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Px(design.x),
                height: Val::Px(design.y),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|stage| {
                for (label, (center, size)) in
                    [("HOLD", hold_panel(&config)), ("NEXT", next_panel(&config))]
                {
                    let at = top_left(center, size);
                    stage
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(at.x),
                                top: Val::Px(at.y),
                                width: Val::Px(PANEL),
                                height: Val::Px(HEADER),
                                padding: UiRect::left(Val::Px(20.0)),
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(HEADER_COLOR),
                        ))
                        .with_child((Text::new(label), font(FONT), TextShadow::default()));
                }

                // 得点。盤面の右下。
                stage
                    .spawn(Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(board.x / 2.0 + GAP + design.x / 2.0),
                        bottom: Val::Px(GAP),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|score| {
                        score.spawn((Text::new("SCORE"), font(FONT), TextShadow::default()));
                        score.spawn((
                            ScoreText,
                            Text::new("0"),
                            font(FONT * 1.5),
                            TextShadow::default(),
                        ));
                    });

                // ゲームオーバーの覆い。盤面を暗くして、文字を出す。
                let at = top_left(Vec2::ZERO, board);
                stage
                    .spawn((
                        GameOverCover,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(at.x),
                            top: Val::Px(at.y),
                            width: Val::Px(board.x),
                            height: Val::Px(board.y),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(SHADE_COLOR),
                        Visibility::Hidden,
                    ))
                    .with_child((
                        Text::new("GAME OVER"),
                        font(GAME_OVER_FONT),
                        TextShadow::default(),
                    ));
            });
        });
}

/// ウィンドウの大きさが変わったとき、UI の倍率を、カメラの拡縮(`AutoMin`)と同じにする。
/// ウィンドウの論理サイズが設計解像度の何倍かで、狭い方に合わせる。
pub fn ui_scale_system(
    windows: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    config: Res<BoardConfig>,
    mut ui_scale: ResMut<UiScale>,
) {
    if let Ok(window) = windows.single() {
        let design = design_size(&config);
        let scale = (window.width() / design.x).min(window.height() / design.y);
        if ui_scale.0 != scale {
            ui_scale.0 = scale;
        }
    }
}

/// 盤面が変わったとき、セルの色を更新する。変わらないセルは触らない。
pub fn board_system(board: Query<&Board, Changed<Board>>, mut cells: Query<(&Cell, &mut Sprite)>) {
    let Ok(board) = board.single() else {
        return;
    };
    for (cell, mut sprite) in &mut cells {
        let index = cell.index();
        let color = Display::from(board.rows()[index.i as usize][index.j as usize]).0;
        if sprite.color != color {
            sprite.color = color;
        }
    }
}

/// 追加された `Mino` の Entity に、種類の `Display` と、4マスぶんの子のスプライトを付ける。
/// 形と位置は `mino_system` が決める。
pub fn spawn_system(mut commands: Commands, minos: Query<(Entity, &Mino), Added<Mino>>) {
    for (entity, mino) in &minos {
        let display = Display::from(mino.kind());
        commands
            .entity(entity)
            .insert((
                display,
                Smooth::new(Vec3::ZERO),
                Transform::default(),
                Visibility::default(),
            ))
            .with_children(|parent| {
                for _ in 0..4 {
                    parent.spawn(Sprite::from_color(display.0, Vec2::splat(CELL)));
                }
            });
    }
}

/// `Mino` が変わったとき、状態に応じた目標の位置(`Smooth`)と大きさ、子のスプライトの位置と色を更新する。
/// 操作中は盤面の位置、Hold は HOLD の枠、Next は順番の位置。出現した直後は、目標に直接置く。
/// 隠し行にあるマスと、`next_visible_count` より後の Next は、表示しない。
pub fn mino_system(
    config: Res<BoardConfig>,
    mut minos: Query<
        (
            &Mino,
            &Display,
            &mut Smooth,
            &mut Transform,
            &mut Visibility,
            &Children,
        ),
        Changed<Mino>,
    >,
    mut blocks: Query<(&mut Transform, &mut Sprite, &mut Visibility), Without<Mino>>,
) {
    for (mino, display, mut smooth, mut transform, mut visibility, children) in &mut minos {
        // 形の左上のマスからの、4マスの位置(world の向き)。
        let index = mino.index();
        let cells = mino.cells();
        let offsets = cells
            .iter()
            .map(|cell| Vec2::new((cell.j - index.j) as f32, (index.i - cell.i) as f32) * CELL)
            .collect::<Vec<_>>();
        let min = offsets.iter().fold(Vec2::MAX, |a, &b| a.min(b));
        let max = offsets.iter().fold(Vec2::MIN, |a, &b| a.max(b));
        let center = (min + max) / 2.0;

        let (target, scale, visible, color) = match mino.state() {
            MinoState::Move { .. } => (
                cell_center(&config, index).extend(Z_ACTIVE),
                1.0,
                true,
                display.0,
            ),
            MinoState::Hold { locked } => {
                let scale = MINI_CELL / CELL;
                (
                    (hold_slot(&config) - center * scale).extend(Z_BLOCK),
                    scale,
                    true,
                    if locked {
                        let c = display.0.to_srgba();
                        Color::srgba(c.red * DIM, c.green * DIM, c.blue * DIM, c.alpha)
                    } else {
                        display.0
                    },
                )
            }
            MinoState::Next { count } => {
                let scale = MINI_CELL / CELL;
                (
                    (next_slot(&config, count) - center * scale).extend(Z_BLOCK),
                    scale,
                    (count as usize) < config.next_visible_count,
                    display.0,
                )
            }
        };
        if smooth.is_added() {
            transform.translation = target;
        }
        smooth.set_if_neq(Smooth::new(target));
        transform.scale = Vec3::new(scale, scale, 1.0);
        let shown = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(shown);

        for ((child, offset), cell) in children.iter().zip(offsets).zip(cells) {
            let Ok((mut block_transform, mut sprite, mut block_visibility)) = blocks.get_mut(child)
            else {
                continue;
            };
            block_transform.translation = offset.extend(0.0);
            if sprite.color != color {
                sprite.color = color;
            }
            // 操作中のミノの、盤面の上にはみ出した(隠し行の)マスは描かない。
            let hidden = matches!(mino.state(), MinoState::Move { .. })
                && cell.i < config.hidden_rows as i32;
            block_visibility.set_if_neq(if hidden {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }
}

/// 得点が変わったとき、得点の文字を更新する。
pub fn score_system(
    score_board: Query<&ScoreBoard, Changed<ScoreBoard>>,
    mut text: Single<&mut Text, With<ScoreText>>,
) {
    if let Ok(score_board) = score_board.single() {
        text.0 = score_board.score().to_string();
    }
}

/// `GameOver` が付いたとき、ゲームオーバーの覆いを表示する。
pub fn game_over_system(
    added: Query<(), Added<GameOver>>,
    mut cover: Single<&mut Visibility, With<GameOverCover>>,
) {
    if !added.is_empty() {
        **cover = Visibility::Inherited;
    }
}
