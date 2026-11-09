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

// (a/n), n odd
fn jacobi(a: u64, n: u64) -> i32 {
    let mut a = a % n;
    let mut n = n;
    let mut result = 1;
    while a != 0 {
        // (2/n) = -1 if n mod 8 = 3 or 5
        while a % 2 == 0 {
            a /= 2;
            if n % 8 == 3 || n % 8 == 5 {
                result = -result;
            }
        }
        // (a/n) = -(n/a) if a mod 4 = 3 and n mod 4 = 3, else (a/n) = (n/a)
        (a, n) = (n, a);
        if a % 4 == 3 && n % 4 == 3 {
            result = -result;
        }
        a %= n;
    }
    if n == 1 { result } else { 0 }
}

fn solovay_strassen(n: u64, t: u32) -> bool {
    for _ in 0..t {
        // 2 <= a <= n - 2
        let a = rand::random_range(2..=n - 2);
        let k = pow_mod(a, (n - 1) / 2, n);
        if k != 1 && k != n - 1 {
            println!("  a = {}, a^((n-1)/2) mod n = {}", a, k);
            return false;
        }
        let j = jacobi(a, n);
        println!("  a = {}, a^((n-1)/2) mod n = {}, (a/n) = {}", a, k, j);
        // a^((n-1)/2) = (a/n) (mod n)
        if (j == 1 && k != 1) || (j == -1 && k != n - 1) {
            return false;
        }
    }
    true
}

fn main() {
    for n in [85, 97] {
        println!("n = {}", n);
        if solovay_strassen(n, 5) {
            println!("  Результат: просте");
        } else {
            println!("  Результат: складене");
        }
    }
}
