use std::io;
fn main() {
    println!("Welcome to the Collatz conjecture!");
    
    loop {
        println!("Please type a positive number to get started:");

        let mut number = String::new();

        io::stdin()
            .read_line(&mut number)
            .expect("Failed to read line.");

        let mut number: u32 = match number.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("Your number is: {number}"); // This is the number in question

        while number != 1 {
            if number % 2 == 0 {
                number = even(number);
            } else {
                number = odd(number);
            }
            println!("{number}")
        }
        break;
    }
}

fn even(number: u32) -> u32 {
    number / 2
}

fn odd(number: u32) -> u32 {
    3 * number + 1 
}
