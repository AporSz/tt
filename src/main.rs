use std::io;

fn main() {
    println!("Guessing game\n");
    println!("Input the number: ");

    let mut guess = String::new();

    io::stdin().read_line(&mut guess)
        .expect("Something went wrong");

    println!("Your guess: {}", guess);
}