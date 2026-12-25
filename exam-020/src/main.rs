/*
Kamu diberikan sebuah program yang menerima input berupa dua angka, yaitu n1 dan n2, serta sebuah karakter teks bernama op yang
menunjukkan operator matematika.
Catatan: Pada pelajaran berikutnya, kita akan mempelajari cara menerima input dari pengguna. Untuk saat ini, jangan mengubah tiga baris
pertama yang sudah disediakan.
Kemungkinan nilai untuk variabel op adalah:
● "+" : Penjumlahan
● "-" : Pengurangan
● "/" : Pembagian
● "*" : Perkalian
Tugas kamu adalah menentukan nilai variabel result berdasarkan kondisi berikut:
1. Jika op bernilai "+", isi result dengan hasil n1 + n2.
2. Jika op bernilai "-", isi result dengan hasil n1 - n2.
3. Jika op bernilai "/", isi result dengan hasil n1 / n2.
4. Jika op bernilai "*", isi result dengan hasil n1 * n2.
*/

use std::io;

fn operation(operator: &str, n1: f64, n2: f64) -> f64 {
    match operator {
        "+" => n1 + n2,
        "-" => n1 - n2,
        "/" => n1 / n2,
        "*" => n1 * n2,
        _ => 0.0,
    }
}

fn main() {
    let mut n1_input = String::new();
    let mut n2_input = String::new();
    let mut op_input = String::new();
    io::stdin().read_line(&mut n1_input).unwrap();
    io::stdin().read_line(&mut n2_input).unwrap();
    io::stdin().read_line(&mut op_input).unwrap();
    let n1: f64 = n1_input.trim().parse().unwrap();
    let n2: f64 = n2_input.trim().parse().unwrap();
    let op = op_input.trim();
    // Tulis kode kamu di bawah ini, gunakan n1, n2, dan op
    let result: f64 = operation(op, n1, n2);
    println!("{}", result);
}

#[cfg(test)]
mod test {
    use crate::operation;

    #[test]
    fn operation_test() {
        let n1: f64 = 1.0;
        let n2: f64 = 2.0;
        let op = "+";
        let result: f64 = operation(op, n1, n2);
        println!("{}", result);
        assert_eq!(3.0, result);
    }
}
