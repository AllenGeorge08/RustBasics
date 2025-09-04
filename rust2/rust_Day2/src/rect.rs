pub struct Rect {
    pub height: f32,
    pub width: f32,
}

// How to create classes/Implementation of structs
impl Rect {
    // Make this public if you want to use it in a different function /contract
    pub fn area(&self) -> f32 {
        return self.width * self.height;
    }

    pub fn print_something() {
        println!("Static function")
    }
}
