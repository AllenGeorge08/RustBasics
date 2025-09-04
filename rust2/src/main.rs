use std::f32::consts::PI;

enum Direction {
    North,
    South,
    East,
    West,
    None,
}

// We can define values with these individual variants
#[derive(Debug)]
enum Shape {
    Square(f32),
    Circle(f32),
    Rectangle(f32, f32),
}

impl Shape {
    fn area(&self) -> f32 {
        return match self {
            Shape::Circle(radius) => PI * radius * radius,
            Shape::Rectangle(width, height) => width * height,
            Shape::Square(side) => side * side,
        };
    }
}

fn main() {
    let shape = Shape::Square(10.0);
    let mut shape_circle = Shape::Circle(10.0);
    let shape_rect = Shape::Rectangle(10.0, 10.0);

    // let area = calculate_area(shape_circle);
    // println!("Area of the cirle is : {}", area);

    let area2 = shape_circle.area();
    println!("Area of the circle from implementation : {}", area2);

    println!("{:?}", shape);

    // Exclamation (!) , invoking a macro
    println!("Hello, world!");
    let ans: u32 = sum(1, 2);

    let number: i32 = 190029991;
    println!("{}", number);
    println!("{}", ans);
    println!("Hey, I am Allen...");

    let greeting = String::from("hello world");
    println!("{}", greeting);

    let answer = sum(24, 56);
    println!("{}", answer);

    // for i in 0..100 {
    //     if i < 99 {
    //         print!(" {} ", i);
    //     }
    //     println!(" {} ", i);
    // }

    // Immutable variables by default in rust
    let x = 45;
    println!("Value of mutable variable is : {}", x);

    create_str();

    let name: String = String::from("Allen");
    let len: usize = get_len(&name); //You can't print the name now, as the ownership has moved to the function now..
    let (lenn, name) = get_len2(name);
    println!("{}", len);
    println!("{}", name);
    println!("Name after being returned from len2: {} ", name);

    let direction = Direction::None;
    steer(direction);
}

fn calculate_area(s: Shape) -> f32 {
    return match s {
        Shape::Circle(radius) => PI * radius * radius,
        Shape::Square(side) => side * side,
        Shape::Rectangle(width, height) => width * height,
    };
}

fn create_str() {
    let mut name = String::from("Allen");
    name.push_str(" George");

    println!("{}", name);
}

// Pattern matching
fn steer(dir: Direction) {
    match dir {
        Direction::East => print!("East direction"),
        Direction::North => print!("North direction"),
        Direction::South => print!("South direction"),
        Direction::West => print!("West direction"),
        _ => println!("Horizontal Direction"), //The default one
    }
}

fn sum(a: u32, b: u32) -> u32 {
    return a + b;
}

fn isEven(a: u32) -> bool {
    return a % 2 == 0;
}

fn get_len(s: &String) -> usize {
    return s.len();
}

// Another way of returning ownership
fn get_len2(s: String) -> (usize, String) {
    return (s.len(), s);
}
