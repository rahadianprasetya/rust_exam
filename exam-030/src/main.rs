/*
Bacalah sebuah bilangan integer n (kode awal sudah menangani proses pembacaan input).
Gunakan perulangan for untuk mencetak teks "Hello Coddy: " diikuti dengan nilai i untuk setiap angka mulai dari 3 sampai n, termasuk
kedua angka tersebut.
Contoh 1:
Jika nilai n adalah 6, output yang diharapkan:
    Hello Coddy: 3
    Hello Coddy: 4
    Hello Coddy: 5
    Hello Coddy: 6
Contoh 2:
Jika nilai n adalah 27, perulangan akan mencetak 25 baris, mulai dari Hello Coddy: 3 sampai Hello Coddy: 27.
*/
use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: i32 = input.trim().parse().unwrap();
    // Tulis kode kamu di bawah ini
    for i in 3..=n {
        println!("Hello Coddy: {}", i);
    }
}
