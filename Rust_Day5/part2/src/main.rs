use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshDeserialize, BorshSerialize, Debug, Clone)]
struct User {
    username: String,
    password: String,
}

//ASSIGNMENT:
//Write  a function  called find_element that finds an element in a vector.
fn find_element<T: PartialEq>(arr: &[T; 5], target: T) -> bool {
    for item in arr.iter() {
        if *item == target {
            return true;
        }
    }

    false
}

fn find_vector<T: PartialEq>(v: Vec<T>, target: T) -> bool {
    for item in v.iter(){
        if *item == target {
            return true;
        }
    }
    false
}

// Borsh is the format that's stored on the blockchain, it's a deterministic form of the bytes
// The browser talks to the blockchain in this format, what we get back is the array of bytes

//lifetime specifier
//string slices also need lifetime specifier
struct Juser<'a> {
    username: &'a str,
}

fn main() {
    let v = vec![1, 2, 3, 4, 5, 10, 23, 34];
    let answer = find_vector(v, 23);
    println!("{:?}", answer);

    println!("Hello, world!");

    let u = User {
        username: String::from("Allen"),
        password: String::from("123123"),
    };

    let mut v: Vec<u8> = Vec::new();
    // Converting the original object into a array of bytes
    let ans = u.serialize(&mut v); //V variable is what will store the bytes

    match ans {
        Ok(_) => println!("{:?}", v),
        Err(_) => println!("Error while serializing"),
    }

    let user = User::try_from_slice(&v).unwrap();
    println!("{}", user.username);

    // Lifetimes (See the definition)
    let str1 = String::from("Allen");
    //if str2 is inside a scope, it will fail, it goes out of scope
    let str2 = String::from("George Babu");
    let ans = longest_string(&str1, &str2);
    print!("{}", ans);
}

// TODO: Understand where is this necessary

// this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `s1` or `s2`
// a is this lifetime specifier

// rn both s1 and s2 are in same scope but what if they were in a different scope...?

//If s1 has a lifespan of a, and s2 has a lifespan of a, then return a variable with a lifetime of a..

//  [REVISE KRLIYO DALLEEEEEE]

// 't as both s1 and s2 are in same scope...
//the smaller lifetime is returned
fn longest_string<'t>(s1: &'t String, s2: &'t String) -> &'t String {
    if s1.len() > s2.len() {
        return s1;
    } else {
        return s2;
    }
}
