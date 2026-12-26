use std::io;

/*
Buatlah sebuah program yang memeriksa apakah seseorang diperbolehkan menaiki wahana roller coaster.
Terdapat beberapa persyaratan yang harus dipenuhi:
    ● Usia minimal harus 12 tahun.
    ● Tinggi badan harus lebih dari 150 cm.
    ● Jika memenuhi kedua persyaratan tersebut tetapi usianya masih di bawah 15 tahun, maka wajib didampingi oleh orang dewasa.
Pesan yang harus ditampilkan untuk setiap kondisi:
    1. Jika usia terlalu muda:
        Sorry, you're too young
    2. Jika tinggi badan tidak mencukupi:
        Sorry, you're not tall enough
    3. Jika usia di bawah 15 tahun dan tidak didampingi orang dewasa:
        Sorry, you need an adult with you
    4. Jika usia di bawah 15 tahun dan didampingi orang dewasa:
        You can ride with adult supervision!
    5. Jika usia 15 tahun atau lebih dan tinggi badan mencukupi:
        You can ride by yourself!
*/

fn validation(age: i32, height: i32, has_adult: bool) -> &'static str {
    if age < 12 {
        "Sorry, you're too young"
    } else {
        if height <= 150 {
            "Sorry, you're not tall enough"
        } else {
            if age < 15 {
                if has_adult {
                    "you can ride with an adult supervision"
                } else {
                    "Sorry you need an adult with you"
                }
            } else {
                "you can ride by yourself"
            }
        }
    }
}
fn main() {
    let mut age_input = String::new();
    let mut height_input = String::new();
    let mut adult_input = String::new();
    io::stdin().read_line(&mut age_input).unwrap();
    io::stdin().read_line(&mut height_input).unwrap();
    io::stdin().read_line(&mut adult_input).unwrap();
    let age: i32 = match age_input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid age");
            return;
        }
    };

    let height: i32 = match height_input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid height");
            return;
        }
    };

    let has_adult: bool = match adult_input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid input: please enter true or false");
            return;
        }
    };
    // Tulis kode kamu di bawah ini
    let result: &str = validation(age, height, has_adult);
    println!("{}", result);
}

#[cfg(test)]
mod test {
    use crate::validation;

    #[test]
    fn age_validation_test() {
        let age = 15;
        let height = 151;
        let has_adult = false;
        let result = validation(age, height, has_adult);
        assert_eq!("you can ride by yourself", result);
    }
}
