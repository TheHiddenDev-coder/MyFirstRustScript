use std::io::{self, Write};

fn main() {
    let mut name = String::new();
    let mut age_str = String::new();

    print!("Enter your name: ");
    io::stdout().flush().expect("flush failed");
    io::stdin().read_line(&mut name).expect("failed to read line"); // Takes care of inputting name

    print!("Enter your age: ");
    io::stdout().flush().expect("flush failed");
    io::stdin().read_line(&mut age_str).expect("failed to read line");  // Enter age in str form

    let age = age_str.trim().parse::<i8>().unwrap();   //<-- TF is the last bit!?

    println!("Hello, {}!\nYou are {} years old.\nNext year, you will be {} years old", name.trim(), age, age + 1);
}
