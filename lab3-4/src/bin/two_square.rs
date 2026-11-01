const SIZE: usize = 6;
const TABLE1: &str = "КРИПТОАБВГҐДЕЄЖЗІЇЙЛМНСУФХЦЧШЩЬЮЯ.,-";
const TABLE2: &str = "ШИФРУВАНЯБГҐДЕЄЖЗІЇЙКЛМОПСТХЦЧЩЬЮ.,-";

fn crypt(text: &str) -> String {
    let table1: Vec<char> = TABLE1.chars().collect();
    let table2: Vec<char> = TABLE2.chars().collect();
    let letters: Vec<char> = text.chars().collect();
    let mut result = String::new();

    for i in (0..letters.len()).step_by(2) {
        let p1 = table1.iter().position(|&x| x == letters[i]).unwrap();
        let p2 = table2.iter().position(|&x| x == letters[i + 1]).unwrap();
        let (r1, c1) = (p1 / SIZE, p1 % SIZE);
        let (r2, c2) = (p2 / SIZE, p2 % SIZE);

        if r1 == r2 {
            result.push(table1[r1 * SIZE + c2]);
            result.push(table2[r2 * SIZE + c1]);
        } else {
            result.push(table1[r2 * SIZE + c1]);
            result.push(table2[r1 * SIZE + c2]);
        }
    }
    result
}

fn main() {
    let cipher = crypt("ПОСТКВАНТОВА");
    println!("Шифротекст:   {}", cipher);
    println!("Розшифровано: {}", crypt(&cipher));
}
