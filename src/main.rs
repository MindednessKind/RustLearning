mod guess;
mod slice;

use std::io;

fn input_number() -> u64 {
    let mut input = String::new();

    io::stdin()
        //在stdin中操作
        .read_line(&mut input)
        //读入后获得 Result<> 强制要求对结果进行错误处理
        .expect("Failed in read line");
    // 错误处理

    input.trim().parse().expect("Not a Formatted Number")
}

fn main() {
    println!("Select things");
    println!("\n1. Guess\n2. Slice\n");
    
    let input = input_number();
    if input == 1 {
        guess::main();
    } else if input == 2 {
        slice::main();
    } else {
        println!("Selected Invalid");
    }

    // println!("Hello, world!");
}
