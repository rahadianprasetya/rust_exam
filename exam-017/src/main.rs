/*
Kamu diberikan sebuah kode program.
Variabel a dan b memiliki nilai yang belum ditentukan. Tugas kamu adalah mengisi kedua variabel tersebut sehingga kode di dalam pernyataan
if dapat dijalankan dan variabel c menghasilkan nilai 3.
Bonus: Cobalah temukan lebih dari satu kombinasi nilai yang dapat menghasilkan output tersebut!
*/
fn main() {
    let a: i32 = 13;
    let b: i32 = 11;
    // Jangan ubah kode di bawah baris ini
    let mut c: i32 = 0;
    if a >= b && !(b < 10) {
        c = 2;
    }
    c += 1;
    println!("c = {}", c);
}
