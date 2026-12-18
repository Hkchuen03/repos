#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }
}

fn main() {
    let width1 = 30;
    let height1 = 50;
    println!("The area of the first rectangles is {} ft2", area(width1, height1));

    let rect1 = (30, 50);
    println!("The area of the second rectangles is {} ft2", area2(rect1));

    //let scale = 2;
    let rect2 = Rectangle {
        //width: dbg!(30 * scale),
        width: 30,
        height: 50,
    };
    let rect3 = Rectangle {
        width: 15,
        height: 25,
    };
    let rect4 = Rectangle {
        width: 40,
        height: 70,
    };
    //dbg!(&rect2);
    //dbg!(area3(&rect2));
    println!("reac2 is {:?}", rect2);
    println!("reac2 is {:#?}", rect2);
    println!("The area of the third rectangles is {} ft2 on function", area3(&rect2));
    println!("The area of the third rectangles is {} ft2 on struct", rect2.area());
    println!("Is rect2 bigger than rect3? {}", rect2.can_hold(&rect3));
    println!("Is rect2 bigger than rect4? {}", rect2.can_hold(&rect4));

    let mut rect5 = Rectangle {
        width: 5,
        height: 10,
    };
    rect5.scale(5);
    print!("{:?}", rect5);

}

fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn area2(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

fn area3(rectangle: &Rectangle) ->  u32 {
    rectangle.width * rectangle.height
}