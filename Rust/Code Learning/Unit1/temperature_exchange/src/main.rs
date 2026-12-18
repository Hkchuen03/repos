use std::io;

fn main() {
    println!("Please input a temperature: ");
    let t: f32 = read_f32();
    println!("{:>7.1} {:>7.1}", t, c_to_f(t));

    println!("{:>7.1} {:>7.1}", 0.0, c_to_f(0.0));
    println!("{:>7.1} {:>7.1}", 100.0, c_to_f(100.0));
    println!("{:>7.1} {:>7.1}", 32.0, f_to_c(32.0));
    println!("{:>7.1} {:>7.1}", 212.0, f_to_c(212.0));
}

fn f_to_c(f:f32) -> f32{
    (f - 32.0) * 5.0 / 9.0
}

fn c_to_f(c:f32) -> f32 {
    c * 9.0 / 5.0 + 32.0
}

fn read_f32() -> f32 {
    loop {
        let mut t = String::new();
        io::stdin().read_line(&mut t).expect("read failed");
        match t.trim().parse() {
            Ok(t) => return t,
            Err(_) => println!("Please input a temperature!"),
        }
    }
}