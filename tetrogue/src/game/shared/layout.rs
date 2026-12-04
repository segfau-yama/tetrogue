//! 画面の配置の計算。設計解像度、左右の領域、盤面の位置と大きさ、枠の位置、セルの中心座標を求める式と、
//! 複数の関心事の `view.rs` で使う値(セルの大きさ、重なりの順、枠の色)を置く。カメラ、`UiScale`、文字のフォント(`text_font`、`install_font`)もここ。
//! world は、画面の中心が原点、x は右が正、y は上が正。戦闘画面の文字は `Text2d`(world)。UI(Bevy UI)は、同じ座標で `ui_node` に渡す。
//! カメラは設計解像度が収まるように拡縮し、`UiScale` も同じ倍率にそろえるので、world と UI の位置は、ウィンドウの大きさによらずそろう。
//! 画面は 16:9。左半分が自分の領域(被弾予定のゲージ、盤面、HOLD と NEXT の枠、統計、SCORE)、右半分が敵の領域。上端に、FLOOR の帯。
use crate::game::core::models::mino::Index;
use crate::game::shared::component::BoardSize;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::window::PrimaryWindow;

/// 設計解像度(16:9)。
pub const DESIGN: Vec2 = Vec2::new(1920.0, 1080.0);
/// メニューで選んでいる項目と、ほかの項目の文字の色(タイトル、レリック獲得)。
pub const SELECTED_COLOR: Color = Color::srgb(1.0, 0.9, 0.3);
pub const NORMAL_COLOR: Color = Color::srgb(0.6, 0.62, 0.7);
/// 上端の帯(FLOOR)の高さ。`run` と `relic` で使う。
pub const BANNER_HEIGHT: f32 = 60.0;
/// 盤面の1マスの大きさ。
pub const CELL: f32 = 44.0;
/// 盤面の中心。画面の左半分(自分の領域)の中央に置く。
pub const BOARD_CENTER: Vec2 = Vec2::new(-440.0, 0.0);
/// 敵の領域(右半分)の枠の(中心、大きさ)。上から、攻撃バー、敵の見た目、HP バー(`enemy/view.rs`)。
pub const ENEMY_PANEL: (Vec2, Vec2) = (Vec2::new(480.0, 0.0), Vec2::new(840.0, 880.0));
/// HOLD / NEXT の枠の幅。
pub const SIDE_PANEL: f32 = 200.0;
/// 盤面と枠の間の余白。
pub const GAP: f32 = 20.0;
/// 被弾予定のゲージ(`battle/view.rs`)の幅と、盤面の外枠からの間隔。
pub const GAUGE_WIDTH: f32 = 20.0;
pub const GAUGE_GAP: f32 = 10.0;
/// 盤面の左で、外枠とゲージがふさぐ幅。HOLD の枠は、その左に置く。
pub const GAUGE_SPACE: f32 = FRAME_THICKNESS + GAUGE_GAP + GAUGE_WIDTH;
/// HOLD / NEXT の枠の見出しの帯の高さ、色、文字の大きさ、左の余白。
pub const HEADER: f32 = 44.0;
pub const HEADER_COLOR: Color = Color::srgb(0.12, 0.14, 0.22);
pub const FONT: f32 = 30.0;
pub const HEADER_PADDING: f32 = 14.0;
/// HOLD / NEXT の枠の中の、小さなミノの1マスの大きさ。
pub const MINI_CELL: f32 = 22.0;

/// 重なりの順番(`Transform` の z)。大きいほど手前。
/// 地 < グリッド・枠 < 固定ブロック < ゴースト < 操作中のミノ < 敗北の覆い。文字は、載せる Entity の子(z > 0)に置く。
pub const Z_PANEL: f32 = 1.0;
pub const Z_GRID: f32 = 2.0;
pub const Z_BLOCK: f32 = 3.0;
pub const Z_GHOST: f32 = 4.0;
pub const Z_ACTIVE: f32 = 5.0;
/// 敗北の覆い。盤面のすべてより手前。
pub const Z_COVER: f32 = 6.0;
/// 文字の、親の Entity からの高さ(子の `Transform` の z)。親の子の図形(枠、バー、バーの中身。最大で `Z_GRID - Z_PANEL + 1.0`)より手前に出す。
pub const Z_TEXT: f32 = 3.0;

/// 盤面と枠の地の色。黒い背景の上で、範囲が分かる程度の暗い色。
pub const PANEL_COLOR: Color = Color::srgb(0.04, 0.04, 0.06);
/// 外枠の太さと色。
pub const FRAME_THICKNESS: f32 = 4.0;
pub const FRAME_COLOR: Color = Color::srgba(0.75, 0.82, 1.0, 0.9);

