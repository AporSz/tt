#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }
}

fn main() {
    let rectangle1 = Rectangle { width: 30, height: 50 };
    let rectangle2 = Rectangle { width: 10, height: 40 };
    let rectangle3 = Rectangle { width: 60, height: 45 };


    println!("The area:   {}", rectangle1.area());
}