/*
Buatlah sebuah program yang menerima satu input berupa angka. Angka yang dimasukkan menunjukkan berapa kali fungsi di bawah ini
harus dijalankan.
Buat sebuah fungsi yang bertugas menghitung jumlah seluruh angka dari 1 sampai 1000 (termasuk keduanya), kemudian mencetak
hasilnya. Kamu bebas memberikan nama pada fungsi tersebut.
Catatan! Sebagai konvensi yang disarankan, tuliskan deklarasi fungsi sebelum bagian pemanggilan atau eksekusi fungsi di dalam
kode.
*/

use std::io;
// Function declaration
fn sum_numbers() {
    // Complete Function
    let mut sum = 0;

    for i in 1..=1000 {
        sum += i;
    }

    println!("{}", sum);
}
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: i32 = input.trim().parse().unwrap();
    for _ in 0..n {
        // Call the function n times
        sum_numbers();
    }
}
