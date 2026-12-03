//! 描画の同期(状態を持続する Entity に反映する)。起動時の作成、盤面・ミノ・得点・ゲームオーバー。
use crate::adapter_bevy::core::components::GameOver;
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::board::{Board, GARBAGE};
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind, MinoState};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::gui::components::{Smooth, Trauma};
use crate::adapter_bevy::gui::style::*;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::window::PrimaryWindow;
use num_complex::Complex;
use std::time::Duration;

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

/// 結果の文字(UI)を並べる枠。`result_system` が、一時的な文字をこの子に出す。
#[derive(Component)]
pub struct ResultLog;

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
        Trauma::default(),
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

                // 結果の文字を出す枠。HOLD の枠の下。
                let (hold_center, hold_size) = hold_panel(&config);
                let at = top_left(
                    hold_center - Vec2::new(0.0, hold_size.y / 2.0 + GAP),
                    Vec2::new(PANEL, 0.0),
                );
                stage.spawn((
                    ResultLog,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(at.x),
                        top: Val::Px(at.y),
                        width: Val::Px(PANEL),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                ));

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

/// 最後に反映した `Mino`(ロックダウンの残りと接地のタイマーを除く)。`mino_system` が、見た目に関わる変化だけを処理するために使う。
#[derive(Component)]
pub struct Look(Option<Mino>);

/// 追加された `Mino` の Entity に、種類の `Display` と、4マスぶんの子のスプライトを付ける。
/// 形と位置は `mino_system` が決める。
pub fn spawn_system(mut commands: Commands, minos: Query<(Entity, &Mino), Added<Mino>>) {
    for (entity, mino) in &minos {
        let display = Display::from(mino.kind());
        commands
            .entity(entity)
            .insert((
                display,
                Smooth::new(Vec3::ZERO, 1.0),
                Look(None),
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
            &mut Look,
            &mut Transform,
            &mut Visibility,
            &Children,
        ),
        Changed<Mino>,
    >,
    mut blocks: Query<(&mut Transform, &mut Sprite, &mut Visibility), Without<Mino>>,
) {
    for (mino, display, mut smooth, mut look, mut transform, mut visibility, children) in &mut minos
    {
        // 接地中は、ロックダウンのタイマーで毎フレーム変わる。見た目に関わらない変化は、処理しない。
        let key = Mino::new(
            mino.kind(),
            mino.index(),
            mino.direction(),
            match mino.state() {
                MinoState::Move { .. } => MinoState::Move {
                    count: 0,
                    timer: Duration::ZERO,
                    last_rotation: None,
                },
                state => state,
            },
        );
        if look.0 == Some(key) {
            continue;
        }
        look.0 = Some(key);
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
        let shown = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        // 出現した直後と、見えない状態から見える状態になったとき(Next の6個目など)は、目標に直接置く。
        let scale3 = Vec3::new(scale, scale, 1.0);
        if smooth.is_added() || *visibility == Visibility::Hidden {
            transform.translation = target;
            transform.scale = scale3;
            *smooth = Smooth::new(target, scale);
        } else {
            let next = smooth.retargeted(target, scale);
            smooth.set_if_neq(next);
        }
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
