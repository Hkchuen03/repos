fn largest_i32(list: &[i32]) -> &i32 {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn largest_char(list: &[char]) -> &char {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

impl Point<f64> {
    fn distance(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

#[derive(Debug)]
struct Point2<T, U> {
    x: T,
    y: U,
}

fn main() {
    let numbers = vec![50, 2, 75, 85, 6, 4, 100, 11];
    println!("The largest number : {}", largest_i32(&numbers));
    let chars = vec!['q', 'b', 'd', 't', 'x'];
    println!("The largest char : {}", largest_char(&chars));
    let numbers = vec![50, 2, 75, 85, 6, 4, 89, 11];
    println!("The largest number : {}", largest(&numbers));
    let chars = vec!['q', 'b', 'z', 't', 'x'];
    println!("The largest char : {}", largest(&chars));

    {
        let float = Point{x:5.5, y: 7.1};
        println!("{:?}", float);
        println!("{},  {}", float.x, float.y);
    }

    {
        let both_integer = Point2 {x: 5, y: 10};
        let mixed = Point2 {x: 11, y: 5.5};
        println!("{:?}", both_integer);
        println!("{:?}", mixed);
        println!("mixed.x = {}, mixed.y = {}", mixed.x, mixed.y);
    }
}
