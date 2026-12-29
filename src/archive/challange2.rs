// Challenge 2 (From Hashmaps section of the book):

// Convert strings to pig latin. The first consonant of each word is moved to the end of the word and “ay” is added,
// so “first” becomes “irst-fay.” Words that start with a vowel have “hay” added to the end instead (“apple” becomes “apple-hay”).
// Keep in mind the details about UTF-8 encoding!

// my solution is limited to the English language, so vocals from other languages aren't considered vocals.

use std::io;

fn main () {
    let mut input = String::new();

    println!("Text to be translated:");

    io::stdin().read_line(&mut input)
            .expect("Something went wrong");

    let input = input.to_lowercase();

    let mut result = String::new();

    for word in input.split_whitespace() {
        let mut ending = String::new();

        let mut first = true;
        for c in word.chars() {
            if first {
                    if ['a', 'e', 'i', 'o', 'u'].contains(&c) {
                    ending = "hay".to_string();
                    result.push(c);
                }
                else {
                    ending.push(c);
                    ending.push_str("ay");
                }
                first = false;
            }
            else {
                result.push(c);
            }
        }
        result.push('-');
        result.push_str(&ending);
        result.push(' ');
    }

    println!("Pig latin: \n{}", result);
}