//https://doc.rust-lang.ru/book/ch02-00-guessing-game-tutorial.html
use std::io;
use rand::random_range;
use std::cmp::Ordering;
fn main() {
    loop {
        println!("Угадай число");
        let mut guess_str = String::new();
        let mut guess = 0_u32;
        let exit = String::from("exit");
        let max = 3_u32;
        let min = 1_u32;
        println!("Впиши число от {} до {} или exit для выхода", &min, &max);
        loop {
            guess_str = String::new();
            io::stdin()
                .read_line(&mut guess_str)
                .expect("Ошибка чтения ввода");
            match guess_str.trim().cmp(&exit) {
                Ordering::Less => {}
                Ordering::Greater => {},
                Ordering::Equal => break,
            };
            println!("{guess_str}!={exit}");
            guess = match guess_str.trim().parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("Введите цифру");
                    continue;
                }
            };
            match guess.cmp(&min) {
                Ordering::Less => {
                    println!("Введённое число меньше {}", &min);
                    println!("Впиши число от {} до {}", &min, &max);
                    continue;
                }
                Ordering::Greater => {},
                Ordering::Equal => {},
            };
            match guess.cmp(&max) {
                Ordering::Greater => {
                    println!("Ввёденное число больше {}", &max);
                    println!("Впиши число от {} до {}", &min, &max);
                    continue;
                }
                Ordering::Less => {},
                Ordering::Equal => {},
            };
            break;
        }
        match guess_str.trim().cmp(&exit) {
            Ordering::Less => {}
            Ordering::Greater => {},
            Ordering::Equal => break,
        };
        let secret_number = random_range(1..=3);
        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("Победа! Цифры равны");
                break;
            },
            Ordering::Less => println!("Проигрыш! Цифры не равны {}!={}", &secret_number, &guess),
            Ordering::Greater => println!("Проигрыш! Цифры не равны {}!={}", &secret_number, &guess),
        }
    }
}
