fn main() {
    let mut a:u32 = 0;
    let mut b:u32 = 1;

    for i in 1..=20 {
        print!("{} ", b);
        if i % 5 == 0 {
            println!();
        }    
        let next:u32 = a + b;
        a = b;
        b = next;

    }
}
