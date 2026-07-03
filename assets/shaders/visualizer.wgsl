#import bevy_pbr::{
    mesh_view_bindings::view,
    forward_io::VertexOutput,
    utils::coords_to_viewport_uv,
}

struct ValueLocalView {
    origin: vec4<f32>,
    size: vec4<f32>,
    scale: f32,
    tile: f32,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> local_view: ValueLocalView;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var texture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var texture_sampler: sampler;

fn map_value(value: vec4<f32>) -> vec4<f32> {
    let mapped = (value - local_view.origin) / (local_view.size * local_view.scale * 2) + 0.5;
    let flip = floor(fract(mapped / 2) * 2);
    let f = 1 - 2 * flip;
    return select(mapped, f * fract(mapped) + flip, local_view.tile > 0);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let viewport_uv = coords_to_viewport_uv(mesh.position.xy, view.viewport);
    let value = map_value(textureSample(texture, texture_sampler, viewport_uv));
    return vec4<f32>(value.xyz, 1);
}