/// 盤面(見える行だけ)の大きさ。
pub fn board_size(size: &BoardSize) -> Vec2 {
    Vec2::new(size.width() as f32, size.visible_rows() as f32) * CELL
}

/// 盤面のマス `index`(隠し行を含む行番号)の中心。隠し行のマスは、盤面の上にはみ出した位置になる。
pub fn cell_center(board: &BoardSize, index: Index) -> Vec2 {
    let size = board_size(board);
    let row = index.i - board.hidden_rows() as i32;
    BOARD_CENTER
        + Vec2::new(
            (index.j as f32 + 0.5) * CELL - size.x / 2.0,
            size.y / 2.0 - (row as f32 + 0.5) * CELL,
        )
}

/// 盤面の右の枠の(中心、大きさ)。盤面の上端に、枠の上端をそろえる。
pub fn right_panel(board: &BoardSize, height: f32) -> (Vec2, Vec2) {
    let size = board_size(board);
    let panel = Vec2::new(SIDE_PANEL, height);
    (
        BOARD_CENTER
            + Vec2::new(
                size.x / 2.0 + GAP + SIDE_PANEL / 2.0,
                size.y / 2.0 - panel.y / 2.0,
            ),
        panel,
    )
}

/// 盤面の左の枠(HOLD)の(中心、大きさ)。盤面の上端に、枠の上端をそろえる。被弾予定のゲージの左に置く。
pub fn left_panel(board: &BoardSize, height: f32) -> (Vec2, Vec2) {
    let size = board_size(board);
    let panel = Vec2::new(SIDE_PANEL, height);
    (
        BOARD_CENTER
            + Vec2::new(
                -(size.x / 2.0 + GAUGE_SPACE + GAP + SIDE_PANEL / 2.0),
                size.y / 2.0 - panel.y / 2.0,
            ),
        panel,
    )
}

/// 外枠の4辺(中心、大きさ)。`size` の矩形の外側に、`FRAME_THICKNESS` の太さで囲む。
pub fn frame_bars(size: Vec2) -> [(Vec2, Vec2); 4] {
    let t = FRAME_THICKNESS;
    [
        (
            Vec2::new(0.0, (size.y + t) / 2.0),
            Vec2::new(size.x + 2.0 * t, t),
        ),
        (
            Vec2::new(0.0, -(size.y + t) / 2.0),
            Vec2::new(size.x + 2.0 * t, t),
        ),
        (Vec2::new(-(size.x + t) / 2.0, 0.0), Vec2::new(t, size.y)),
        (Vec2::new((size.x + t) / 2.0, 0.0), Vec2::new(t, size.y)),
    ]
}

/// world の座標(`center`、`size`)に置く、UI の `Node`。画面の中央を基準に、絶対位置で置く。
pub fn ui_node(center: Vec2, size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(50.0),
        top: Val::Percent(50.0),
        margin: UiRect {
            left: Val::Px(center.x - size.x / 2.0),
            top: Val::Px(-(center.y + size.y / 2.0)),
            ..default()
        },
        width: Val::Px(size.x),
        height: Val::Px(size.y),
        ..default()
    }
}

/// カメラ。設計解像度が収まるように拡縮する(`AutoMin`)。
pub fn camera_setup_system(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: DESIGN.x,
                min_height: DESIGN.y,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// ウィンドウの大きさが変わったとき、UI の倍率を、カメラの拡縮(`AutoMin`)と同じにする。
/// ウィンドウの論理サイズが設計解像度の何倍かで、狭い方に合わせる。
pub fn ui_scale_system(
    windows: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    mut ui_scale: ResMut<UiScale>,
) {
    if let Ok(window) = windows.single() {
        let scale = (window.width() / DESIGN.x).min(window.height() / DESIGN.y);
        if ui_scale.0 != scale {
            ui_scale.0 = scale;
        }
    }
}

/// 文字の `TextFont`。フォントは、既定のフォントを日本語の Noto Sans JP に差し替えてあるので(`install_font`)、大きさだけを決める。
pub fn text_font(size: f32) -> TextFont {
    TextFont::from_font_size(FontSize::Px(size))
}

/// 既定のフォントを、日本語を含む Noto Sans JP(SIL OFL。ライセンスは `assets/fonts/OFL.txt`)に差し替える。
/// `bevy_text` が既定のフォントを登録するのと同じ方法。`Plugin::build` で呼ぶ(初期 State の `OnEnter` は `Startup` より先に動くので、画面が読む前に済ませる)。
/// サブセットの作り方は `assets/fonts/README.md`。
pub fn install_font(fonts: &mut Assets<Font>) {
    let font = Font::from_bytes(include_bytes!("../../../assets/fonts/NotoSansJP.ttf").to_vec());
    fonts
        .insert(AssetId::default(), font)
        .expect("既定のフォントの差し替えに失敗した");
}
