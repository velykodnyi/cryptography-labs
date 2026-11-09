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

fn miller_rabin(n: u64, t: u32) -> bool {
    // n - 1 = 2^s * r, r odd
    let mut r = n - 1;
    let mut s = 0;
    while r % 2 == 0 {
        r /= 2;
        s += 1;
    }
    println!("  n - 1 = 2^{} * {}", s, r);

    for _ in 0..t {
        // 2 <= a <= n - 2
        let a = rand::random_range(2..=n - 2);
        let mut y = pow_mod(a, r, n);
        println!("  a = {}, a^r mod n = {}", a, y);
        if y != 1 && y != n - 1 {
            let mut j = 1;
            while j <= s - 1 && y != n - 1 {
                y = y * y % n;
                println!("    j = {}, y = {}", j, y);
                if y == 1 {
                    return false;
                }
                j += 1;
            }
            if y != n - 1 {
                return false;
            }
        }
    }
    true
}

fn main() {
    for n in [85, 97] {
        println!("n = {}", n);
        if miller_rabin(n, 5) {
            println!("  Результат: просте");
        } else {
            println!("  Результат: складене");
        }
    }
}
