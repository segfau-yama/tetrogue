use crate::adapter_bevy::gui::view::{FRAME_BORDER, frame_color, frame_quad_size};
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d};

/// シェーダーの `FrameParams` と同じ並び。
#[derive(ShaderType, Clone, Copy, Debug, PartialEq)]
pub struct FrameParams {
    pub color: LinearRgba,
    /// 内側の塗り。
    pub fill: LinearRgba,
    pub inner_half_size: Vec2,
    pub quad_half_size: Vec2,
    pub radius: f32,
    pub border: f32,
}

/// 内側を塗り、その外に線を引く枠。枠は内側の矩形の外に付く。
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FrameMaterial {
    #[uniform(0)]
    pub params: FrameParams,
}

impl FrameMaterial {
    /// 内側の大きさ `inner`、内側の角の半径 `radius`、内側の塗り `fill`。
    /// 描く四角形の大きさは `quad_size()`。
    pub fn new(inner: Vec2, radius: f32, fill: Color) -> Self {
        Self {
            params: FrameParams {
                color: frame_color().into(),
                fill: fill.into(),
                inner_half_size: inner / 2.0,
                quad_half_size: frame_quad_size(inner) / 2.0,
                radius,
                border: FRAME_BORDER,
            },
        }
    }

    /// このマテリアルを貼る四角形の大きさ。
    pub fn quad_size(&self) -> Vec2 {
        self.params.quad_half_size * 2.0
    }
}

impl Material2d for FrameMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/frame.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}
