/*
Buatlah sebuah fungsi bernama get_user_info yang mengembalikan sebuah tuple berisi nama, umur, dan alamat email pengguna.
Fungsi tersebut harus memiliki deklarasi (signature) berikut:
fn get_user_info() -> (String, i32, String)
Di dalam fungsi tersebut, buatlah tiga variabel berikut:
    ● name: bertipe String dengan nilai awal "Bob".
    ● age: bertipe i32 dengan nilai awal 25.
    ● email: bertipe String dengan nilai awal "bob@example.com".
Kembalikan ketiga nilai tersebut dalam bentuk sebuah tuple.
Di dalam fungsi main, panggil fungsi get_user_info dan lakukan destructuring terhadap tuple yang dikembalikan menjadi tiga variabel
terpisah bernama name, age, dan email.
*/
fn get_user_info() -> (String, i32, String) {
    // Create name, age, and email variables here
    let name = String::from("Bob");
    let age = 25;
    let email = String::from("bob@Example.com");
    // Return the tuple
    (name, age, email)
}
fn main() {
    // Call get_user_info and destructure the returned tuple
    let result = get_user_info();
    // Print the values
    println!("{:?}", result);
}
