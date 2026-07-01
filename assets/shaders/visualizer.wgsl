#import bevy_pbr::{
    mesh_view_bindings::view,
    forward_io::VertexOutput,
    utils::coords_to_viewport_uv,
}
#import bevy_render::maths::PI_2

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> view_slice: f32;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var texture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var texture_sampler: sampler;

fn map_value(value: vec2<f32>) -> vec3<f32> {
    let red = 1 / abs(value.x - view_slice);
    let green = value.y / PI_2 + 0.5;
    return vec3<f32>(red, green, 0);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let viewport_uv = coords_to_viewport_uv(mesh.position.xy, view.viewport);
    let value = textureSample(texture, texture_sampler, viewport_uv);
    let color = map_value(value.xy);
    return vec4<f32>(color, 1);
}
