const ALPHABET: &str = "АБВГҐДЕЄЖЗИІЇЙКЛМНОПРСТУФХЦЧШЩЬЮЯ";

// (i + j) mod m
fn crypt(text: &str, key: &str) -> String {
    let alphabet: Vec<char> = ALPHABET.chars().collect();
    let m = alphabet.len();
    let key: Vec<char> = key.chars().collect();
    let mut result = String::new();
    for (p, ch) in text.chars().enumerate() {
        let i = alphabet.iter().position(|&x| x == ch).unwrap();
        let j = alphabet.iter().position(|&x| x == key[p % key.len()]).unwrap();
        result.push(alphabet[(i + j) % m]);
    }
    result
}

// (m - j) mod m
fn decryption_key(key: &str) -> String {
    let alphabet: Vec<char> = ALPHABET.chars().collect();
    let m = alphabet.len();
    let mut result = String::new();
    for ch in key.chars() {
        let j = alphabet.iter().position(|&x| x == ch).unwrap();
        result.push(alphabet[(m - j) % m]);
    }
    result
}

fn main() {
    let key = "ШИФР";
    let cipher = crypt("ПОСТКВАНТОВА", key);
    let key2 = decryption_key(key);
    println!("Шифротекст:         {}", cipher);
    println!("Ключ дешифрування:  {}", key2);
    println!("Розшифровано:       {}", crypt(&cipher, &key2));
}
