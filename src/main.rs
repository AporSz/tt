extern crate rand;

use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    let a = [1, 2 ,3];

    a[0] = 3;

    println!("{}", a[0]);
}