use std::io;

/*
Buatlah program Rust yang menerima input dari pengguna.
Program harus menampilkan:
● T jika input sama dengan 1.
● F jika input tidak sama dengan 1.
Penting: Bandingkan input sebagai tipe data String. Jangan mengubahnya menjadi integer menggunakan .parse().
*/
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap_or_default();
    let user_input = input.trim();
    let result = if user_input == "1" { "T" } else { "F" };

    println!("{}", result);
}
