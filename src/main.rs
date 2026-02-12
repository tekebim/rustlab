use std::io;
use std::cmp::Ordering;
use colored::Colorize;
use rand::{RngExt};

fn main() {
    println!("Hello, in this little game you have to guess a number between 1 and 100");

    let mut range = rand::rng();
    let secret_number = range.random_range(1..100);

    loop {
        println!("Guess the number:");

        let mut guess : String = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("{}", "Please type a valid number!".blue());
                continue
            },
        };

        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("{}", "But it's too small!".red()),
            Ordering::Greater => println!("{}", "But it's too big!".red()),
            Ordering::Equal => {
                println!("{}", "And you win!".green());
                break;
            },
        }
    }
}