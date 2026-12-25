/*
Deklarasikan variabel-variabel berikut dengan tipe data dan nilai yang sesuai:
    1. Variabel bertipe i32 dengan nama count dan nilai 10.
    2. Variabel bertipe f64 dengan nama total dan nilai 150.75.
    3. Variabel bertipe char dengan nama grade dan nilai 'A'.
    4. Variabel bertipe bool dengan nama is_active dan nilai false.
    5. Variabel bertipe String dengan nama user_name dan nilai "Bob123".
Setelah mendeklarasikan semua variabel tersebut, gunakan println!() untuk menampilkan nilai setiap variabel ke konsol dengan format
berikut:
*/

fn main() {
    // Deklarasikan variabel di sini
    let count: i32 = 10;
    let total: f64 = 150.75;
    let grade: char = 'A';
    let is_active: bool = false;
    let user_name: &str = "Bob123";
    // Tampilkan nilai variabel
    println!("Count: {}", count);
    println!("Total: {}", total);
    println!("Grade: {}", grade);
    println!("Active: {}", is_active);
    println!("User Name: {}", user_name);
}
