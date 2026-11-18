const PLAIN: &str = "АВКНОПСТ";
const CIPHER: &str = "RKZBMFQJ";
// x = (A * x + B) mod M
const M: usize = 8;
const A: usize = 5;
const B: usize = 3;
const X0: usize = 0;

fn encrypt(text: &str) -> String {
    let mut plain: Vec<char> = PLAIN.chars().collect();
    let cipher: Vec<char> = CIPHER.chars().collect();
    let mut result = String::new();
    let mut x = X0;
    for ch in text.chars() {
        let pos = plain.iter().position(|&c| c == ch).unwrap();
        result.push(cipher[pos]);
        plain.swap(pos, x);
        x = (A * x + B) % M;
    }
    result
}

fn decrypt(text: &str) -> String {
    let mut plain: Vec<char> = PLAIN.chars().collect();
    let cipher: Vec<char> = CIPHER.chars().collect();
    let mut result = String::new();
    let mut x = X0;
    for ch in text.chars() {
        let pos = cipher.iter().position(|&c| c == ch).unwrap();
        result.push(plain[pos]);
        plain.swap(pos, x);
        x = (A * x + B) % M;
    }
    result
}

fn main() {
    let cipher = encrypt("ПОСТКВАНТОВА");
    println!("Шифротекст:   {}", cipher);
    println!("Розшифровано: {}", decrypt(&cipher));
}
