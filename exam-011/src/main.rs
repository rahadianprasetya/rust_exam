/*
Kamu diberikan sebuah kode yang sudah berisi inisialisasi variabel count. Jangan hapus baris kode tersebut!
Tugas kamu adalah menambahkan operasi aritmatika berikut secara berurutan:
    1. Tambahkan nilai 4 ke variabel count.
    2. Kalikan nilai count dengan 2.
    4. Kurangi nilai count sebanyak 1.
Gunakan Arithmetic Shortcuts (operator aritmatika singkat) untuk melakukan operasi tersebut.
*/
fn main() {
    let mut count: i32 = 0;
    // Tulis kode kamu di bawah ini
    count += 4;
    count *= 2;
    count -= 1;
    // Jangan ubah baris kode di bawah ini
    println!("count = {}", count);
}
