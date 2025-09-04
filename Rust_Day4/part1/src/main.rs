use std::fmt::format;
use std::fmt::Display;
use std::fmt::Debug;

// #[derive(Debug)]  this is the better way

// 3 Types of procedural macros..

// MACROS(Declarative, procedural)/DERIVE,DEBUG
struct User {
    username: String
}

// Better way to understand this...but the ugly way
impl  Debug for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // f.debug_struct("User").field("username", &self.username).finish()  //this iss the default one
        write!(f,"User's username is {}",self.username)  //e we are telling the fmt function on how to print a custom struct
    }
}

// Declarative macros
macro_rules! say_hello {
    () => {
        println!("Hello World!")
    };
}

fn main() {
    // Macros: Declarative Macros(like println!, like vector)
    // Declarative: Replace the code written with a different code during compile time
    // Procedural macros: three types

    // Cargo expand command to see the underlying macro
    // println!("Hello World"); //It's a macro
    say_hello!();
    println!("Hello World");

    // panic!("This is a panic");
    let u = User {
        username: String::from("Allen"),
    };

    // Structs neeed debug trait, not display..Display is used by normal variables like int etc
    println!("{:?}", u); //Debug
    // println!("{}") //Display 

    let u1 = User{
        username: String::from("Allen")
    } ;

    println!("{:?}", u);
}



