use rect::Rect;

// Importing rectangle struct from rectangle struct
pub mod rect;

#[warn(dead_code)]
enum Direction {
    North,
    South,
    West,
    East,
}

fn main() {
    println!("Hello, world!");

    let mut s1 = String::from("Allen George Babu");
    let len = get_length(&s1);

    println!("{}", len);

    // Immutable ref
    let s2 = &mut s1;
    s2.push_str("uuuu");
    let len2 = get_length(&s2);
    println!("{}", len2);

    //    If you create a mutable referencs, you have to limit that to 1 only..In case of immutable ones you can create infinite of them
    let r = Rect {
        width: 10.0,
        height: 10.0,
    };

    println!(
        "Height of the rectangle: {}, Width of the rectangle: {}",
        r.width, r.height
    );
    println!("{}", r.area());
    Rect::print_something(); //We cant't call this on r as it's an instance of the class
}




























// You can have multiple immutable references
fn get_length(s2: &String) -> usize {
    let len = s2.len();
    return len;
}
