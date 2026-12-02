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

// n = p * q
const N: u64 = 253;
// gcd(v, (p - 1)(q - 1)) = 1
const V: u64 = 3;
// gcd(J, n) = 1
const J: u64 = 51;
// J * B^v = 1 (mod n)
const B: u64 = 178;

fn main() {
    println!("n = {}, v = {}, J = {}, B = {}", N, V, J, B);
    println!("J * B^v mod n = {}", J * pow_mod(B, V, N) % N);

    let mut accepted = true;
    for i in 1..=5 {
        // 1 < r < n, T = r^v mod n
        let r = rand::random_range(2..N);
        let t = pow_mod(r, V, N);

        // 0 <= d <= v - 1
        let d = rand::random_range(0..V);

        // D = r * B^d mod n
        let big_d = r * pow_mod(B, d, N) % N;

        // T = D^v * J^d (mod n)
        let check = pow_mod(big_d, V, N) * pow_mod(J, d, N) % N;
        println!("Цикл {}: r = {}, T = {}, d = {}, D = {}, D^v*J^d mod n = {}", i, r, t, d, big_d, check);
        if check != t {
            accepted = false;
        }
    }

    if accepted {
        println!("Результат: сторона А довела знання секретного ключа");
    } else {
        println!("Результат: перевірку не пройдено");
    }
}
