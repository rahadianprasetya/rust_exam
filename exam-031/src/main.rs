use std::io;

/*
Buatlah program yang menerima satu input berupa angka desimal bertipe double (dalam Rust menggunakan tipe data f64).
Gunakan perulangan while untuk membagi nilai input dengan angka 2 selama nilainya lebih besar atau sama dengan 3.5.
Setelah perulangan berhenti, tampilkan angka pertama yang nilainya sudah lebih kecil dari 3.5.
*/
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut number: f64 = input.trim().parse().unwrap();
    // Write your code below
    while number >= 3.5 {
        number /= 2.0
    }

    println!("{}", number);
}
