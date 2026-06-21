mod guess;
mod slice;
mod struct_test;
mod hashmap;
mod vector;

use std::io;

fn input_number() -> u64 {
    let mut input = String::new();

    // match io::stdin().read_line(&mut input) {
    //     Ok(_) => {},
    //     Err(err_msg) => {
    //         println!("Input Error: {err_msg}")
    //     }
    // }
    if let Err(err_msg) = io::stdin().read_line(&mut input) {
        println!("Input Error: {err_msg}");
    }

    match input.trim().parse() {
        Ok(num) => num,
        Err(err_msg) => {
            println!("Parse Error: {err_msg}");
            0
        }
    }
}

fn main() {
    println!("Select things");

    let input = input_number();

    match input {
        1 => guess::main(),
        2 => slice::main(),
        3 => struct_test::main(),
        4 => vector::main(),
        5 => hashmap::main(),
        _ => {
            println!("Select Invalid");
        }
    }

    // println!("Hello, world!");
}
