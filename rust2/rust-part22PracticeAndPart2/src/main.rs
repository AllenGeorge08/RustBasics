use std::fs;

// We are learning about errors and exception handling here...
enum Result {
    Ok(String),
    Err(String),
}

// To handle the concept of nullability in a safe and expressive way...
enum Shape {
    Circle(f32),
    Square(f32),
}

fn main() {
    println!("Hello, world!");

    // Exception handling.
    let ans = find_first_a(String::from("Allen"));
    // print!("{}",x);
    let contents = fs::read_to_string("a.txt"); //Result::Ok, Result::Err if they don't have an error
    match contents {
        Ok(contents) => println!("{}", contents),
        Err(e) => println!("Error while reading file"),
    }
}

fn get_shape() -> Shape {
    return Shape::Circle(10.0);
}

fn find_first_a(str: String) -> Option<u32> {
    //Option
    // number,nul
    let mut index = 0;
    for c in str.chars() { //running an loop around string of characters
        if c == 'a' {
            println!("A found");
            return Some(index);
        }
        index += 1;
    }
    return Option::None; //or simply write None
}
