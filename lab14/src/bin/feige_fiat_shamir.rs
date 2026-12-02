// N = p * q
const N: u64 = 187;
// 1 < S < N, gcd(S, N) = 1
const S: u64 = 29;

fn main() {
    // V = S^2 mod N
    let v = S * S % N;
    // t = [log2 N]
    let t = N.ilog2();
    println!("N = {}, S = {}, V = {}, t = {}", N, S, v, t);

    let mut accepted = true;
    for i in 1..=t {
        // 1 < r < N, x = r^2 mod N
        let r = rand::random_range(2..N);
        let x = r * r % N;

        let b = rand::random_range(0..=1);

        // y = r * S^b mod N
        let y = if b == 1 { r * S % N } else { r };

        // V^b * x = y^2 (mod N)
        let left = if b == 1 { v * x % N } else { x };
        let right = y * y % N;
        println!("Цикл {}: r = {}, x = {}, b = {}, y = {}, V^b*x mod N = {}, y^2 mod N = {}", i, r, x, b, y, left, right);
        if left != right {
            accepted = false;
        }
    }

    if accepted {
        println!("Результат: сторона А довела знання секретного ключа");
    } else {
        println!("Результат: перевірку не пройдено");
    }
}
