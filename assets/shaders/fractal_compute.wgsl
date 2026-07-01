const SIZE: vec2<f32> = vec2<f32>(1920, 1080);
const ITERATIONS: f32 = 1024;

struct FractalUniforms {
    min: vec2<f32>,
    max: vec2<f32>,
    idle_level: f32,
}

@group(0) @binding(0) var texture: texture_storage_2d<rgba32float, write>;
@group(0) @binding(1) var<uniform> settings: FractalUniforms;

fn mandel(c_re: f32, c_im: f32, count: i32) -> vec2<f32> {
    var z_re = c_re;
    var z_im = c_im;
    var i: i32;
    var acc: f32 = 0;
    for (i = 0; i < count; i++) {
        var new_re = z_re * z_re - z_im * z_im;
        var new_im = 2.0f * z_re * z_im;
        new_re += c_re;
        new_im += c_im;

        let diff_re = new_re - z_re;
        let diff_im = new_im - z_im;
        acc += sqrt(pow(diff_re, 2) + pow(diff_im, 2));

        z_re = new_re;
        z_im = new_im;
    }
    let angle = atan(z_im / z_re);
    return vec2<f32>(acc / f32(count), angle);
}

@compute @workgroup_size(8, 8, 1)
fn update(@builtin(global_invocation_id) invocation_id: vec3<u32>) {
    var uv = vec2<f32>(f32(invocation_id.x), f32(invocation_id.y)) / SIZE;
    uv.y = 1 - uv.y;

    let render = settings.min + (settings.max - settings.min) * uv;
    let iterations = ITERATIONS * pow(2, settings.idle_level);
    let value = mandel(render.x, render.y, i32(iterations));

    textureStore(texture, invocation_id.xy, vec4<f32>(value, 0, 0));
}
