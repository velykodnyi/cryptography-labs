// a*U - m*V = 1, gcd(a, m) = 1
// a/m = [q0, q1, ..., qk]
fn main() {
    let (a, m) = (8, 11);

    // P(-2) = 0, P(-1) = 1, Q(-2) = 1, Q(-1) = 0
    let (mut p_prev, mut p) = (0, 1);
    let (mut q_prev, mut q) = (1, 0);
    // (-1)^(k-1)
    let mut sign = 1;

    // x = y * quot + (x mod y)
    let (mut x, mut y) = (a, m);
    println!(" n |  q |   P |   Q");
    let mut n = 0;
    while y != 0 {
        let quot = x / y;
        (x, y) = (y, x % y);

        // P(n) = q(n) * P(n-1) + P(n-2), Q(n) = q(n) * Q(n-1) + Q(n-2)
        (p_prev, p) = (p, quot * p + p_prev);
        (q_prev, q) = (q, quot * q + q_prev);
        sign = -sign;

        println!("{:2} | {:2} | {:3} | {:3}", n, quot, p, q);
        n += 1;
    }

    // U = (-1)^(k-1) * Q(k-1), V = (-1)^(k-1) * P(k-1)
    let u = sign * q_prev;
    let v = sign * p_prev;
    println!("U = {}, V = {}", u, v);
    println!("Перевірка: {}*({}) - {}*({}) = {}", a, u, m, v, a * u - m * v);
}
