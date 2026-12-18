fn main() {
    let mut sum:u32 = 0;
    for i in (2..=100).step_by(2) {
        sum += i;
    }
    println!("1~100的偶數之和是 {}", sum);

    let temps = [28, 30, 31, 29, 27, 26, 30];
    let mut sum = 0;
    for t in temps {
        sum += t;
    }
    println!("{:.1}", sum as f64/temps.len() as f64);

    let mut money: u32 = 0;
    let mut count: u8 = 0;
    while money < 1000 {
        count += 1;
        money += 150;
    }
    println!("{}次和{}元", count, money);
}
