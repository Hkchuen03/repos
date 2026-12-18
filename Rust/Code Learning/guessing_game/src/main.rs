use std::io;
use std::cmp::Ordering;

fn main() {
    println!("Guessing game");
    let secret_number = rand::random_range(1..=100);
    let mut count = 0;
    
    loop {
        println!("Please enter a number between 1 and 100");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("read failed");
//        let number:i32 = guess.trim().parse().expect("Not a number");
        println!("Your number is {}", guess.trim());
        let guess: i32 = match guess.trim().parse() {
            Ok(num) => {
                if num <= 100 && num > 0 {
                    num
                } else {
                    println!("The number must be between 1 and 100!");
                    continue;
                }
            },
            Err(_) => {
                println!("Please enter a number!");
                continue;
            }
        };
        count += 1;

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Less"),
            Ordering::Greater => println!("Greater"),
            Ordering::Equal => {
                println!("Equal in {}", count);
                break;
            }
        }
    }
}

