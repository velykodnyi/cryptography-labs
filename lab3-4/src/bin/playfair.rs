const SIZE: usize = 6;
const TABLE: &str = "КРИПТОАБВГҐДЕЄЖЗІЇЙЛМНСУФХЦЧШЩЬЮЯ.,-";

fn crypt(text: &str, step: usize) -> String {
    let table: Vec<char> = TABLE.chars().collect();
    let letters: Vec<char> = text.chars().collect();
    let mut result = String::new();

    for i in (0..letters.len()).step_by(2) {
        let p1 = table.iter().position(|&x| x == letters[i]).unwrap();
        let p2 = table.iter().position(|&x| x == letters[i + 1]).unwrap();
        let (r1, c1) = (p1 / SIZE, p1 % SIZE);
        let (r2, c2) = (p2 / SIZE, p2 % SIZE);

        if r1 == r2 {
            result.push(table[r1 * SIZE + (c1 + step) % SIZE]);
            result.push(table[r2 * SIZE + (c2 + step) % SIZE]);
        } else if c1 == c2 {
            result.push(table[(r1 + step) % SIZE * SIZE + c1]);
            result.push(table[(r2 + step) % SIZE * SIZE + c2]);
        } else {
            result.push(table[r2 * SIZE + c1]);
            result.push(table[r1 * SIZE + c2]);
        }
    }
    result
}

fn main() {
    let cipher = crypt("ПОСТКВАНТОВА", 1);
    println!("Шифротекст:   {}", cipher);
    println!("Розшифровано: {}", crypt(&cipher, SIZE - 1));
}
