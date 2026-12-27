/*
Kamu diberikan kode yang mencetak angka dari 1 sampai 20 (termasuk angka 20).
Tugas kamu adalah menambahkan pernyataan if dan break agar hanya angka dari 1 sampai 15 yang dicetak.
Perulangan harus dihentikan sebelum mencetak angka 16 sampai 20
*/
fn main() {
    for i in 1..=20 {
        if i > 15 {
            break;
        }
        println!("{}", i);
    }
}
