extern crate rand;

use std::io;

fn prime(n: i32, d: i32) -> bool {
    if n <= 1 {
        return false
    }

    if n % 2 == 0 {
        if n == 2 {
            return true
        }
        return false
    }

    if n % d == 0 {
        return false
    }

    if d*d >= n {
        return true
    }

    if d == 2 {
        return prime(n, d+1)
    }

    return prime(n, d+2)
}

fn reverse(n: i32, pow: i32) -> i32 {
    if n == 0 {
        return n;
    }

    return reverse(n/10, pow * 10) + (n % 10) * pow;
}

fn main() {
    let mut n = String::new();

    println!("Input a number to test: ");

    io::stdin().read_line(&mut n)
        .expect("Something went wrong");

    let n: i32 = match n.trim().parse() {
        Ok(num) => num,
        Err(_thing) => {
            println!("{}", _thing);
            return;
        }
    };

    // println!("The number {} is a prime: {}", n, prime(n, 2));
    println!("The number {} is a prime: {}", n, reverse(n, 1));
}