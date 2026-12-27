/*
Buatlah program Rust yang menunjukkan konsep shadowing. Ikuti langkah-langkah berikut:
1. Deklarasikan variabel bernama x dan berikan nilai awal 5.
2. Cetak nilai x ke console dengan format: x is: …
3. Lakukan shadowing pada variabel x dengan nilai baru, yaitu nilai x sebelumnya ditambah 3, di dalam sebuah scope baru.
4. Cetak nilai x yang sudah di-shadowing dengan format: x is: …
5. Terakhir, cetak nilai x yang berada di luar scope dengan format: x is: …
*/
fn main() {
    // Declare x and initialize it with 5
    let x = 5;
    // Print the value of x
    println!("x is {}", x);
    {
        // Shadow x with the original x plus 3
        let x = x + 3;
        // Print the value of the shadowed x
        println!("x is {}", x);
    }
    // Print the value of outer x
    println!("x is {}", x);
}
