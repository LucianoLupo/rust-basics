// OWNERSHIP EXERCISES
// ====================
// Run with: cargo run --bin ownership_exercises
// Fix each exercise one at a time!

fn main() {
    println!("=== Ownership Exercises ===\n");

    exercise_1();
    exercise_2();
    exercise_3();
    exercise_4();
    exercise_5();

    println!("\n=== All exercises complete! ===");
}

// ----------------------------------------------------------------------------
// EXERCISE 1: Basic Move
// Fix the TODO line so both println! statements work
// Hint: Use .clone() to create a deep copy
// ----------------------------------------------------------------------------
fn exercise_1() {
    println!("--- Exercise 1: Basic Move ---");

    let s1 = String::from("hello");

    // TODO: Change this line so s1 remains valid
    // Currently this would move s1, making the println below fail
    let s2 = s1.clone();  // <-- FIX THIS (currently uses clone as solution)

    println!("s1 = {}", s1);
    println!("s2 = {}", s2);
    println!();
}

// ----------------------------------------------------------------------------
// EXERCISE 2: Function Ownership
// Fix so we can use 'name' after calling greet()
// Hint: Either clone before passing, OR change greet() to borrow with &
// ----------------------------------------------------------------------------
fn exercise_2() {
    println!("--- Exercise 2: Function Ownership ---");

    let name = String::from("Rustacean");

    // TODO: Fix this - currently name is moved into greet()
    greet(&name);  // <-- FIX THIS (currently passes reference as solution)

    println!("Goodbye, {}!", name);
    println!();
}

// Change the parameter type to borrow instead of taking ownership
fn greet(s: &String) {  // <-- Changed from String to &String
    println!("Hello, {}!", s);
}

// ----------------------------------------------------------------------------
// EXERCISE 3: Return Ownership
// Complete the function to append " world" and return the result
// ----------------------------------------------------------------------------
fn exercise_3() {
    println!("--- Exercise 3: Return Ownership ---");

    let s1 = String::from("hello");
    let s2 = add_world(s1);

    println!("Result: {}", s2);
    println!();
}

fn add_world(mut s: String) -> String {
    // TODO: Append " world" to s and return it
    s.push_str(" world");
    s
}

// ----------------------------------------------------------------------------
// EXERCISE 4: Copy vs Move
// Analyze which work and which don't - uncomment the failing lines to see errors
// ----------------------------------------------------------------------------
fn exercise_4() {
    println!("--- Exercise 4: Copy vs Move ---");

    // Integers implement Copy - this works!
    let x = 5;
    let y = x;
    println!("x = {}, y = {} (integers Copy)", x, y);

    // Strings do NOT implement Copy - this moves!
    let a = String::from("hello");
    let b = a;
    // Uncomment to see error:
    // println!("a = {}, b = {}", a, b);
    println!("b = {} (a was moved)", b);

    // Tuple of Copy types - works!
    let t1 = (1, 2);
    let t2 = t1;
    println!("t1 = {:?}, t2 = {:?} (tuple of integers Copy)", t1, t2);

    // Tuple containing String - moves!
    let t3 = (1, String::from("hello"));
    let t4 = t3;
    // Uncomment to see error:
    // println!("t3 = {:?}, t4 = {:?}", t3, t4);
    println!("t4 = {:?} (t3 was moved because it contains String)", t4);
    println!();
}

// ----------------------------------------------------------------------------
// EXERCISE 5: Ownership in Loops
// Fix so we can access names.len() after the loop
// Hint: Use & to borrow instead of taking ownership
// ----------------------------------------------------------------------------
fn exercise_5() {
    println!("--- Exercise 5: Ownership in Loops ---");

    let names = vec![
        String::from("Alice"),
        String::from("Bob"),
        String::from("Charlie"),
    ];

    // TODO: Change this to borrow instead of moving
    for name in &names {  // <-- Added & to borrow
        println!("Hello, {}!", name);
    }

    println!("Total names: {}", names.len());
}

// ----------------------------------------------------------------------------
// BONUS CHALLENGE: Try to explain why this fails (uncomment to test)
// ----------------------------------------------------------------------------
/*
fn bonus_challenge() {
    let mut s = String::from("hello");
    let r1 = &s;      // immutable borrow
    let r2 = &s;      // another immutable borrow - OK!
    s.push_str(" world");  // ERROR: can't mutate while borrowed
    println!("{} {}", r1, r2);
}
*/
