/*
Buatlah sebuah program yang menerima dua angka sebagai input. Kedua angka yang dimasukkan akan menjadi argumen (arguments) untuk
sebuah fungsi.
Buat sebuah fungsi yang menerima dua argumen, menghitung hasil perkalian keduanya, kemudian mencetak hasilnya. Kamu bebas
memberikan nama pada fungsi tersebut.
Panggil fungsi tersebut menggunakan kedua angka yang telah dimasukkan sebagai input.
Catatan! Dalam kode, tuliskan deklarasi fungsi sebelum bagian pemanggilan atau eksekusi fungsi.
*/

use std::io;
// Function declaration

fn calc(a: i32, b: i32) -> i32 {
    a * b
}

fn main() {
    let mut input_a = String::new();
    let mut input_b = String::new();
    io::stdin().read_line(&mut input_a).unwrap();
    io::stdin().read_line(&mut input_b).unwrap();
    let a: i32 = input_a.trim().parse().unwrap();
    let b: i32 = input_b.trim().parse().unwrap();
    // Call the function with a and b as arguments
    let result = calc(a, b);
    println!("{}", result);
}
