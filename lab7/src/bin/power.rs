// g^y mod p
fn pow_mod(g: u64, y: u64, p: u64) -> u64 {
    let mut exp = y;
    let mut base = g % p;
    let mut result = 1;
    println!("Показник | Основа | Результат");
    while exp > 0 {
        if exp % 2 == 1 {
            result = result * base % p;
        }
        println!("{:8} | {:6} | {}", exp, base, result);
        base = base * base % p;
        exp /= 2;
    }
    result
}

fn main() {
    let (g, y, p) = (11, 58, 9);
    let x = pow_mod(g, y, p);
    println!("{}^{} mod {} = {}", g, y, p, x);
}
