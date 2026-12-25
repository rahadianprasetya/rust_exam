/*
Buatlah sebuah program Rust yang menunjukkan cara kerja Type Inference, yaitu kemampuan Rust untuk menentukan tipe data variabel
secara otomatis berdasarkan nilai yang diberikan.
Deklarasikan dan inisialisasikan variabel-variabel berikut tanpa menuliskan anotasi tipe data secara eksplisit:
    1. Variabel bernama quantity dengan nilai 10.
    2. Variabel bernama price dengan nilai 99.99.
    3. Variabel bernama message dengan nilai "Coddy is awesome!".
    4. Variabel bernama is_available dengan nilai true.
Setelah mendeklarasikan variabel-variabel tersebut, gunakan println!() untuk menampilkan nilainya ke konsol.
Perhatikan bagaimana Rust menentukan tipe data setiap variabel secara otomatis berdasarkan nilai yang diberikan.
*/
fn main() {
    // Deklarasikan variabel di sini
    let quantity = 10;
    let price = 99.99;
    let message = "Coddy is awesome";
    let is_available = true;
    // Tampilkan nilai variabel
    println!("Quantity: {}", quantity);
    println!("Price: {}", price);
    println!("Message: {}", message);
    println!("Is available: {}", is_available);
}
