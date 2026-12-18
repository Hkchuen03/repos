use std::io;

fn series(r1: f64, r2: f64) -> f64 {
    r1 + r2
}

fn parallel(r1: f64, r2: f64) -> f64 {
    r1 * r2 / (r1 + r2)
}

fn read_f64() -> f64 {
    loop {
        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("read failed");
        match s.trim().parse() {
            Ok(v) => return v,
            Err(_) => println!("The input must be a number! Please input again:"),
        }
    }
}

fn main() {
    println!("Please input the first number");
    let r1: f64 = read_f64();
    println!("Please input the second number");
    let r2: f64 = read_f64();
    println!("The series is {:.2}", series(r1, r2));
    println!("The parallel is {:.2}", parallel(r1, r2));
}
