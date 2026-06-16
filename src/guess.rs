use std::{cmp::Ordering, io};
use rand::prelude::*;

fn get_secret() -> u64 {
    let mut rngs = rand::rng();
    
    rngs.random_range(1..=100)
}

fn input_number() -> u64 {
    let mut input = String::new();

    io::stdin()
    //在stdin中操作
    .read_line(&mut input)
    //读入后获得 Result<> 强制要求对结果进行错误处理
    .expect("Failed in read line"); 
    // 错误处理
 
    input.trim()
        .parse()
        .expect("Not a Formatted Number")
}

pub fn main() {
    let secret:u64 = get_secret();
    println!("Guessing Game");
    loop {
        let input = input_number();

         match input.cmp(&secret) {
            Ordering::Greater => println!("Too Big"),
            Ordering::Less => println!("Too Small"),

            Ordering::Equal => {
                println!("Win");
                break
            },
        }

        // println!("Input: {}", input);
        // println!("Secret: {}", secret);
    }

}