extern crate rand;

use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Guessing game\n");

    let secret_number = rand::thread_rng().gen_range(1,101);
    println!("Secret number: {}", secret_number);

    let mut guess = String::new();

    println!("Input the number: ");

    io::stdin().read_line(&mut guess)
        .expect("Something went wrong");

    let guess: u32 = guess.trim().parse()
        .expect("Type a number");

    println!("Your guess: {}", guess);

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small"),
        Ordering::Greater => println!("Too big"),
        Ordering::Equal => println!("You win"),
    }
}