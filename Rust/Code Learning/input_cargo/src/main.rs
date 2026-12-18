use std::io;

fn main() {
    println!("please enter your name: ");
    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("read falied");
    println!("Hello, {} !", name.trim());

    println!("please enter the first number: ");
    let a = get_number();
    println!("please second the first number: ");
    let b = get_number();
    println!("{} + {} = {}", a, b, a + b);
}

fn get_number() -> i32{
    let mut number = String::new();
    io::stdin().read_line(&mut number).expect("read falied");
    number.trim().parse::<i32>().expect("parse falied")
    
}
