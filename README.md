# Cryptography labs

Each lab is a separate Cargo project; the programs are in `src/bin/`.

## How to run

Rust (`cargo`) is required. Run from the lab's folder:

```
cd lab1-2
cargo run --bin double_transposition
```

## Labs 1, 2 — transposition ciphers — `lab1-2`

`cargo run --bin double_transposition`

```
Шифротекст:   ВООНАТАВСКТП
Розшифровано: ПОСТКВАНТОВА
```

`cargo run --bin grille`

```
Шифротекст:   АШЧЕТНИСИРИФРМИЙ
Розшифровано: АСИМЕТРИЧНИЙШИФР
```

## Labs 3, 4 — substitution ciphers — `lab3-4`

`cargo run --bin playfair`

```
Шифротекст:   ТКШҐАИЙГОКГБ
Розшифровано: ПОСТКВАНТОВА
```

`cargo run --bin two_square`

```
Шифротекст:   НВШКОШБАСВАЯ
Розшифровано: ПОСТКВАНТОВА
```

## Labs 5, 6 — primality tests — `lab5-6`

These programs use random numbers, so the values differ on every run. Sample run:

`cargo run --bin fermat`

```
n = 85
  a = 69, a^(n-1) mod n = 1
  a = 6, a^(n-1) mod n = 21
  Результат: складене
n = 97
  a = 30, a^(n-1) mod n = 1
  a = 20, a^(n-1) mod n = 1
  a = 92, a^(n-1) mod n = 1
  a = 37, a^(n-1) mod n = 1
  a = 76, a^(n-1) mod n = 1
  Результат: просте
```

`cargo run --bin solovay_strassen`

```
n = 85
  a = 17, a^((n-1)/2) mod n = 34
  Результат: складене
n = 97
  a = 75, a^((n-1)/2) mod n = 1, (a/n) = 1
  a = 50, a^((n-1)/2) mod n = 1, (a/n) = 1
  a = 39, a^((n-1)/2) mod n = 96, (a/n) = -1
  a = 91, a^((n-1)/2) mod n = 1, (a/n) = 1
  a = 66, a^((n-1)/2) mod n = 1, (a/n) = 1
  Результат: просте
```

`cargo run --bin miller_rabin`

```
n = 85
  n - 1 = 2^2 * 21
  a = 78, a^r mod n = 23
    j = 1, y = 19
  Результат: складене
n = 97
  n - 1 = 2^5 * 3
  a = 23, a^r mod n = 42
    j = 1, y = 18
    j = 2, y = 33
    j = 3, y = 22
    j = 4, y = 96
  a = 62, a^r mod n = 96
  a = 73, a^r mod n = 47
    j = 1, y = 75
    j = 2, y = 96
  a = 79, a^r mod n = 85
    j = 1, y = 47
    j = 2, y = 75
    j = 3, y = 96
  a = 49, a^r mod n = 85
    j = 1, y = 47
    j = 2, y = 75
    j = 3, y = 96
  Результат: просте
```

## Lab 7 — modular arithmetic — `lab7`

`cargo run --bin power`

```
Показник | Основа | Результат
      58 |      2 | 1
      29 |      4 | 4
      14 |      7 | 4
       7 |      4 | 7
       3 |      7 | 4
       1 |      4 | 7
11^58 mod 9 = 7
```

`cargo run --bin diophantine`

```
 n |  q |   P |   Q
 0 |  0 |   0 |   1
 1 |  1 |   1 |   1
 2 |  2 |   2 |   3
 3 |  1 |   3 |   4
 4 |  2 |   8 |  11
U = -4, V = -3
Перевірка: 8*(-4) - 11*(-3) = 1
```

## Lab 8 — affine and Vigenere ciphers — `lab8`

`cargo run --bin affine`

```
Шифротекст:   ЖГОУМТЇЮУГТЇ
Розшифровано: ПОСТКВАНТОВА
```

`cargo run --bin vigenere`

```
Шифротекст:         КШЇЗЗЇФҐНШЦР
Ключ дешифрування:  ДУЗЙ
Розшифровано:       ПОСТКВАНТОВА
```

## Lab 9 — gamma ciphers — `lab9`

`cargo run --bin gamma`

```
Шифрування:
П 10010 + 01001 = 11011 Ш
О 10001 + 10100 = 00101 Е
С 10100 + 01011 = 11111 Я
Т 10101 + 11110 = 01011 Ї
К 01101 + 11101 = 10000 Н
В 00010 + 11000 = 11010 Ч
А 00000 + 11111 = 11111 Я
Н 10000 + 00010 = 10010 П
Т 10101 + 10001 = 00100 Д
О 10001 + 11100 = 01101 К
В 00010 + 10011 = 10001 О
А 00000 + 00110 = 00110 Є
Шифротекст: ШЕЯЇНЧЯПДКОЄ
Розшифрування:
Ш 11011 + 01001 = 10010 П
Е 00101 + 10100 = 10001 О
Я 11111 + 01011 = 10100 С
Ї 01011 + 11110 = 10101 Т
Н 10000 + 11101 = 01101 К
Ч 11010 + 11000 = 00010 В
Я 11111 + 11111 = 00000 А
П 10010 + 00010 = 10000 Н
Д 00100 + 10001 = 10101 Т
К 01101 + 11100 = 10001 О
О 10001 + 10011 = 00010 В
Є 00110 + 00110 = 00000 А
Відкритий текст: ПОСТКВАНТОВА
```

