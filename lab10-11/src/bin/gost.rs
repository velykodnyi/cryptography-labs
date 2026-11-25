const S: [[u32; 16]; 8] = [
    [ 4, 10,  9,  2, 13,  8,  0, 14,  6, 11,  1, 12,  7, 15,  5,  3],
    [14, 11,  4, 12,  6, 13, 15, 10,  2,  3,  8,  1,  0,  7,  5,  9],
    [ 5,  8,  1, 13, 10,  3,  4,  2, 14, 15, 12,  7,  6,  0,  9, 11],
    [ 7, 13, 10,  1,  0,  8,  9, 15, 14,  4,  6, 12, 11,  2,  5,  3],
    [ 6, 12,  7,  1,  5, 15, 13,  8,  4, 10,  9, 14,  0,  3, 11,  2],
    [ 4, 11, 10,  0,  7,  2,  1, 13,  3,  6,  8,  5,  9, 12, 15, 14],
    [13, 11,  4,  1,  3, 15,  5,  9,  0, 10, 14,  7,  6,  8,  2, 12],
    [ 1, 15, 13,  0,  5,  7, 10,  4,  9,  2,  3, 14,  6, 11,  8, 12],
];

// byte = ch - 'А' + 0xC0
fn to_bytes(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for ch in text.chars() {
        bytes.push((ch as u32 - 'А' as u32 + 0xC0) as u8);
    }
    bytes
}

fn to_text(bytes: &[u8]) -> String {
    let mut text = String::new();
    for &byte in bytes {
        text.push(char::from_u32(byte as u32 - 0xC0 + 'А' as u32).unwrap());
    }
    text
}

fn to_words(bytes: &[u8]) -> Vec<u32> {
    let mut words = Vec::new();
    for part in bytes.chunks(4) {
        words.push(u32::from_be_bytes(part.try_into().unwrap()));
    }
    words
}

// f(R, K) = S((R + K) mod 2^32) <<< 11
fn f(r: u32, k: u32) -> u32 {
    let sum = r.wrapping_add(k);
    let mut result = 0;
    for i in 0..8 {
        let part = (sum >> (4 * i)) & 0xF;
        result |= S[i][part as usize] << (4 * i);
    }
    result.rotate_left(11)
}

fn crypt(l0: u32, r0: u32, key: &[u32], decrypt: bool) -> (u32, u32) {
    let (mut l, mut r) = (l0, r0);
    for round in 0..32 {
        // K(i): k1..k8, k1..k8, k1..k8, k8..k1
        let n = if decrypt { 31 - round } else { round };
        let k = if n < 24 { key[n % 8] } else { key[31 - n] };
        // L(i) = R(i-1), R(i) = L(i-1) + f(R(i-1), K(i))
        (l, r) = (r, l ^ f(r, k));
    }
    // LR -> RL
    (r, l)
}

fn main() {
    let text = to_words(&to_bytes("АСИМЕТРИЧНИЙШИФР"));
    let key = to_words(&to_bytes("ПОСТКВАНТОВАКРИПТОШИФРУВАННЯКЛЮЧ"));

    let mut back = Vec::new();
    for block in text.chunks(2) {
        let (c1, c2) = crypt(block[0], block[1], &key, false);
        let (t1, t2) = crypt(c1, c2, &key, true);
        println!("Блок {:08X} {:08X} -> шифротекст {:08X} {:08X} -> розшифровано {:08X} {:08X}", block[0], block[1], c1, c2, t1, t2);
        back.extend(t1.to_be_bytes());
        back.extend(t2.to_be_bytes());
    }
    println!("Розшифрований текст: {}", to_text(&back));
}
