// OWNERSHIP CHALLENGES - Fix the Ownership Errors!
// =================================================
// Run: cargo run --bin ownership_challenges
//
// Instructions:
// 1. Set CURRENT_CHALLENGE to the challenge you want to attempt
// 2. Compile and read the error message carefully
// 3. Fix the code
// 4. Move to the next challenge

const CURRENT_CHALLENGE: u8 = 1;

fn main() {
    println!("=== Ownership Challenges ===\n");

    match CURRENT_CHALLENGE {
        0 => println!("Set CURRENT_CHALLENGE to 1-4 to begin!"),
        1 => challenge_1(),
        2 => challenge_2(),
        3 => challenge_3(),
        4 => challenge_4(),
        _ => println!("Invalid challenge!"),
    }
}

// ============================================================================
// CHALLENGE 1: The Vanishing String
// Error: "borrow of moved value: `s1`"
// Hint: Use .clone() to create a deep copy
// ============================================================================
fn challenge_1() {
    println!("--- Challenge 1: The Vanishing String ---");

    let s1 = String::from("hello");
    let s2 = s1.clone();  // BROKEN: s1 is MOVED here

    println!("s1 = {}", s1);  // BROKEN: s1 was moved!
    println!("s2 = {}", s2);

    println!("Challenge 1 PASSED!");
}

// ============================================================================
// CHALLENGE 2: The Greedy Function
// Error: "borrow of moved value: `message`"
// Hint: Either clone, or change the function to borrow with &
// ============================================================================
fn challenge_2() {
    println!("--- Challenge 2: The Greedy Function ---");

    let message = String::from("Hello, World!");
    print_message(&message);  // BROKEN: takes ownership

    println!("Message was: {}", message);  // BROKEN: message was moved!

    println!("Challenge 2 PASSED!");
}

fn print_message(msg: &String) {  // BROKEN: takes ownership instead of borrowing
    println!("{}", msg);
}

// ============================================================================
// CHALLENGE 3: The Hungry Loop
// Error: "borrow of moved value: `data`"
// Hint: Iterate over &data instead of data
// ============================================================================
fn challenge_3() {
    println!("--- Challenge 3: The Hungry Loop ---");

    let data = vec![1, 2, 3, 4, 5];

    for item in &data {  // BROKEN: loop takes ownership of data
        println!("Item: {}", item);
    }

    println!("Data length: {}", data.len());  // BROKEN: data was moved!

    println!("Challenge 3 PASSED!");
}

// ============================================================================
// CHALLENGE 4: The Tuple Trap
// Error: "borrow of moved value: `pair`"
// Hint: Clone the tuple to keep both valid
// ============================================================================
fn challenge_4() {
    println!("--- Challenge 4: The Tuple Trap ---");

    let pair = (42, String::from("answer"));
    let pair2 = pair.clone();  // BROKEN: moves because String doesn't implement Copy

    println!("pair = {:?}", pair);    // BROKEN: pair was moved!
    println!("pair2 = {:?}", pair2);

    println!("Challenge 4 PASSED!");
}
