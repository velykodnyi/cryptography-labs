const S: [u32; 64] = [
    7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
    5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
    4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
    6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
];

fn md5(message: &[u8]) -> [u8; 16] {
    // len = 448 (mod 512)
    let mut data = message.to_vec();
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend((message.len() as u64 * 8).to_le_bytes());

    let mut buffer: [u32; 4] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476];

    for block in data.chunks(64) {
        let mut x = [0u32; 16];
        for j in 0..16 {
            x[j] = u32::from_le_bytes([block[4 * j], block[4 * j + 1], block[4 * j + 2], block[4 * j + 3]]);
        }

        let [mut a, mut b, mut c, mut d] = buffer;
        for i in 0..64 {
            // T[i] = int(2^32 * |sin(i)|), i = 1..64
            let t = ((i as f64 + 1.0).sin().abs() * 4294967296.0) as u32;
            let (f, k) = match i / 16 {
                // F = (B & C) | (not B & D)
                0 => ((b & c) | (!b & d), i),
                // G = (B & D) | (C & not D)
                1 => ((b & d) | (c & !d), (5 * i + 1) % 16),
                // H = B xor C xor D
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                // I = C xor (B | not D)
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            // a = b + ((a + f(b, c, d) + X[k] + T[i]) <<< s) (mod 2^32)
            let sum = a.wrapping_add(f).wrapping_add(x[k]).wrapping_add(t);
            let new_b = b.wrapping_add(sum.rotate_left(S[i]));
            (a, b, c, d) = (d, new_b, b, c);
        }

        // (A + a) mod 2^32
        buffer[0] = buffer[0].wrapping_add(a);
        buffer[1] = buffer[1].wrapping_add(b);
        buffer[2] = buffer[2].wrapping_add(c);
        buffer[3] = buffer[3].wrapping_add(d);
    }

    let mut digest = [0u8; 16];
    for j in 0..4 {
        digest[4 * j..4 * j + 4].copy_from_slice(&buffer[j].to_le_bytes());
    }
    digest
}

// byte = ch - 'А' + 0xC0
fn to_bytes(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for ch in text.chars() {
        bytes.push((ch as u32 - 'А' as u32 + 0xC0) as u8);
    }
    bytes
}

fn main() {
    for message in ["ПОСТКВАНТОВА", "ПОСТКВАНТОВБ", "АСИМЕТРИЧНИЙШИФР"] {
        let digest = md5(&to_bytes(message));
        print!("MD5(\"{}\") = ", message);
        for byte in digest {
            print!("{:02x}", byte);
        }
        println!();
    }
}
