// BORROWING PRACTICE - References & the Borrow Checker
// =====================================================
// Run: cargo run --bin borrowing_practice
//
// Each function shows a BROKEN VERSION in comments.
// The fix is provided - study WHY it works!

fn main() {
    println!("=== Borrowing Practice ===\n");

    practice_1();
    practice_2();
    practice_3();
    practice_4();
    practice_5();
    practice_6();

    println!("\n=== All practices complete! ===");
}

// ============================================================================
// PRACTICE 1: Basic Immutable Reference
//
// BROKEN VERSION:
//     fn get_length(s: String) -> usize { s.len() }
//
//     let s = String::from("hello");
//     let len = get_length(s);        // s MOVES into function
//     println!("{} is {} chars", s, len);  // ERROR: s was moved!
//
// FIX: Use a reference (&String) to BORROW instead of taking ownership
// ============================================================================
fn practice_1() {
    println!("--- Practice 1: Immutable Reference ---");

    let s = String::from("hello");
    let len = get_length(&s);  // Pass a REFERENCE

    println!("'{}' is {} chars", s, len);  // s still valid!
}

fn get_length(s: &String) -> usize {  // Takes a reference, not ownership
    s.len()
}

// ============================================================================
// PRACTICE 2: Mutable Reference
//
// BROKEN VERSION:
//     fn add_exclaim(s: &String) {
//         s.push_str("!");  // ERROR: cannot borrow as mutable
//     }
//
// FIX: Use &mut to allow modification
// ============================================================================
fn practice_2() {
    println!("--- Practice 2: Mutable Reference ---");

    let mut s = String::from("hello");  // Must be declared mut!
    add_exclaim(&mut s);  // Pass a MUTABLE reference

    println!("Modified: {}", s);
}

fn add_exclaim(s: &mut String) {  // Takes a mutable reference
    s.push_str("!");
}

// ============================================================================
// PRACTICE 3: Multiple Immutable References (OK!)
//
// This is ALLOWED - multiple readers are safe
// ============================================================================
fn practice_3() {
    println!("--- Practice 3: Multiple Immutable Refs ---");

    let s = String::from("hello");

    let r1 = &s;  // First immutable borrow
    let r2 = &s;  // Second immutable borrow - OK!
    let r3 = &s;  // Third immutable borrow - still OK!

    println!("r1={}, r2={}, r3={}", r1, r2, r3);
}

// ============================================================================
// PRACTICE 4: The Conflict - Mutable + Immutable
//
// BROKEN VERSION:
//     let mut s = String::from("hello");
//     let r1 = &s;          // immutable borrow
//     let r2 = &mut s;      // ERROR: mutable borrow while immutable exists
//     println!("{}", r1);
//
// FIX: Finish using immutable refs BEFORE creating mutable ref
// ============================================================================
fn practice_4() {
    println!("--- Practice 4: Avoiding Conflicts ---");

    let mut s = String::from("hello");

    // Immutable borrows
    let r1 = &s;
    let r2 = &s;
    println!("Before: r1={}, r2={}", r1, r2);
    // r1 and r2 are no longer used after this point (NLL kicks in)

    // NOW we can create a mutable reference
    let r3 = &mut s;
    r3.push_str(" world");
    println!("After: {}", r3);
}

// ============================================================================
// PRACTICE 5: Only One Mutable Reference at a Time
//
// BROKEN VERSION:
//     let mut s = String::from("hello");
//     let r1 = &mut s;
//     let r2 = &mut s;  // ERROR: second mutable borrow
//     println!("{} {}", r1, r2);
//
// FIX: Use scopes OR finish using r1 before creating r2
// ============================================================================
fn practice_5() {
    println!("--- Practice 5: One Mutable Ref at a Time ---");

    let mut s = String::from("hello");

    // Option A: Use scopes
    {
        let r1 = &mut s;
        r1.push_str(" world");
        println!("r1: {}", r1);
    }  // r1 goes out of scope here

    // Now we can create another mutable reference
    {
        let r2 = &mut s;
        r2.push_str("!");
        println!("r2: {}", r2);
    }

    println!("Final: {}", s);
}

// ============================================================================
// PRACTICE 6: References in Structs (Preview of Lifetimes)
//
// This works because we're using owned Strings, not references.
// (References in structs require LIFETIMES - Chapter 10 topic)
// ============================================================================
fn practice_6() {
    println!("--- Practice 6: Passing References to Functions ---");

    let s1 = String::from("hello");
    let s2 = String::from("wonderful world");

    let longest = get_longest(&s1, &s2);
    println!("Longest: {}", longest);
}

// Returns a reference to the longer string
// Note: This requires lifetime annotations (simplified here)
fn get_longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() { s1 } else { s2 }
}
