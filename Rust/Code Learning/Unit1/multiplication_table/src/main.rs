fn main() {
    for i in 1..=9{
        for j in 1..=i {
            print!("{}x{}={:<3} ", i, j, i * j);
        }
        println!();
    }
}
