#import "shaders/complex.wgsl"::{Complex, c_add, c_square}

fn generate(c: Complex, count: i32) -> vec4<f32> {
    var z = c;
    for (var i: i32 = 0; i < count; i++) {
        z = c_add(c_square(z), c);
    }
    return vec4<f32>(z.re, z.im, 0, 0);
}
