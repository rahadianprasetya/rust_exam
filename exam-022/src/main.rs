/*
Buatlah program Rust yang menggunakan makro print! dan println! untuk menampilkan output berikut:
    1. Cetak teks "Hello, " dan "Coddy!" pada baris yang sama.
    2. Cetak teks "Rust is fun!" pada baris baru menggunakan println!.
Gunakan variabel yang sudah diberikan di dalam makro print! dan println!.
*/
fn main() {
    let hello = "Hello, ";
    let coddy = "Coddy!";
    let rust_is_fun = "Rust is fun!";
    // Write your code below
    print!("{}{}\n", hello, coddy);
    println!("{rust_is_fun}");
}
