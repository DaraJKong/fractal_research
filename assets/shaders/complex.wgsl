struct Complex {
    re: f32,
    im: f32,
}

fn c_re(re: f32) -> Complex {
    return Complex(re, 0);
}

fn c_im(im: f32) -> Complex {
    return Complex(0, im);
}

fn c_norm(x: Complex) -> f32 {
    return sqrt(pow(x.re, 2) + pow(x.im, 2));
}

fn c_norm_squared(x: Complex) -> f32 {
    return pow(x.re, 2) + pow(x.im, 2);
}

fn c_angle(x: Complex) -> f32 {
    return atan(x.im / x.re);
}

fn c_floor(x: Complex) -> Complex {
    return Complex(floor(x.re), floor(x.im));
}

fn c_add(a: Complex, b: Complex) -> Complex {
    return Complex(a.re + b.re, a.im + b.im);
}

fn c_sub(a: Complex, b: Complex) -> Complex {
    return Complex(a.re - b.re, a.im - b.im);
}

fn c_mul(a: Complex, b: Complex) -> Complex {
    return Complex(
        a.re * b.re - a.im * b.im,
        a.re * b.im + a.im * b.re
    );
}

fn c_mul_re(a: Complex, b: f32) -> Complex {
    return Complex(a.re * b, a.im * b);
}

fn c_div(a: Complex, b: Complex) -> Complex {
    let b_norm_squared = c_norm_squared(b);
    return Complex(
        (a.re * b.re + a.im * b.im) / b_norm_squared,
        (a.im * b.re - a.re * b.im) / b_norm_squared
    );
}

fn c_div_re(a: Complex, b: f32) -> Complex {
    return Complex(a.re / b, a.im / b);
}

fn c_rem(a: Complex, b: Complex) -> Complex {
    let q = c_floor(c_div(a, b));
    return c_sub(a, c_mul(q, b));
}

fn c_rem_re(a: Complex, b: f32) -> Complex {
    let q = c_floor(c_div_re(a, b));
    return c_sub(a, c_mul_re(q, b));
}

fn c_quotient_remainder(a: Complex, b: Complex) -> array<Complex, 2> {
    let q = c_floor(c_div(a, b));
    let r = c_sub(a, c_mul(q, b));
    return array<Complex, 2>(q, r);
}

fn c_quotient_remainder_re(a: Complex, b: f32) -> array<Complex, 2> {
    let q = c_floor(c_div_re(a, b));
    let r = c_sub(a, c_mul_re(q, b));
    return array<Complex, 2>(q, r);
}

fn c_square(x: Complex) -> Complex {
    return Complex(
        pow(x.re, 2) - pow(x.im, 2),
        2 * x.re * x.im
    );
}

fn c_sin(x: Complex) -> Complex {
    return Complex(
        sin(x.re) * cosh(x.im),
        cos(x.re) * sinh(x.im)
    );
}

fn c_cos(x: Complex) -> Complex {
    return Complex(
        cos(x.re) * cosh(x.im),
        sin(x.re) * sinh(x.im)
    );
}
