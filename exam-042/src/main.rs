/*
Setiap test case memiliki tiga input.
● Input pertama menunjukkan berapa kali perulangan akan dilakukan (iterations).
● Dua input terakhir merupakan angka yang akan digunakan dalam operasi perhitungan.
Buatlah sebuah fungsi yang menerima dua argumen dan mengembalikan angka yang lebih besar dari keduanya. Jika kedua angka memiliki
nilai yang sama, cukup kembalikan salah satunya.
Lakukan perulangan sebanyak iterations kali. Pada setiap perulangan, lakukan langkah-langkah berikut:
1. Panggil fungsi dengan memberikan num1 dan num2 sebagai argumen, kemudian simpan hasilnya ke dalam sebuah variabel.
2. Bagi angka yang lebih besar dari kedua angka tersebut dengan 2, kemudian ganti nilai variabel asal yang memiliki angka lebih besar
dengan hasil pembagian tersebut.
3. Cetak nilai baru tersebut.
4. Lanjutkan proses sampai jumlah perulangan mencapai iterations atau salah satu angka memiliki nilai lebih kecil dari 2.
Catatan: Kerangka dasar (skeleton) kode sudah disediakan untuk kamu!
*/

use std::io;
fn bigger(arg1: f64, arg2: f64) -> f64 {
    // Complete the function
    if arg1 > arg2 { arg1 } else { arg2 }
}
fn main() {
    let mut input_iter = String::new();
    let mut input_num1 = String::new();
    let mut input_num2 = String::new();
    io::stdin().read_line(&mut input_iter).unwrap();
    io::stdin().read_line(&mut input_num1).unwrap();
    io::stdin().read_line(&mut input_num2).unwrap();
    let iter: i32 = input_iter.trim().parse().unwrap();
    let mut num1: f64 = input_num1.trim().parse().unwrap();
    let mut num2: f64 = input_num2.trim().parse().unwrap();
    for _ in 0..iter {
        // Write your code below
        if num1 < 2.0 || num2 < 2.0 {
            break;
        }
        let result = bigger(num1, num2);

        if num1 >= num2 {
            num1 = result / 2.0;
            println!("{}", num1);
        } else {
            num2 = result / 2.0;
            println!("{}", num2);
        }
    }
}
