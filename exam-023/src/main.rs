use std::io;

/*
Buatlah program Rust yang menerima input dari pengguna (berupa nama), kemudian menampilkan tulisan Hello, diikuti dengan nama yang
dimasukkan pengguna dan tanda seru (!) di bagian akhir.
Contoh:
Jika pengguna memasukkan nama Bob, output yang diharapkan adalah:
  Hello, Bob!
*/
fn main() {
    println!("Enter your name:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap_or_default();
    let name = input.trim();
    println!("Hello, {}!", name);
}
