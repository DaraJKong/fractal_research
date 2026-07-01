#import "shaders/complex.wgsl"::{Complex, c_square, c_add, c_sub, c_norm, c_angle}

const SIZE: vec2<f32> = vec2<f32>(1920, 1080);
const ITERATIONS: f32 = 1024;

struct FractalUniforms {
    min: vec2<f32>,
    max: vec2<f32>,
    idle_level: f32,
}

@group(0) @binding(0) var texture: texture_storage_2d<rgba32float, write>;
@group(0) @binding(1) var<uniform> settings: FractalUniforms;

fn mandel(c: Complex, count: i32) -> vec2<f32> {
    var z = c;
    var i: i32;
    var acc: f32 = 0;
    for (i = 0; i < count; i++) {
        var new_z = c_square(z);
        new_z = c_add(new_z, c);

        let diff = c_sub(new_z, z);
        acc += c_norm(diff);

        z = new_z;
    }
    let angle = c_angle(z);
    return vec2<f32>(acc / f32(count), angle);
}

@compute @workgroup_size(8, 8, 1)
fn update(@builtin(global_invocation_id) invocation_id: vec3<u32>) {
    var uv = vec2<f32>(f32(invocation_id.x), f32(invocation_id.y)) / SIZE;
    uv.y = 1 - uv.y;

    let render = settings.min + (settings.max - settings.min) * uv;
    let iterations = ITERATIONS * pow(4, settings.idle_level);
    let value = mandel(Complex(render.x, render.y), i32(iterations));

    textureStore(texture, invocation_id.xy, vec4<f32>(value, 0, 0));
}
