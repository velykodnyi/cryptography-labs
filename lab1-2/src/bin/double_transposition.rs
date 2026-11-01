const ROWS: usize = 3;
const COLS: usize = 4;
const ROW_KEY: [usize; ROWS] = [2, 3, 1];
const COL_KEY: [usize; COLS] = [4, 1, 3, 2];

fn encrypt(text: &str) -> String {
    let letters: Vec<char> = text.chars().collect();

    let mut table = [[' '; COLS]; ROWS];
    for r in 0..ROWS {
        for c in 0..COLS {
            table[r][c] = letters[(ROW_KEY[r] - 1) * COLS + c];
        }
    }

    let mut result = String::new();
    for number in 1..=COLS {
        for c in 0..COLS {
            if COL_KEY[c] == number {
                for r in 0..ROWS {
                    result.push(table[r][c]);
                }
            }
        }
    }
    result
}

fn decrypt(cipher: &str) -> String {
    let letters: Vec<char> = cipher.chars().collect();

    let mut table = [[' '; COLS]; ROWS];
    let mut k = 0;
    for number in 1..=COLS {
        for c in 0..COLS {
            if COL_KEY[c] == number {
                for r in 0..ROWS {
                    table[r][c] = letters[k];
                    k += 1;
                }
            }
        }
    }

    let mut result = String::new();
    for number in 1..=ROWS {
        for r in 0..ROWS {
            if ROW_KEY[r] == number {
                for c in 0..COLS {
                    result.push(table[r][c]);
                }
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
