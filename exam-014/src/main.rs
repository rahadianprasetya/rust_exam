/*
Kamu diminta untuk memberikan nilai bilangan bulat (integer) kepada variabel b1 dan b2 sehingga variabel b3 menghasilkan nilai true
berdasarkan ekspresi berikut:
Ekspresi:
b3 = !((b1 + b2) > (b1 * b2))
*/
fn main() {
    // Tulis kode kamu di bawah ini
    let b1 = 9;
    let b2 = 8;
    let b3 = !((b1 + b2) > (b1 * b2));
    // Jangan ubah baris kode di bawah ini
    println!("b3 = {}", b3);
}
