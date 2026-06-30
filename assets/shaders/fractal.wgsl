#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct Region {
    min: vec2<f32>,
    max: vec2<f32>,
}

struct FullscreenFractal {
    region: Region,
}

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;
@group(0) @binding(2) var<uniform> fractal: FullscreenFractal;

fn mandel(c_re: f32, c_im: f32, count: i32) -> i32 {
    var z_re = c_re;
    var z_im = c_im;
    var i: i32;
    for (i = 0; i < count; i++) {
        if (z_re * z_re + z_im * z_im > 4.0) {
            break;
        }
        let new_re = z_re * z_re - z_im * z_im;
        let new_im = 2.0f * z_re * z_im;
        z_re = c_re + new_re;
        z_im = c_im + new_im;
    }
    return i;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let render = fractal.region.min + (fractal.region.max - fractal.region.min) * in.uv;
    var col = f32(mandel(render.x, render.y, 256)) / 256;
    return vec4<f32>(col, col, col, 1);
}
