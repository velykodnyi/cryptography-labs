// m = 2^5
const ALPHABET: &str = "АБВГДЕЄЖЗИІЇЙКЛМНОПРСТУФХЦЧШЩЬЮЯ";
// x = (A * x + B) mod M
const M: usize = 32;
const A: usize = 5;
const B: usize = 7;
const X0: usize = 9;

// sum = code xor x
fn crypt(text: &str) -> String {
    let alphabet: Vec<char> = ALPHABET.chars().collect();
    let mut result = String::new();
    let mut x = X0;
    for ch in text.chars() {
        let code = alphabet.iter().position(|&c| c == ch).unwrap();
        let sum = code ^ x;
        println!("{} {:05b} + {:05b} = {:05b} {}", ch, code, x, sum, alphabet[sum]);
        result.push(alphabet[sum]);
        x = (A * x + B) % M;
    }
    result
}

fn main() {
    println!("Шифрування:");
    let cipher = crypt("ПОСТКВАНТОВА");
    println!("Шифротекст: {}", cipher);
    println!("Розшифрування:");
    let text = crypt(&cipher);
    println!("Відкритий текст: {}", text);
}
