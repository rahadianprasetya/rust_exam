/*
Buatlah program Rust yang menunjukkan cara kerja Type Casting, yaitu proses mengubah suatu nilai dari satu tipe data ke tipe data lainnya
secara eksplisit.
Lakukan langkah-langkah berikut:
    1. Deklarasikan variabel bertipe f64 dengan nama price dan berikan nilai awal 99.99.
    2. Konversikan variabel price menjadi tipe data i32, kemudian simpan hasil konversinya ke dalam variabel baru bernama int_price.
    3. Gunakan println!() untuk menampilkan nilai variabel price dan int_price ke konsol.
*/
fn main() {
    // Deklarasikan dan inisialisasikan variabel
    let price: f64 = 99.99;
    let int_price: i32 = price as i32;
    // Tampilkan nilai variabel
    println!("Price: {}", price);
    println!("Int Price: {}", int_price);
}
