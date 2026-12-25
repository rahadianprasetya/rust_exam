use std::io;

/*
match
Buatlah sebuah program yang menerima nomor bulan (1 untuk Januari, 2 untuk Februari, dan seterusnya), kemudian menampilkan musim
(season) yang sesuai dengan bulan tersebut.
Gunakan pernyataan match untuk menentukan musim berdasarkan nomor bulan.
Daftar musim dan bulan yang sesuai:
    ● "Winter" (Musim Dingin): Desember (12), Januari (1), Februari (2).
    ● "Spring" (Musim Semi): Maret (3), April (4), Mei (5).
    ● "Summer" (Musim Panas): Juni (6), Juli (7), Agustus (8).
    ● "Autumn" (Musim Gugur): September (9), Oktober (10), November (11).
Tetapkan teks bahasa Inggris yang persis sama ke dalam variabel season, sehingga program dapat menampilkan hasil, misalnya status =
Spring.

*/
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let month: i32 = input.trim().parse().unwrap();
    // Tulis kode kamu di bawah ini
    let season = match month {
        12 | 1 | 2 => "Winter",
        3..=5 => "Spring",
        6..=8 => "Summer",
        9..=11 => "Autum",
        _ => "Invalid month",
    };
    // Jangan ubah baris kode di bawah ini
    println!("status = {}", season);
}

#[cfg(test)]
mod test {
    #[test]
    fn run_test() {
        let month: i32 = 10;
        // Tulis kode kamu di bawah ini
        let season = match month {
            12 | 1 | 2 => "Winter",
            3..=5 => "Spring",
            6..=8 => "Summer",
            9..=11 => "Autum",
            _ => "Invalid month",
        };
        // Jangan ubah baris kode di bawah ini
        println!("status = {}", season);
        assert_eq!("Autum", season);
    }
}
