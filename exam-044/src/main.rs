/*
Buatlah sebuah fungsi bernama sigma yang menerima satu argumen berupa angka n.
Fungsi tersebut harus mengembalikan (return) hasil penjumlahan seluruh angka dari 1 sampai n (termasuk angka n).
Contohnya, untuk sigma(5), fungsi akan mengembalikan nilai 15, karena:
15 = 1 + 2 + 3 + 4 + 5
*/

use std::io;
fn sigma(n: i32) -> i32 {
    // Write your code below
    let mut sum = 0;
    for i in 1..=n {
        sum += i;
    }
    sum
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: i32 = input.trim().parse().unwrap();
    let res = sigma(n);
    println!("{}", res);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sigma_5() {
        assert_eq!(sigma(5), 15);
    }

    #[test]
    fn test_sigma_1() {
        assert_eq!(sigma(1), 1);
    }

    #[test]
    fn test_sigma_10() {
        assert_eq!(sigma(10), 55);
    }

    #[test]
    fn test_sigma_0() {
        assert_eq!(sigma(0), 0);
    }

    #[test]
    fn test_sigma_100() {
        assert_eq!(sigma(100), 5050);
    }
}
