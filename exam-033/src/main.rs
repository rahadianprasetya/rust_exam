/*
Kamu diberikan kode yang mencetak angka dari 1 sampai 20 (termasuk angka 20).
Tugas kamu adalah menambahkan pernyataan if dan continue agar hanya angka genap (even numbers) yang dicetak, yaitu 2, 4, 6, dan
seterusnya.
*/
fn main() {
    for i in 1..=20 {
        if i % 2 != 0 {
            continue;
        }
        println!("{}", i);
    }
}
