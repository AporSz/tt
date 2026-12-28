// Challenge 1 (From Hashmaps section of the book):

// Given a list of integers, use a vector and return the mean (average), median (when sorted, the value in the middle position),
// and mode (the value that occurs most often; a hash map will be helpful here) of the list.

use std::collections::HashMap;


// apparently you can't use f64::from(x) where x is a usize variable
// i came up with 2 solutions:
// - convert the length of the vector (which returns usize) with the *as* operator (unsafe and could result in errors)
// - count the length of the vector manually and convert i32 to f64 which is safer
// considering rust is built for safety i will go with the counting done by me to prioritize safety
fn mean(v: &Vec<i32>) -> f64 {
    let mut sum = 0;
    let mut length = 0;

    for i in v {
        sum += i;
        length += 1;
    }

    // return f64::from(sum) / v.len() as f64;

    return f64::from(sum) / f64::from(length);
}

fn median(v: &Vec<i32>) -> i32 {
    let mut vector: Vec<i32> = v.clone();
    vector.sort();

    let median_position = vector.len() / 2;
    match vector.get(median_position) {
        None => {
            println!("Something went wrong");
            -1
        }
        Some(i) => *i
    }
}

fn mode (v: &Vec<i32>) -> i32 {
    let mut map = HashMap::new();

    for i in v {
        match map.get(i) {
            None => map.insert(i, 1),
            Some(v) => map.insert(i, v + 1)
        };
    }

    let mut mode = 0;
    let mut max_occurence = 0;

    for (i, occurence) in &map {
        if *occurence > max_occurence {
            max_occurence = *occurence;
            mode = **i;
        }
    }

    return mode;
}

fn main() {
    let v = vec![3, 8, 4, 8, 5];

    println!("The mean is: {}", mean(&v));
    println!("The median is: {}", median(&v));
    println!("The mode is: {}", mode(&v));
}