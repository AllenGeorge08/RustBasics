use chrono::prelude::*;
use dotenv::dotenv;
use std::env;
use std::ops::*;

// 1. Crates(libs) + architecture of rust(cargo.toml)
// Names: chrono, uuid , tui , thiserror , sqlx , dotenv

// Types that manage string,vec,box cannot use display trait
// #[derive(Clone, Copy)]
struct User {
    name: String,
    age: u128,
}

impl User {
    fn to_string(&self) -> String{
        return self.name.clone();
    }
}
// You need custom types for struct
// impl Add for User{
//     fn add(u1: User, u2: User) -> User{
//         return User{
//             name: u1.name + &u2.name,
//             age: u1.age + u2.age ,
//         }
//     }
    
//     type Output;
// }


fn main() {
    let user1 = User{
        name: String::from("Allen"),
        age: 21
    };

    println!("Hello, world!");

    let utc = Utc::now(); //Colon syntax is when you call a static method
    println!("{}", utc);
    let local_time = Local::now();
    println!("{}", local_time);

    dotenv().ok(); //To read everything and shove it to env variables
    let redis_url_result = env::var("REDIS_ADDRESS");
    let redis_url = redis_url_result.unwrap(); //unwraps , if it crashes then it means there is no database.
    println!("{}", redis_url);
    // match var {
    //     Ok(str) => println!("{}", str),
    //     Err(e) => println!("Error while read"),
    // }

    //Generics
    let sum = sum(24, 25);
    println!("{}", sum);
    println!("{}", sum_diff(25.6,26.9));
    
    // Adding strings and structs
    // println!("{}", sum_string(String::from("1"), String::from("2")));

    println!("{:?}",display_elements(1, 2));
    println!("{:?}", display_elements(String::from("Allen"), String::from("George")));
}


// You cannot use display elements for Users
fn display_elements<T: std::fmt::Display>(a: T, b: T){
    println!("{}",a);
    println!("{}",b);
}

// This std::ops thing is a trait bound. The trait itself is using generics..
fn sum_diff<T: Add<U, Output = T>, U>(a: T, b: U) -> T {
    return a + b;
}

fn sum<X: Add<Output = X>>(a: X, b: X) -> X {
    return a + b;
}

