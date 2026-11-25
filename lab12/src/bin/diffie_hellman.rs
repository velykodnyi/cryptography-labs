// g^y mod p
fn pow_mod(g: u64, y: u64, p: u64) -> u64 {
    let mut exp = y;
    let mut base = g % p;
    let mut result = 1;
    while exp > 0 {
        if exp % 2 == 1 {
            result = result * base % p;
        }
        base = base * base % p;
        exp /= 2;
    }
    result
}

// p prime, g primitive root mod p
const P: u64 = 97;
const G: u64 = 5;

fn main() {
    let a = rand::random_range(2..P - 1);
    let b = rand::random_range(2..P - 1);

    // A = g^a mod p, B = g^b mod p
    let big_a = pow_mod(G, a, P);
    let big_b = pow_mod(G, b, P);

    // K = B^a mod p = A^b mod p
    let k1 = pow_mod(big_b, a, P);
    let k2 = pow_mod(big_a, b, P);

    println!("p = {}, g = {}", P, G);
    println!("Перший абонент: a = {}, A = g^a mod p = {}", a, big_a);
    println!("Другий абонент: b = {}, B = g^b mod p = {}", b, big_b);
    println!("Ключ першого абонента: K = B^a mod p = {}", k1);
    println!("Ключ другого абонента: K = A^b mod p = {}", k2);
}
