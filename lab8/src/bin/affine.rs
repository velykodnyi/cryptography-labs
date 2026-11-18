const ALPHABET: &str = "АБВГҐДЕЄЖЗИІЇЙКЛМНОПРСТУФХЦЧШЩЬЮЯ";
// gcd(a, m) = 1, m = 33
const A: usize = 5;
const B: usize = 12;

fn encrypt(text: &str) -> String {
    let alphabet: Vec<char> = ALPHABET.chars().collect();
    let m = alphabet.len();
    let mut result = String::new();
    for ch in text.chars() {
        // jy = (a * jx + b) mod m
        let jx = alphabet.iter().position(|&x| x == ch).unwrap();
        let jy = (A * jx + B) % m;
        result.push(alphabet[jy]);
    }
    result
}

fn decrypt(cipher: &str) -> String {
    let alphabet: Vec<char> = ALPHABET.chars().collect();
    let m = alphabet.len();
    let mut result = String::new();
    for ch in cipher.chars() {
        let jy = alphabet.iter().position(|&x| x == ch).unwrap();
        // (a * jx + b) mod m = jy
        for jx in 0..m {
            if (A * jx + B) % m == jy {
                result.push(alphabet[jx]);
            }
        }
    }
    result
}

fn main() {
    let cipher = encrypt("ПОСТКВАНТОВА");
    println!("Шифротекст:   {}", cipher);
    println!("Розшифровано: {}", decrypt(&cipher));
}
