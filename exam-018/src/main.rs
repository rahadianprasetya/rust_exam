use std::io;

/*
Kamu diberikan sebuah kode program yang menerima input berupa angka yang menunjukkan kecepatan angin (wind speed) dan
menyimpannya ke dalam variabel bernama wind.
Catatan: Pada pelajaran berikutnya, kita akan mempelajari cara menerima input dari pengguna. Untuk saat ini, jangan mengubah baris kode
pertama yang sudah disediakan.
Tugas kamu adalah menginisialisasi variabel status berdasarkan kondisi berikut:
1. "Calm" jika nilai wind lebih kecil dari 8.
2. "Breeze" jika nilai wind berada di antara 8 dan 31 (termasuk 8 dan 31).
3. "Gale" jika nilai wind berada di antara 32 dan 63 (termasuk 32 dan 63).
4. "Storm" untuk kondisi lainnya.
*/
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let wind: i32 = input.trim().parse().unwrap();
    // Ganti baris di bawah ini dengan ekspresi if-else
    // yang menentukan status berdasarkan nilai wind
    let status = if (0..=7).contains(&wind) {
        "Calm"
    } else if (8..=31).contains(&wind) {
        "Breeze"
    } else if (32..=63).contains(&wind) {
        "Gale"
    } else {
        "Storm"
    };
    // Jangan ubah baris kode di bawah ini
    println!("status = {}", status);
}

#[cfg(test)]
mod test {
    #[test]
    fn run_test() {
        let wind: i32 = 7;
        // Ganti baris di bawah ini dengan ekspresi if-else
        // yang menentukan status berdasarkan nilai wind
        let status = if (0..=7).contains(&wind) {
            "Calm"
        } else if (8..=31).contains(&wind) {
            "Breeze"
        } else if (32..=63).contains(&wind) {
            "Gale"
        } else {
            "Storm"
        };
        // Jangan ubah baris kode di bawah ini
        println!("status = {}", status);
        assert_eq!("Calm", status);
    }
}
