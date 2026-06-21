#[derive(Clone)]
struct Rectangle {
    width: u64,
    height: u64
}
impl Rectangle {
    fn area(&self) -> u64 {
        self.width * self.height
    }

    fn max(&self, other: &Rectangle) -> Self{
        let width = self.width.max(other.width);
        let height = self.height.max(other.height);

        Rectangle { width, height }
    }

    fn set_max(&mut self, other: &Rectangle) {
        *self = self.max(other);
    }

    fn set_width(&mut self, width: u64) {
        self.width = width;
    }

}

impl std::fmt::Display for Rectangle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "W:{} H:{}", self.width, self.height)
    }
}

pub fn main() {

    let mut rect = Rectangle { 
        width: 0, 
        height: 0
    };
    let other_rect = Rectangle{
        width: 1,
        height:1
    };
    let max_rect = rect.max(&other_rect);
    let _rect = max_rect.clone() .set_width(11);
    rect.set_max(&other_rect);
    println!("Max Rect: Data:{max_rect} Area:{}", max_rect.area());
    println!("Other_Rect: Data:{other_rect}  Area:{}", other_rect.area());
}