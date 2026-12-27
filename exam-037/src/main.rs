use std::io;

/*
Buatlah program Rust yang dapat menerima jumlah input secara dinamis (dynamic number of input values).
Input pertama adalah sebuah angka yang menunjukkan berapa banyak angka yang akan dimasukkan setelahnya.
Input berikutnya berupa bilangan bulat (whole numbers).
Setelah semua angka berhasil dibaca, tampilkan hasil penjumlahan seluruh angka tersebut. Jangan ikut menjumlahkan angka pertama,
karena angka pertama hanya berfungsi sebagai penentu jumlah input.
Contoh
Input:
3
1
5
6
Output yang diharapkan:
12
Penjelasan
Angka pertama adalah 3, artinya ada 3 angka berikutnya yang harus dibaca.
Ketiga angka tersebut adalah:
● 1
● 5
● 6
Maka hasil penjumlahannya:
1 + 5 + 6 = 12
*/
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let count: i32 = input.trim().parse().unwrap();
    // Write your code below
    let mut sum = 0;
    for _ in 0..count {
        let mut number = String::new();
        io::stdin().read_line(&mut number).unwrap_or_default();
        let value: i32 = number.trim().parse().unwrap_or_default();
        sum += value;
    }
    println!("{}", sum);
}
