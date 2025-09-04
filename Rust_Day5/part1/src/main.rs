mod github_workflow;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct User {
    username: String,
    password: String,
}

#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    app_name: String,
    debug: bool,
    max_connections: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a User struct
    let u = User {
        username: String::from("Allen"),
        password: String::from("x173911"),
    };

    // Serialize User to JSON string
    let serialized_string = serde_json::to_string(&u);
    match serialized_string {
        Ok(str) => println!("{}", str),
        Err(_) => println!("Error while converting to string"),
    }

    // Serialize User to JSON bytes (Vec<u8>)
    let serialized_vec = serde_json::to_vec(&u);
    match serialized_vec {
        Ok(vec) => println!("{:?}", vec),
        Err(_) => println!("Error while converting to vec"),
    }

    // Serialize User to JSON string and unwrap (for demonstration)
    let user_string = serde_json::to_string(&u).unwrap();
    println!("{:?}", user_string);

    // Create a Point struct
    let point = Point { x: 1.0, y: 2.0 };

    // Serialize Point to YAML
    let yaml = serde_yaml::to_string(&point)?;
    assert_eq!(yaml, "x: 1.0\ny: 2.0\n");

    // Deserialize YAML back to Point
    let deserialized_point: Point = serde_yaml::from_str(&yaml)?;
    assert_eq!(point, deserialized_point);

    // Deserialize YAML string into Config struct
    let yaml_data = r#"
    app_name: "my_app"
    debug: true
    max_connections: 100
    "#;

    let config: Config = serde_yaml::from_str(yaml_data)?;
    println!("Parsed config: {:?}", config);

    // Serialize Config struct to YAML string
    let config = Config {
        app_name: "cool service".to_string(),
        debug: false,
        max_connections: 50,
    };

    let yaml_string = serde_yaml::to_string(&config)?;
    println!("YAML: \n{}", yaml_string);

    Ok(())
}
