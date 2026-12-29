// Challenge 3 (From Hashmaps section of the book):

// Using a hash map and vectors, create a text interface to allow a user to add employee names to a department in a company.
// For example, “Add Sally to Engineering” or “Add Amir to Sales.” Then let the user retrieve a list of all people in a department
// or all people in the company by department, sorted alphabetically.

use std::collections::HashMap;

fn printMenu() {
    let mut menu = String::new();
    menu.push_str("Select what option would you like to choose:\n");
    menu.push_str("1. Add a new employee to a department\n");
    menu.push_str("2. View the list of people working in a department\n");
    menu.push_str("3. View all people in the company, organized by department");
    menu.push_str("Press anything else to exit the program!\n");

    println!("{}", menu);
}

// by adding to a non existing department, we create the department. this wasn't specified by the requirement before so i take creative liberties :)
fn addToDepartment(person: &String, department: &String, company: &mut HashMap<&String, Vec<&String>>) {
    match company.get(department) {
        None => {
            let mut people = Vec::new();
            people.push(person);
            company.insert(department, people);
        },
        Some(dep) => {
            dep.push(person);
        }
    }
}

fn main () {
    let mut map = HashMap::new();


}