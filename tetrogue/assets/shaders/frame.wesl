// 内側を `fill` で塗り、その外に `color` の線を引く枠。角の丸さは `radius`(0 なら直角)。
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct FrameParams {
    color: vec4<f32>,
    fill: vec4<f32>,
    inner_half_size: vec2<f32>,
    quad_half_size: vec2<f32>,
    radius: f32,
    border: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: FrameParams;

fn round_box_distance(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let q = abs(p) - half_size + radius;
    return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = (in.uv - 0.5) * params.quad_half_size * 2.0;
    // d は、内側の角丸矩形の外側への距離(内側は負)。
    let d = round_box_distance(p, params.inner_half_size, params.radius);
    let aa = max(fwidth(d), 0.0001);

    let fill_alpha = params.fill.a * clamp(0.5 - d / aa, 0.0, 1.0);
    let ring_distance = abs(d - params.border * 0.5) - params.border * 0.5;
    let ring_alpha = params.color.a * clamp(0.5 - ring_distance / aa, 0.0, 1.0);

    let alpha = clamp(fill_alpha + ring_alpha, 0.0, 1.0);
    let rgb = (params.fill.rgb * fill_alpha + params.color.rgb * ring_alpha) / max(fill_alpha + ring_alpha, 0.0001);
    return vec4(rgb, alpha);
}
