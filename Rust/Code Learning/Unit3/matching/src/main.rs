enum Coin {
    One,
    Five,
    Ten,
    Fifty,
}

fn value(coin: &Coin) -> u32 {
    match coin {
        Coin::One => {
            println!("one coin, saving!");
            1
        }
        Coin::Five => 5,
        Coin::Ten => 10,
        Coin::Fifty => 50,
    }
}

fn greet(names: &[&str], i: usize) {
    let Some(name) = names.get(i) else {
        println!("No. {} can not find", i);
        return;
    };
    println!("No. {}: {}, Hello!", i, name);
}

fn main() {
    let pocket = [Coin::Fifty, Coin::Ten, Coin::Five, Coin::One, Coin::One];
    let mut total = 0;
    for c in &pocket {
        total += value(c);
    }
    println!("Here have total {} dollar in the pocket", total);

    {
        let config_max = Some(3);
        if let Some(max) = config_max {
            println!("The maximum setting is {}", max);
        }

        let nothing: Option<i32> = None;
        if let Some(max) = nothing {
            println!("The maximum setting is {}", max);
        } else {
            println!("Not maximum");
        }
    }

    {
        let names = ["John", "Andy", "Tommy"];
        greet(&names, 2);
        greet(&names, 7);
    }
    //matches use way
    {
        for ch in ['b', '8', 'B'] {
            println!("Is {} a lower case? {}", ch, matches!(ch, 'a'..='z'));
        }
        let x = Some(3);
        println!("Isn't x none? {}", matches!(x, Some(_)));
        let n = 155;
        println!("{} is between 10 and 20? {}", n, matches!(n, 10..=20));
    }
}
