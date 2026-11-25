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

const ALPHABET: &str = "АБВГҐДЕЄЖЗИІЇЙКЛМНОПРСТУФХЦЧШЩЬЮЯ";
// p prime
const P: u64 = 97;
const G: u64 = 5;

fn main() {
    let alphabet: Vec<char> = ALPHABET.chars().collect();

    // y = g^a mod p
    let a = rand::random_range(2..P - 1);
    let y = pow_mod(G, a, P);
    println!("p = {}, g = {}, a = {}, y = {}", P, G, a, y);

    let mut result = String::new();
    for ch in "ПОСТКВАНТОВА".chars() {
        let m = alphabet.iter().position(|&c| c == ch).unwrap() as u64;

        // y1 = g^k mod p, y2 = m xor (y^k mod p)
        let k = rand::random_range(2..P - 1);
        let y1 = pow_mod(G, k, P);
        let y2 = m ^ pow_mod(y, k, P);

        // m = (y1^a mod p) xor y2
        let m2 = pow_mod(y1, a, P) ^ y2;
        println!("{}: m = {}, k = {}, (y1, y2) = ({}, {}), розшифровано m = {}", ch, m, k, y1, y2, m2);
        result.push(alphabet[m2 as usize]);
    }
    println!("Розшифровано: {}", result);
}
