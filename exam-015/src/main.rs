/*
Diberikan sebuah potongan kode berikut. Tugas kamu adalah memberikan nilai Boolean (true atau false) kepada variabel b1, b2, dan b3
sehingga variabel b4 menghasilkan nilai true.
Variabel b4 dihitung menggunakan logika berikut:
    ● Melakukan operasi AND (&&) antara b1, b2, dan hasil NOT (!) dari b3.
    ● Agar b4 bernilai true, semua bagian dari operasi AND harus bernilai true.
*/
fn main() {
    let b1: bool = true;
    let b2: bool = true;
    let b3: bool = true;
    // b4 = true
    let b4: bool = b1 && b2 && (!b3);
    println!("b4 = {}", b4);
}
