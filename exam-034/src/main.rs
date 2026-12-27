use std::io;

/*
Buatlah program yang mencetak sebuah persegi panjang (rectangle) menggunakan karakter bintang (*) berdasarkan nilai width (lebar) dan
height (tinggi) yang diberikan oleh pengguna.
Input

Program menerima dua bilangan integer:
● width: Menentukan jumlah bintang dalam setiap baris.
● height: Menentukan jumlah baris yang akan dicetak.
Kode awal sudah menangani proses pembacaan kedua input tersebut.
Contoh 1
Jika:
● width = 5
● height = 3
Maka output:
*****
*****
*****
*/
fn main() {
    let mut width_input = String::new();
    let mut height_input = String::new();
    io::stdin().read_line(&mut width_input).unwrap();
    io::stdin().read_line(&mut height_input).unwrap();
    let width: i32 = width_input.trim().parse().unwrap();
    let height: i32 = height_input.trim().parse().unwrap();
    // Write your code below
    for _ in 0..height {
        for _ in 0..width {
            print!("*");
        }
        println!();
    }

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: i32 = input.trim().parse().unwrap(); // contoh: 5
    //
    // Bagian naik: 1 sampai n
    for i in 1..=n {
        for _ in 0..i {
            print!("*");
        }
        println!();
    }

    // Bagian turun: n sampai 1
    for i in (1..=n).rev() {
        for _ in 0..i {
            print!("*");
        }
        println!();
    }
}
