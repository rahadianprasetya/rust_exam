use std::io;

/*
Buatlah program Rust yang mensimulasikan sebuah penghitung sederhana (counter).
Program harus menggunakan infinite loop untuk terus menambah nilai penghitung dan mencetak nilainya. Perulangan akan berhenti ketika
nilai counter mencapai angka tertentu yang ditentukan oleh input pengguna.
Langkah-langkah program
1. Inisialisasi variabel mutable bernama counter dengan nilai awal 0.
2. Gunakan perulangan tanpa batas (loop) untuk terus menjalankan perintah di dalamnya.
3. Pada setiap iterasi, tambahkan nilai counter sebanyak 1.
4. Di dalam perulangan, cetak nilai counter saat ini.
5. Periksa apakah nilai counter sudah sama dengan nilai batas yang diberikan pengguna (limit).
6. Jika sama, gunakan break untuk menghentikan perulangan.
*/
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let limit: i32 = input.trim().parse().unwrap();
    let mut counter = 0;
    // Write your code below
    loop {
        counter += 1;

        println!("Count: {}", counter);

        if counter == limit {
            break;
        }
    }
}
