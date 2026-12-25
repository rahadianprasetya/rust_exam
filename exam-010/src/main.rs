/*
Tuliskan kode untuk menginisialisasi tiga variabel berikut:
    ● a bertipe i32 dengan nilai 9.
    ● b bertipe f64 dengan nilai 2.6.
    ● c bertipe i32 dengan nilai 11.
Setelah itu, inisialisasikan variabel-variabel berikut:
    1. d bertipe i32, yang akan menyimpan hasil operasi modulo dari a dengan 2.
    2. e bertipe i32, yang akan menyimpan hasil operasi modulo dari a dengan 3.
    3. f bertipe f64, yang akan menyimpan hasil operasi modulo dari b dengan 1.5.
    4. g bertipe f64, yang akan menyimpan hasil operasi modulo dari b dengan 3.9.
    5. h bertipe i32, yang akan menyimpan hasil operasi modulo dari c dengan 10.
Perhatikan hasilnya dan amati bagaimana perbedaan nilai bilangan yang dibagi (dividend) dan pembagi (divisor) memengaruhi hasil operasi
modulo.
*/
fn main() {
    // Tulis kode kamu di bawah ini
    let a = 9;
    let b = 2.6;
    let c = 11;
    let d = a % 2;
    let e = a % 3;
    let f = b % 1.5;
    let g = b % 3.9;
    let h = c % 10;
    // Jangan ubah baris kode di bawah ini
    println!("a = {}", a);
    println!("b = {}", b);
    println!("c = {}", c);
    println!("d = {}", d);
    println!("e = {}", e);
    println!("f = {}", f);
    println!("g = {}", g);
    println!("h = {}", h);
}
