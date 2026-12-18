use std::collections::HashMap;

fn main() {
    //hashmap create and get
    {
        let mut scores = HashMap::new();
        scores.insert(String::from("Blue team"), 10);
        scores.insert(String::from("Yellow team"), 50);

        let team = String::from("Blue team");
        let s = scores.get(&team).copied().unwrap_or(0);
        println!("{} : {} scores", team, s);

        let red = scores.get("Red team").copied().unwrap_or(0);
        println!("Red team: {} scores", red);
        println!("Total team: {}", scores.len());

        for t in ["Yellow team", "Green team"] {
            match scores.get(t) {
                Some(s) => println!("{} : {} scores", t, s),
                None => println!("{} is not in the list!", t),
            }
        }
    }

    //hashmap visit
    {
        let mut scores = HashMap::new();
        scores.insert("Blue team", 20);
        scores.insert("Red team", 40);
        scores.insert("Yellow team", 30);
        scores.insert("Green team", 15);

        for (team, score) in &scores {
            println!("{} : {} score.", team, score);
        }
    }

    //hashmap cover
    {
        let mut scores = HashMap::new();
        scores.insert("Blue team", 15);
        scores.insert("Blue team", 25);
        println!("{:?}", scores);

        scores.entry("Yellow team").or_insert(50);
        scores.entry("Blue team").or_insert(10);

        println!("Blue team: {} score", scores["Blue team"]);
        println!("Yellow team: {} score", scores["Yellow team"]);
    }

    //example
    {
        let ballots = "John May John Karen Karen John May May Karen Karen";
        let mut votes = HashMap::new();

        for name in ballots.split_whitespace() {
            let count = votes.entry(name).or_insert(0);
            *count += 1;
        }

        for name in ["John", "Karen", "May"] {
            println!("{} has {} votes", name, votes[name]);
        }
    }
}
