// BORROWING CHALLENGES - Fix the Borrow Checker Errors!
// ======================================================
// Run: cargo run --bin borrowing_challenges
//
// Instructions:
// 1. Set CURRENT_CHALLENGE to the challenge you want to attempt
// 2. Compile and read the error message carefully
// 3. Fix the code
// 4. Move to the next challenge

const CURRENT_CHALLENGE: u8 = 1;

fn main() {
    println!("=== Borrowing Challenges ===\n");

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
// CHALLENGE 1: Cannot borrow as mutable
// Error: "cannot borrow `*s` as mutable, as it is behind a `&` reference"
// Hint: The function signature needs to change
// ============================================================================
fn challenge_1() {
    println!("--- Challenge 1: Mutable Borrow ---");

    let mut message = String::from("Hello");
    shout(&message);  // BROKEN: passing immutable ref
    println!("{}", message);
    println!("Challenge 1 PASSED!");
}

fn shout(s: &String) {  // BROKEN: immutable reference can't be modified
    s.push_str("!!!");
}

// ============================================================================
// CHALLENGE 2: Cannot borrow as mutable more than once
// Error: "cannot borrow `s` as mutable more than once at a time"
// Hint: Finish using the first reference before creating the second
// ============================================================================
fn challenge_2() {
    println!("--- Challenge 2: Multiple Mutable Borrows ---");

    let mut s = String::from("hello");

    let r1 = &mut s;
    let r2 = &mut s;  // BROKEN: second mutable borrow while r1 exists

    r1.push_str(" world");
    r2.push_str("!");

    println!("r1: {}", r1);
    println!("r2: {}", r2);

    println!("Challenge 2 PASSED!");
}

// ============================================================================
// CHALLENGE 3: Cannot borrow as mutable because also borrowed as immutable
// Error: "cannot borrow `s` as mutable because it is also borrowed as immutable"
// Hint: Use the immutable references before creating the mutable one
// ============================================================================
fn challenge_3() {
    println!("--- Challenge 3: Immutable vs Mutable ---");

    let mut s = String::from("hello");

    let r1 = &s;  // BROKEN: immutable borrow
    let r2 = &mut s;  // BROKEN: mutable borrow while immutable exists

    println!("Length: {}", r1.len());
    r2.push_str(" world");
    println!("Modified: {}", r2);

    println!("Challenge 3 PASSED!");
}

// ============================================================================
// CHALLENGE 4: Returning a reference to a local variable (Dangling Reference)
// Error: "returns a reference to data owned by the current function"
// Hint: Return the owned value, not a reference to it
// ============================================================================
fn challenge_4() {
    println!("--- Challenge 4: Dangling Reference ---");

    let s = create_string();
    println!("Created: {}", s);
    println!("Challenge 4 PASSED!");
}

fn create_string() -> &'static String {  // BROKEN: trying to return reference to local
    let s = String::from("hello");
    &s  // BROKEN: s will be dropped, reference becomes dangling!
}

// ============================================================================
// CHALLENGE 5: Modifying while iterating
// Error: "cannot borrow `vec` as mutable because it is also borrowed as immutable"
// Hint: Collect indices first, then modify
// ============================================================================
fn challenge_5() {
    println!("--- Challenge 5: Modify While Iterating ---");

    let mut vec = vec![1, 2, 3, 4, 5];

    // BROKEN: iterating borrows vec immutably, can't modify inside
    for item in &vec {
        vec.push(*item * 2);
    }

    println!("Doubled: {:?}", vec);
    println!("Challenge 5 PASSED!");
}

// ============================================================================
// CHALLENGE 6: Reference in struct outlives data
// This demonstrates why we need lifetimes (Chapter 10 preview)
// Hint: Store owned data instead of references
// ============================================================================
fn challenge_6() {
    println!("--- Challenge 6: Struct with Data ---");

    let person = Person {
        name: "Alice",  // BROKEN: &str needs lifetime or use String
        age: 30,
    };

    println!("{} is {} years old", person.name, person.age);
    println!("Challenge 6 PASSED!");
}

// BROKEN: struct with reference needs lifetime annotation
struct Person {
    name: &str,  // BROKEN: missing lifetime specifier
    age: u32,
}
