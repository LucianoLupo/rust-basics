// OWNERSHIP PRACTICE - FIX THE BUGS!
// ====================================
// Run: cargo run --bin ownership_practice
//
// Instructions:
// 1. Look at the BROKEN VERSION in comments
// 2. Read what the bug is
// 3. Write your fix in the TODO section
// 4. Run cargo run --bin ownership_practice to test

fn main() {
    println!("=== Ownership Practice ===\n");

    practice_1();
    practice_2();
    practice_3();
    practice_4();

    println!("\n=== All practices complete! ===");
}

// ============================================================================
// PRACTICE 1: String moves when assigned
//
// BROKEN VERSION (would cause: "borrow of moved value"):
//     let s1 = String::from("ownership");
//     let s2 = s1;           // s1 MOVES to s2
//     println!("s1: {}", s1); // ERROR: s1 no longer valid!
//     println!("s2: {}", s2);
//
// YOUR TASK: Fix line 2 so both s1 and s2 can be printed
// ============================================================================
fn practice_1() {
    println!("--- Practice 1: Clone ---");

    let s1 = String::from("ownership");
    // TODO: Change this line to keep s1 valid
    let s2 = s1.clone();  // YOUR FIX HERE

    println!("s1: {}", s1);
    println!("s2: {}", s2);
}

// ============================================================================
// PRACTICE 2: Function takes ownership
//
// BROKEN VERSION:
//     fn say_hello(n: String) { println!("Hello, {}!", n); }
//
//     let name = String::from("Ferris");
//     say_hello(name);              // name MOVES into function
//     println!("Bye, {}!", name);   // ERROR: name no longer valid!
//
// YOUR TASK: Make it work by EITHER:
//   - Passing a reference: say_hello(&name) and changing parameter to &String
//   - OR cloning: say_hello(name.clone())
// ============================================================================
fn practice_2() {
    println!("--- Practice 2: Borrowing ---");

    let name = String::from("Ferris");
    // TODO: Fix the function call and/or the function signature
    say_hello(&name);  // YOUR FIX HERE

    println!("Bye, {}!", name);
}

// TODO: You might need to change this parameter type
fn say_hello(n: &String) {  // YOUR FIX HERE (changed from String to &String)
    println!("Hello, {}!", n);
}

// ============================================================================
// PRACTICE 3: Loop consumes the vector
//
// BROKEN VERSION:
//     let items = vec!["apple", "banana"];
//     for item in items { ... }     // items MOVES into loop
//     println!("{}", items.len());  // ERROR: items no longer valid!
//
// YOUR TASK: Iterate over a reference to keep items valid
// ============================================================================
fn practice_3() {
    println!("--- Practice 3: Borrowing in Loops ---");

    let items = vec!["apple", "banana", "cherry"];

    // TODO: Change this to borrow instead of move
    for item in &items {  // YOUR FIX HERE (added &)
        println!("Got: {}", item);
    }

    println!("Total: {} items", items.len());
}

// ============================================================================
// PRACTICE 4: Capture returned ownership
//
// BROKEN VERSION:
//     let msg = String::from("Hello");
//     append_exclaim(msg);          // msg moves, return IGNORED
//     println!("Modified: {}", msg); // ERROR: msg no longer valid!
//
// YOUR TASK: Capture the returned String
// ============================================================================
fn practice_4() {
    println!("--- Practice 4: Return Ownership ---");

    let msg = String::from("Hello");
    // TODO: The function returns ownership - capture it!
    let msg = append_exclaim(msg);  // YOUR FIX HERE (reassign to msg)

    println!("Modified: {}", msg);
}

fn append_exclaim(mut s: String) -> String {
    s.push('!');
    s  // Returns ownership of the modified String
}
