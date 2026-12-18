struct Student {
    name: String,
    id: u32,
    score: f64,
    active: bool,
}

fn show(s: &Student) {
    println!("{} (no. {}) score {}, active: {}", s.name, s.id, s.score, s.active);
}

fn main() {
    let s1 = Student {
        name: String::from("John"),
        id: 1,
        score: 90.5,
        active: true,
    };
    let s2 = Student { name: String::from("Mary"), id: 2, ..s1};
    show(&s2);
    show(&s1);
}
