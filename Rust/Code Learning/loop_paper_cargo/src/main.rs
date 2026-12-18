fn main() {
    let mut count:u8 = 0;
    let mut number:u32 = 1;
    loop {
        count += 1;
        number *= 2;
        if number >= 1000 {
            break;
        }
    }
    println!("翻倍{}次,最後是{}",count,number);

    let mut squre_number:u32 = 1;
    loop {
        if squre_number * squre_number >= 500 {
            break;
        }
        squre_number += 1;
    }
    print!("第一個大於500的平方數是{}", squre_number);
}
