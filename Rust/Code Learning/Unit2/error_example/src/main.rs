fn shout(s: &str) {
    println!("{} ! !", s);
}

fn show(s: &str) {
    println!("{}", s);
}

fn add_excel(s: &mut String) {
    s.push('!');
}

fn make_title() -> String { //-> &str
    let s = String::from("the first chapter");
    s //&s
}

fn main() {
    {
        let a = String::from("Apple");
        let b = &a;
        println!("Frist error");
        println!("{} {}", a, b); 
    }
    {
        let name = String::from("John");
        shout(&name);
        println!("Good Bye, {}", name);
    }
    {
        let s = String::from("Add oil");
        for _ in 0..3 {
            show(&s);
        }
    }
    {
        let mut s = String::from("hi");
        add_excel(&mut s);
        println!("{}", s);
    }
    {
        let mut s = String::from("hi");
        s.push_str(", Rust");
        println!("{}",s );
    }
    {
        let mut s = String::from("ab");
        let r1 = &mut s;
        r1.push('c');
        let r2 = &mut s;
        r2.push('d');
        println!("{}", s);
    }
    {
        let mut v = vec![1,2,3];
        let first = v[0];
        v.push(4);
        println!("The first one is {}, {}", first, v.len());
    }
    {
        println!("{}", make_title());
    }
}
