/*
Buatlah program Rust yang menerima input berupa usia pengguna.
Program tersebut akan menghitung dan menampilkan jumlah tahun yang masih tersisa hingga mencapai usia 120 tahun.
Format output harus mengikuti contoh yang diberikan.
Contoh:
    Jika pengguna memasukkan usia 25, maka output yang diharapkan adalah:
    95 years till 120
    Artinya, jika usia sekarang 25 tahun, maka masih ada 95 tahun lagi untuk mencapai usia 120 tahun.
*/

use std::io;
fn main() {
    // Tulis kode kamu di bawah ini
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap_or_default();

    let age = input.trim().parse::<i32>().unwrap_or_default();
    let selisih = 120 - age;
    println!("{} years till 120", selisih);
}
