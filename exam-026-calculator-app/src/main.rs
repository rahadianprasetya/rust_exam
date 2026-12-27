use std::io;

/*
Dalam proyek ini, kamu akan membuat aplikasi kalkulator sederhana yang dapat melakukan operasi aritmatika, seperti:
● Penjumlahan (addition)
● Pengurangan (subtraction)
● Perkalian (multiplication)
● Pembagian (division)
*/

fn calculation(num1: f64, num2: f64, operator: &str) -> f64 {
    match operator {
        "+" => num1 + num2,
        "-" => num1 - num2,
        "*" => num1 * num2,
        "/" => {
            if num2 == 0.0 {
                panic!("Division by zero");
            }
            num1 / num2
        }
        _ => panic!("Unknown operator: {}", operator),
    }
}
fn main() {
    /*
    * Tugas kamu adalah menampilkan teks berikut ke layar:
        Calculator App
    */
    let mut input_num1 = String::new();
    let mut input_num2 = String::new();
    //read input
    io::stdin().read_line(&mut input_num1).unwrap();
    io::stdin().read_line(&mut input_num2).unwrap();
    // init value
    let num1: f64 = input_num1.trim().parse().unwrap();
    let num2: f64 = input_num2.trim().parse().unwrap();

    println!("{}", num1);
    println!("{}", num2);

    println!("Calculator App");
    println!("Sum {:.2}", calculation(num1, num2, "+"));
    println!("Difference: {:.2}", calculation(num1, num2, "-"));
    println!("Product {:.2}", calculation(num1, num2, "*"));
    println!("Quotient {:.2}", calculation(num1, num2, "/"));
}

#[cfg(test)]
mod tests {
    use super::*; // atau `use crate::calculation;` tergantung struktur file

    #[test]
    fn test_addition() {
        assert_eq!(calculation(64.3, 9.0, "+"), 73.3);
    }

    #[test]
    fn test_subtraction() {
        let result = calculation(64.3, 9.0, "-");
        assert_eq!(format!("{:.2}", result), "55.30");
    }

    #[test]
    fn test_multiplication() {
        let result = calculation(64.3, 9.0, "*");
        assert_eq!(format!("{:.2}", result), "578.70");
    }

    #[test]
    fn test_division() {
        let result = calculation(64.3, 9.0, "/");
        assert_eq!(format!("{:.2}", result), "7.14");
    }

    // Opsional: test floating point dengan toleransi
    #[test]
    fn test_division_approx() {
        let result = calculation(64.3, 9.0, "/");
        assert!((result - 7.144444444444444).abs() < 1e-10);
    }
}
