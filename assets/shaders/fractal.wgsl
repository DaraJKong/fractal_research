#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

const ITERATIONS: f32 = 256;

struct FullscreenFractal {
    min: vec2<f32>,
    max: vec2<f32>,
    idle_level: f32,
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
    let render = fractal.min + (fractal.max - fractal.min) * vec2<f32>(in.uv.x, 1 - in.uv.y);
    let iterations = ITERATIONS * pow(8, fractal.idle_level);
    let col = f32(mandel(render.x, render.y, i32(iterations))) / iterations;
    return vec4<f32>(col, col, col, 1);
}
