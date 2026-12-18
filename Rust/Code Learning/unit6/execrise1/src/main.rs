use std::collections::HashMap;

fn mean(v: &[i32]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }

    let mut sum = 0;
    let mut sum2 = 0;
    for x in v {
        sum += *x;
        sum2 += x;
    }
    println!("sum : {}, sum2 : {}", sum, sum2);
    Some(sum as f64 / v.len() as f64)
}

fn median(v: &[i32]) -> f64 {
    let mut s = v.to_vec();
    s.sort();
    let n = s.len();
    if s.len() % 2 == 0 {
         (s[n / 2 - 1] + s[n / 2]) as f64 / 2.0
    } else {
        s[n / 2] as f64
    }
}

fn mode(v: &[i32]) -> i32{
    let mut counts = HashMap::new();
    for x in v {
        *counts.entry(*x).or_insert(0) += 1;
    }

    let mut best = v[0];
    let mut best_count = 0;

    for x in v {
        if counts[x] > best_count {
            best_count = counts[x];
            best = *x;
        }
    }
    best
}

fn main() {
    let scores: Vec<i32> = vec![90, 75, 60, 100, 75, 95, 80, 78, 100];
    let none: Vec<i32> = Vec::new();
    //let average = mean(&scores);
    //println!("The mean : {:.1}", average);
    match mean(&none) {
        Some(m) => println!("The mean : {:.1}", m),
        None => println!("There is a empty list"),
    }

    println!("The mean : {:?}", mean(&scores));

    println!("The median : {:?}", median(&scores));

    println!("The best : {}", mode(&scores));

}
