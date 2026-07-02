#import "shaders/complex.wgsl"::{Complex, c_add, c_sub, c_mul_re, c_square}

fn generate(x: Complex, count: i32) -> vec4<f32> {
    var s: f32 = 1;
    var z = x;
    for (var i = 0; i < count; i++) {
        let f = s / (f32(i) + 1);
        let square = c_square(z);
        let dist = c_sub(square, z);
        let new_z = c_add(z, c_mul_re(dist, f));
        z = c_add(new_z, x);
        s *= -1;
    }
    return vec4<f32>(z.re, z.im, 0, 0);
}
