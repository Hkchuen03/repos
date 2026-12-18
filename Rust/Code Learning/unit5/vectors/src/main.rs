enum Cell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn main() {
    //how to create vector
    {
        let mut v: Vec<i32> = Vec::new();
        v.push(1);
        v.push(4);
        v.push(7);
        println!("v = {:?}, length: {}", v, v.len());

        let w = vec![1, 3, 5];
        println!("v = {:?}", w);
    }

    //how to get item from vector
    {
        let v = vec![10, 20, 30, 40, 50];
        let third = &v[2];
        println!("The third item is {}", third);

        for i in [2, 100, 1, 5] {
            match v.get(i) {
                Some(x) => println!("Index {} is {}", i, x),
                None => println!("Index {} is none", i),
            }
        }
    }

    //how to visit and modify item of vector
    {
        let mut scores = vec![60, 75, 90];
        for s in &scores {
            println!("{}", s);
        }

        for s in &mut scores {
            *s += 5;
        }

        println!("After updating scores: {:?}", scores);
    }

    //vector's modifying process in memory
    {
        let mut v = Vec::new();
        for i in 1..=10 {
            v.push(i);
            println!("push {:>2}: length: {:>2}, capacity: {:>2}", i, v.len(), v.capacity());
        }
    }

    //vector pop
    {
        let mut stack = vec![10, 15, 20];
        while let Some(top) = stack.pop() {
            println!("take {}", top);
        }

        println!("take the last one: {:?}", stack.pop());
    }

    //how to push different type item in vector
    {
        let row = vec![
            Cell::Int(5),
            Cell::Float(10.22),
            Cell::Text(String::from("Blue")),
        ];
        for cell in &row {
            match cell {
                Cell::Int(n) => println!("Integer: {}", n),
                Cell::Float(f) => println!("Float point: {}", f),
                Cell::Text(s) => println!("Text: {}", s),
            }
        }
    }
}
