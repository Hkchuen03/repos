fn main() {
    //ways for string creating
    {
        let mut s = String::new();
        s.push_str("Hello");
        s.push('!');
        let t = "Rust".to_string();
        let u = String::from("World");
        println!("{}/{}/{}", s, t, u);
    }

    //mix two strings
    {
        let s1 = String::from("Hello, ");
        let s2 = String::from("World!");
        let s3 = s1 + &s2;
        println!("{}", s3);
    }

    //format way
    {
        let year = String::from("2026");
        let month = String::from("12");
        let day = String::from("11");
        let date = format!("{}-{}-{}", year, month, day);
        println!("The date: {}", date);
        println!("{}-{}-{}", year, month, day);
    }

    //get char in string, count for number of word, len for bytes
    {
        let en = "hello";
        let zh = "你好";
        println!("hello : {} 個位元組, {} 個字", en.len(), en.chars().count());
        println!("你好 : {} 個位元組, {} 個字", zh.len(), zh.chars().count());
        print!(" 你 的位元組: ");
        for b in "你".bytes() {
            print!("{} ", b);
        }
        println!();

    }

    //handle zh
    {
        let s = "你好Rust";
        for c in s.chars() {
            print!("[{}]", c);
        }
        println!();

        let mut reversed = String::new();
        for c in s.chars().rev() {
            reversed.push(c);
        }
        println!("Reversed: {}", reversed);
        println!("The second word: {:?}", s.chars().nth(1));
        println!("The fourth word: {:?}", s.chars().nth(3));
    }
}
