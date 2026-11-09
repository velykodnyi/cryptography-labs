// a^e mod n
fn pow_mod(a: u64, e: u64, n: u64) -> u64 {
    let mut result = 1;
    let mut base = a % n;
    let mut exp = e;
    while exp > 0 {
        if exp % 2 == 1 {
            result = result * base % n;
        }
        base = base * base % n;
        exp /= 2;
    }
    result
}

fn fermat(n: u64, t: u32) -> bool {
    for _ in 0..t {
        // 2 <= a <= n - 2
        let a = rand::random_range(2..=n - 2);
        let k = pow_mod(a, n - 1, n);
        println!("  a = {}, a^(n-1) mod n = {}", a, k);
        if k != 1 {
            return false;
        }
    }
    true
}

fn main() {
    for n in [85, 97] {
        println!("n = {}", n);
        if fermat(n, 5) {
            println!("  Результат: просте");
        } else {
            println!("  Результат: складене");
        }
    }
}
