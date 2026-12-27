/*
Buatlah program Rust yang menggunakan labeled loops (label pada perulangan) untuk menemukan pasangan angka pertama (i, j) yang
memenuhi dua kondisi berikut:
1. Jumlah kedua angka (sum) harus lebih besar dari 10.
2. Hasil perkalian kedua angka (product) harus merupakan kelipatan 12, artinya hasil perkalian tersebut dapat dibagi 12 tanpa sisa.
Program harus melakukan iterasi dengan ketentuan:
● Nilai i dimulai dari 1 sampai 20.
● Nilai j dimulai dari 1 sampai 20.
Ketika menemukan pasangan angka pertama yang memenuhi kedua kondisi tersebut:
● Cetak pasangan angka dengan format (i, j).
● Hentikan seluruh perulangan, termasuk perulangan luar (outer loop), menggunakan break dengan label.
*/
fn main() {
    'outer: for i in 1..=20 {
        for j in 1..=20 {
            // Your logic here
            let sum = i + j;
            let product = i * j;

            if sum > 10 && product % 12 == 0 {
                println!("({}, {})", i, j);
                break 'outer;
            }
        }
    }
}