`cargo run --bin frendberg`

```
Шифротекст:   FMQJQKKKFBJQ
Розшифровано: ПОСТКВАНТОВА
```

## Labs 10, 11 — DES and GOST 28147-89 — `lab10-11`

`cargo run --bin des`

```
Ключ: 4B4559574F524453
Блок 504F53545155414E -> шифротекст 65B97DF43641FB55
Блок 54554D0505050505 -> шифротекст D37577657BBB6A33
Блок 65B97DF43641FB55 -> розшифровано 504F53545155414E
Блок D37577657BBB6A33 -> розшифровано 54554D0505050505
Розшифрований текст: POSTQUANTUM
```

`cargo run --bin gost`

```
Блок C0D1C8CC C5D2D0C8 -> шифротекст 2534A30A 5CB93F9A -> розшифровано C0D1C8CC C5D2D0C8
Блок D7CDC8C9 D8C8D4D0 -> шифротекст 784EAD7A C1CEEB4A -> розшифровано D7CDC8C9 D8C8D4D0
Розшифрований текст: АСИМЕТРИЧНИЙШИФР
```

## Lab 12 — Diffie-Hellman and ElGamal — `lab12`

These programs use random numbers, so the values differ on every run. Sample run:

`cargo run --bin diffie_hellman`

```
p = 97, g = 5
Перший абонент: a = 13, A = g^a mod p = 29
Другий абонент: b = 48, B = g^b mod p = 96
Ключ першого абонента: K = B^a mod p = 96
Ключ другого абонента: K = A^b mod p = 96
```

`cargo run --bin elgamal`

```
p = 97, g = 5, a = 92, y = 88
П: m = 19, k = 42, (y1, y2) = (12, 5), розшифровано m = 19
О: m = 18, k = 6, (y1, y2) = (8, 89), розшифровано m = 18
С: m = 21, k = 58, (y1, y2) = (44, 78), розшифровано m = 21
Т: m = 22, k = 29, (y1, y2) = (74, 14), розшифровано m = 22
К: m = 14, k = 19, (y1, y2) = (38, 83), розшифровано m = 14
В: m = 2, k = 21, (y1, y2) = (77, 66), розшифровано m = 2
А: m = 0, k = 52, (y1, y2) = (54, 62), розшифровано m = 0
Н: m = 17, k = 93, (y1, y2) = (52, 81), розшифровано m = 17
Т: m = 22, k = 78, (y1, y2) = (18, 93), розшифровано m = 22
О: m = 18, k = 36, (y1, y2) = (50, 114), розшифровано m = 18
В: m = 2, k = 74, (y1, y2) = (32, 83), розшифровано m = 2
А: m = 0, k = 32, (y1, y2) = (35, 61), розшифровано m = 0
Розшифровано: ПОСТКВАНТОВА
```

## Lab 13 — MD5 — `lab13`

`cargo run --bin md5`

```
MD5("ПОСТКВАНТОВА") = f00aceabe909f5ac9f1a4f3099ee685b
MD5("ПОСТКВАНТОВБ") = e40e07c7d617a4e39e0ee7aabec97864
MD5("АСИМЕТРИЧНИЙШИФР") = 2d627f8e0cb43d5d948ea2b0358b728c
```

## Lab 14 — authentication protocols — `lab14`

These programs use random numbers, so the values differ on every run. Sample run:

`cargo run --bin feige_fiat_shamir`

```
N = 187, S = 29, V = 93, t = 7
Цикл 1: r = 151, x = 174, b = 0, y = 151, V^b*x mod N = 174, y^2 mod N = 174
Цикл 2: r = 94, x = 47, b = 1, y = 108, V^b*x mod N = 70, y^2 mod N = 70
Цикл 3: r = 160, x = 168, b = 0, y = 160, V^b*x mod N = 168, y^2 mod N = 168
Цикл 4: r = 143, x = 66, b = 0, y = 143, V^b*x mod N = 66, y^2 mod N = 66
Цикл 5: r = 101, x = 103, b = 0, y = 101, V^b*x mod N = 103, y^2 mod N = 103
Цикл 6: r = 140, x = 152, b = 0, y = 140, V^b*x mod N = 152, y^2 mod N = 152
Цикл 7: r = 14, x = 9, b = 0, y = 14, V^b*x mod N = 9, y^2 mod N = 9
Результат: сторона А довела знання секретного ключа
```

`cargo run --bin guillou_quisquater`

```
n = 253, v = 3, J = 51, B = 178
J * B^v mod n = 1
Цикл 1: r = 127, T = 95, d = 0, D = 127, D^v*J^d mod n = 95
Цикл 2: r = 233, T = 96, d = 1, D = 235, D^v*J^d mod n = 96
Цикл 3: r = 66, T = 88, d = 2, D = 99, D^v*J^d mod n = 88
Цикл 4: r = 179, T = 82, d = 2, D = 188, D^v*J^d mod n = 82
Цикл 5: r = 105, T = 150, d = 0, D = 105, D^v*J^d mod n = 150
Результат: сторона А довела знання секретного ключа
```
