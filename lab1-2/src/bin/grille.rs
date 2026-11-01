const N: usize = 4;
const GRILLE: [[u8; N]; N] = [
    [1, 0, 0, 0],
    [0, 0, 0, 1],
    [0, 0, 1, 0],
    [0, 1, 0, 0],
];

fn rotate(grille: [[u8; N]; N]) -> [[u8; N]; N] {
    let mut result = [[0; N]; N];
    for r in 0..N {
        for c in 0..N {
            result[c][N - 1 - r] = grille[r][c];
        }
    }
    result
}

fn encrypt(text: &str) -> String {
    let letters: Vec<char> = text.chars().collect();

    let mut table = [[' '; N]; N];
    let mut grille = GRILLE;
    let mut k = 0;
    for _ in 0..4 {
        for r in 0..N {
            for c in 0..N {
                if grille[r][c] == 1 {
                    table[r][c] = letters[k];
                    k += 1;
                }
            }
        }
        grille = rotate(grille);
    }

    let mut result = String::new();
    for r in 0..N {
        for c in 0..N {
            result.push(table[r][c]);
        }
    }
    result
}

fn decrypt(cipher: &str) -> String {
    let letters: Vec<char> = cipher.chars().collect();

    let mut result = String::new();
    let mut grille = GRILLE;
    for _ in 0..4 {
        for r in 0..N {
            for c in 0..N {
                if grille[r][c] == 1 {
                    result.push(letters[r * N + c]);
                }
            }
        }
        grille = rotate(grille);
    }
    result
}

fn main() {
    let cipher = encrypt("АСИМЕТРИЧНИЙШИФР");
    println!("Шифротекст:   {}", cipher);
    println!("Розшифровано: {}", decrypt(&cipher));
}
