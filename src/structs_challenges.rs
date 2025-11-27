// STRUCTS CHALLENGES - Build Custom Types!
// =========================================
// Run: cargo run --bin structs_challenges
//
// Instructions:
// 1. Set CURRENT_CHALLENGE to the challenge you want to attempt
// 2. Compile and fix the errors
// 3. Move to the next challenge

const CURRENT_CHALLENGE: u8 = 1;

fn main() {
    println!("=== Structs Challenges ===\n");

    match CURRENT_CHALLENGE {
        0 => println!("Set CURRENT_CHALLENGE to 1-6 to begin!"),
        1 => challenge_1(),
        2 => challenge_2(),
        3 => challenge_3(),
        4 => challenge_4(),
        5 => challenge_5(),
        6 => challenge_6(),
        _ => println!("Invalid challenge!"),
    }
}

// ============================================================================
// CHALLENGE 1: Define a Struct
// Task: Define a struct called `Book` with fields: title, author, pages, read
// Hint: Use String for text, u32 for pages, bool for read
// ============================================================================
fn challenge_1() {
    println!("--- Challenge 1: Define a Struct ---");

    // TODO: Define the Book struct above this function (outside fn)

    let book = Book {
        title: String::from("The Rust Programming Language"),
        author: String::from("Steve Klabnik"),
        pages: 552,
        read: false,
    };

    println!("Book: {} by {}", book.title, book.author);
    println!("Pages: {}, Read: {}", book.pages, book.read);
    println!("Challenge 1 PASSED!");
}

// BROKEN: Define the Book struct here
// struct Book { ... }

// ============================================================================
// CHALLENGE 2: Mutable Struct
// Task: Fix the code to allow modifying the struct field
// Hint: The instance needs to be mutable
// ============================================================================
fn challenge_2() {
    println!("--- Challenge 2: Mutable Struct ---");

    let user = User2 {
        name: String::from("Alice"),
        age: 25,
    };

    user.age = 26;  // BROKEN: can't modify immutable struct

    println!("{} is {} years old", user.name, user.age);
    println!("Challenge 2 PASSED!");
}

struct User2 {
    name: String,
    age: u32,
}

// ============================================================================
// CHALLENGE 3: Struct Update Syntax
// Task: Create user2 from user1 using struct update syntax
// Hint: Use ..user1 to copy remaining fields
// ============================================================================
fn challenge_3() {
    println!("--- Challenge 3: Struct Update Syntax ---");

    let user1 = Account {
        username: String::from("ferris"),
        email: String::from("ferris@rust.org"),
        active: true,
    };

    // TODO: Create user2 with different email but same username and active
    // Use struct update syntax: ..user1
    let user2 = Account {
        email: String::from("ferris@crab.com"),
        username: String::from(""),  // BROKEN: use update syntax instead
        active: false,               // BROKEN: use update syntax instead
    };

    println!("User2: {} - {}", user2.username, user2.email);
    println!("Challenge 3 PASSED!");
}

struct Account {
    username: String,
    email: String,
    active: bool,
}

// ============================================================================
// CHALLENGE 4: Implement a Method
// Task: Add an `area` method to Rectangle that returns width * height
// Hint: Use impl Rectangle { fn area(&self) -> u32 { ... } }
// ============================================================================
fn challenge_4() {
    println!("--- Challenge 4: Implement a Method ---");

    let rect = Rectangle {
        width: 30,
        height: 50,
    };

    println!("Area: {} square pixels", rect.area());  // BROKEN: method doesn't exist
    println!("Challenge 4 PASSED!");
}

struct Rectangle {
    width: u32,
    height: u32,
}

// TODO: Add impl block with area method
// impl Rectangle {
//     fn area(...) -> ... { ... }
// }

// ============================================================================
// CHALLENGE 5: Associated Function (Constructor)
// Task: Add a `new` associated function to create a Person
// Hint: Associated functions don't take self, called with Person::new()
// ============================================================================
fn challenge_5() {
    println!("--- Challenge 5: Associated Function ---");

    // Should create Person with name and age 0
    let baby = Person::new(String::from("Baby Rust"));  // BROKEN: new doesn't exist

    println!("{} is {} years old", baby.name, baby.age);
    assert_eq!(baby.age, 0);
    println!("Challenge 5 PASSED!");
}

struct Person {
    name: String,
    age: u32,
}

// TODO: Add impl block with `new` associated function
// impl Person {
//     fn new(name: String) -> Self { ... }
// }

// ============================================================================
// CHALLENGE 6: Method with &mut self
// Task: Add a `grow` method that increases age by 1
// Hint: Use &mut self to modify the struct
// ============================================================================
fn challenge_6() {
    println!("--- Challenge 6: Mutable Method ---");

    let mut cat = Cat {
        name: String::from("Whiskers"),
        age: 2,
    };

    println!("{} is {} years old", cat.name, cat.age);
    cat.grow();  // BROKEN: method doesn't exist
    cat.grow();
    println!("{} is now {} years old", cat.name, cat.age);

    assert_eq!(cat.age, 4);
    println!("Challenge 6 PASSED!");
}

struct Cat {
    name: String,
    age: u32,
}

// TODO: Add impl block with `grow` method that takes &mut self
// impl Cat {
//     fn grow(&mut self) { ... }
// }
