//! 起動時の組み立て。作るものごとに、小さな Startup system に分ける(`Plugin` が1つの組にして登録する)。
//! world は `Sprite`、HUD は Bevy UI。UI は、設計解像度と同じ大きさの `Node` の中に並べ、
//! `ui_scale_system` が `UiScale` をカメラの拡縮と同じにするので、world と UI の位置は、ウィンドウの大きさによらずそろう。
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::mino::Index;
use crate::adapter_bevy::gui::components::{
    Cell, Field, GameOverCover, Ghost, ResultLog, ScoreText, Trauma,
};
use crate::adapter_bevy::gui::style::*;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::text::FontSize;

/// カメラ。設計解像度が収まるように拡縮する(`AutoMin`)。揺れ(`Trauma`)は、このカメラの `Transform` で表す。
pub fn camera_setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    let design = design_size(&config);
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
}

/// 盤面の親(`Field`)と、盤面の地、見える行ぶんのセル。
pub fn field_setup_system(mut commands: Commands, config: Res<BoardConfig>) {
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
}

/// HOLD・NEXT の枠の地。ミノは world なので、地も world に置き、見出しの帯(UI)がその上に重なる。
pub fn panel_setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    for (center, size) in [hold_panel(&config), next_panel(&config)] {
        commands.spawn((
            Sprite::from_color(PANEL_COLOR, size),
            Transform::from_translation(center.extend(Z_PANEL)),
        ));
    }
}

/// HUD(UI)。HOLD・NEXT の見出しの帯、得点、結果の文字の枠(`ResultLog`)、ゲームオーバーの覆い(起動時は非表示)。
pub fn hud_setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    let design = design_size(&config);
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
                                padding: UiRect::left(Val::Px(HEADER_PADDING)),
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
                            font(SCORE_FONT),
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

/// ゴースト。4マスぶんの子のスプライトを持つ。位置と色は `ghost_system` が決める。
pub fn ghost_setup_system(mut commands: Commands) {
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
