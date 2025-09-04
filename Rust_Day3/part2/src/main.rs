// Generics over traits..
use std::{f32::consts::PI, ops::Mul};

#[derive(Debug, Clone)] //To print structs
struct Rect<T> {
    length: T,
    width: T,
}

// Implementations can also be generic
// Impl we can also implement like this:
// impl<T: Mul<Output=T> + Clone> Rect<u32>
impl<T: Mul<Output = T> + Clone> Rect<T> {
    fn area(&self) -> T {
        return self.width.clone() * self.length.clone();
    }
}

//  Traits are similar to interfaces in Java/JS, there are generic traits also. , like display, pub, clone etc...
trait Shape {
    fn area(&self) -> f32;
}

// Here this must be also bound by a shape trait, any struct that implements the shape trait can be used here
fn print_area_of_shape<T: Shape>(a: T) {
    println!("{}", a.area());
}

struct Circle {
    radius: f32,
}

struct Square {
    side: f32,
}
// Even if we implement it on square or something like tha that it'll work
impl Shape for Circle {
    fn area(&self) -> f32 {
        return PI * self.radius * self.radius;
    }
}

impl Shape for Square {
    fn area(&self) -> f32 {
        return 4.0 * self.side;
    }
}

fn main() {
    let r1 = Rect {
        length: 5678,
        width: 45667,
    };

    let r2 = Rect {
        length: 45.90,
        width: 67.78,
    };

    println!("{:#?}", r1);
    println!("{}", r1.area());
    println!("Hello, world!");
    println!("{:#?}", r2);

    let x = Some(true);
    match x {
        Some(val) => println!("{}", val),
        None => println!("Error"),
    }

    let circlee = Circle { radius: 45.6 };

    let s1 = Square { side: 56.9 };

    println!("{:?}", circlee.area());
    print_area_of_shape(circlee);

    println!("{}", s1.area());
    print_area_of_shape(s1);
}
