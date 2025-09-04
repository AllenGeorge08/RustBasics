use std::fmt::{Debug, Display};
use borsh_derive::{BorshSerialize,BorshDeserialize};


#[derive(BorshSerialize,BorshDeserialize,Debug)]
struct User{
    name: String,
    age: u8,
}

enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn modify(name: &mut String, surname: &mut String) {
    name.push_str(surname);
}

struct Bye;

impl Drop for Bye {
    fn drop(&mut self) {
        println!("Dropping Bye!");
    }
}

// Lifetime of both of them must be same
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

//'a ensures the struct doesn't outlive the data it's referencing
struct Highlight<'a> {
    part: &'a str,
}

fn shortest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() < y.len() { x } else { y }
}

fn main() {
    let user  = User{
        name: "Bob".to_string(),
        age: 25,
    };

    // Serialize to binary
    let encoded = user.try_to_vec().unwrap();
    println!("Serialized bytes: {:?}",encoded);

    let decoded = User::try_from(&encoded).unwrap();
    println!("Decoded: {:?}",decoded);

    // Read only borrow
    let name = String::from("Solana");
    let say_hello = || println!("Hello, {}", name);
    say_hello();

    let mut count = 0;
    let mut increment = || {
        count += 1; //modifies -> mutable borrow
        println!("Count is now: {}", count);
    };

    increment();
    increment();

    let token = String::from("SOL");

    let consume = move || {
        println!("Token is {}", token); // moved into closure
    };

    // `token` is no longer available here
    consume(); // ✅ once only

    let xxx = 2500;
    let y = &xxx;
    let z  = *y; 

    let text = String::from("Hello World");
    let h = Highlight { part: &text[0..5] };
    println!("{}", h.part);

    let a = String::from("Solana");
    let b = String::from("Rustttttttttttt");
    let result = longest(&a, &b);
    let result2 = shortest(&a, &b);
    println!("Longest: {}", result); //"Solana"
    println!("Shortest: {}", result2);

    let b = Bye; //Will print dropping Bye at the end of the main scope

    let mut username = String::from("Allen");
    let mut surname = String::from(" George Babu");
    modify(&mut username, &mut surname);
    println!("{}", username);

    let name = String::from("Allen");
    let other = &name;
    let other2 = &name;
    println!("{}", name);

    println!("Hello, world!");

    let x = 5;
    let y = Box::new(5); //Stored on the heap!
    let mut b = Box::new(10);
    *b = 20;
    println!("Value: {:?}", b);

    let arr: Box<[i32; 3]> = Box::new([1, 2, 3]); //Fixed size array;
    let vec: Vec<i32> = Vec::new(); //Dynamic sized aray

    println!("{:?}", y);

    let mut v = Vec::new();
    for i in 1..=100 {
        v.push(i);
    }
    println!("{:?}", v);

    let mut counter = 0;

    // let result = loop {
    //     counter + 1;

    //     if counter == 5 {
    //         break counter * 2;
    //     }
    // };

    // assert_eq!(result, 20);

    print_value(42); //i32
    print_value("Hello"); //&str
    print_value(3.14); //f64

    let int_point = Point { x: 1, y: 2 };
    let float_point = Point { x: 1.0, y: 2.0 };

    println!("{}", add(1, 2));
    println!("{}", add(5.0, 7.8));

    print_twice("Hello");

    let v: Vec<i32> = Vec::new();
    // v.push(32);
    log(3455);
}

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T>
where
    T: Display + Debug,
{
    fn print(&self) {
        println!("x: {}, y: {}", self.x, self.y);
    }
}

fn is_odd(n: u32) -> bool {
    n % 2 == 1
}

// Trait bound T: Debug ensures that T implements the Debug trait so it can be printed
fn print_value<T: std::fmt::Debug>(value: T) {
    println!("Value: {:?}", value);
}

fn print_twice<T: std::fmt::Display>(x: T) {
    println!("{} {}", x, x);
}

// Multiple trait bounds
fn log<T: std::fmt::Display + std::fmt::Debug>(x: T) {
    println!("Display: {}", x);
    println!("Debug: {:?}", x);
}

struct Point<T> {
    x: T,
    y: T,
}

struct Point2<T, U> {
    x: T,
    y: U,
}

// Createss a getter point t regardless of what t is.
impl<T> Point<T> {
    fn get_x(&self) -> &T {
        &self.x
    }
}

impl<T: std::fmt::Display> Point<T> {
    fn display(&self) {
        println!("{}, {}", self.x, self.y);
    }
}

// Functions with trait and bounds
fn add<T: std::ops::Add<Output = T>>(a: T, b: T) -> T {
    a + b
}
