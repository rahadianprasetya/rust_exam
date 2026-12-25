/*
Mari kita buat sebuah program untuk menentukan apakah kondisi cuaca hari ini cocok untuk menghasilkan energi menggunakan panel surya
(solar panel).
Inisialisasikan variabel-variabel berikut:
    ● is_sunny dengan nilai true (cuaca cerah).
    ● wind_speed dengan nilai 5.4 (kecepatan angin).
    ● temperature dengan nilai 23 (suhu udara).
    ● solar_panel_output dengan nilai 9 (output energi panel surya).
    ● is_cloudy dengan nilai false (tidak berawan).
Buatlah satu ekspresi logika yang memeriksa SEMUA kondisi berikut:
    1. Cuaca sedang cerah.
    2. Kecepatan angin kurang dari 10.
    3. Output energi panel surya kurang dari 15.
    4. Suhu udara lebih dari 20 ATAU tidak ada awan.
*/
fn main() {
    // Inisialisasi variabel
    // Ganti nilai placeholder di bawah ini dengan nilai sesuai instruksi
    let is_sunny: bool = true;
    let wind_speed: f64 = 5.4;
    let temperature: i32 = 23;
    let solar_panel_output: i32 = 9;
    let is_cloudy: bool = false;
    // Ekspresi logika lengkap
    // Ganti placeholder di bawah ini dengan kondisi logika yang lengkap
    let result: bool = is_sunny
        && (wind_speed < 10.0)
        && (solar_panel_output < 15)
        && (temperature > 20 || !is_cloudy);
    // Jangan hapus baris kode di bawah ini
    println!("Checking conditions for solar energy production...");
    println!("1. Is it sunny? {}", is_sunny);
    println!("2. Is wind speed safe? {}", (wind_speed < 10.0));
    println!("3. Can panels produce more? {}", (solar_panel_output < 15));
    println!(
        "4. Is temperature good OR no clouds? {}",
        (temperature > 20 || !is_cloudy)
    );
    println!(
        "Final result - Good day for solar energy production: {}",
        result
    );
}
