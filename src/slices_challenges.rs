// SLICES CHALLENGES - Master String and Array Slices!
// ====================================================
// Run: cargo run --bin slices_challenges
//
// Instructions:
// 1. Set CURRENT_CHALLENGE to the challenge you want to attempt
// 2. Compile and read the error message carefully
// 3. Fix the code
// 4. Move to the next challenge

const CURRENT_CHALLENGE: u8 = 1;

fn main() {
    println!("=== Slices Challenges ===\n");

    match CURRENT_CHALLENGE {
        0 => println!("Set CURRENT_CHALLENGE to 1-5 to begin!"),
        1 => challenge_1(),
        2 => challenge_2(),
        3 => challenge_3(),
        4 => challenge_4(),
        5 => challenge_5(),
        _ => println!("Invalid challenge!"),
    }
}

// ============================================================================
// CHALLENGE 1: Basic String Slice
// Task: Extract the first word from the string using a slice
// Hint: Use &s[start..end] syntax
// ============================================================================
fn challenge_1() {
    println!("--- Challenge 1: Extract First Word ---");

    let s = String::from("hello world");

    // TODO: Create a slice containing just "hello" (indices 0-4)
    let first = &s[0..5]; // BROKEN: Replace with correct slice syntax

    println!("First word: {}", first);
    assert_eq!(first, "hello");
    println!("Challenge 1 PASSED!");
}

// ============================================================================
// CHALLENGE 2: Slice Shortcuts
// Task: Use slice shorthand syntax
// Hint: [..n] means from start, [n..] means to end, [..] means all
// ============================================================================
fn challenge_2() {
    println!("--- Challenge 2: Slice Shortcuts ---");

    let s = String::from("rustacean");

    // TODO: Fix these slices using shorthand syntax
    let first_four = &s[0..4];  // BROKEN: Use shorthand for "from start"
    let last_five = &s[4..9];   // BROKEN: Use shorthand for "to end"
    let whole = &s[0..9];       // BROKEN: Use shorthand for "entire string"

    println!("First four: {}", first_four);   // should be "rust"
    println!("Last five: {}", last_five);     // should be "acean"
    println!("Whole: {}", whole);             // should be "rustacean"

    // Uncomment these asserts after fixing:
    // assert_eq!(first_four, "rust");
    // assert_eq!(last_five, "acean");
    // assert_eq!(whole, "rustacean");

    println!("Challenge 2 PASSED!");
}

// ============================================================================
// CHALLENGE 3: Function Taking &str
// Task: Fix the function signature to accept both String and &str
// Hint: Use &str instead of &String for flexibility
// ============================================================================
fn challenge_3() {
    println!("--- Challenge 3: Flexible Function Parameter ---");

    let owned = String::from("hello world");
    let literal = "goodbye world";

    // Both should work with the same function!
    let word1 = get_first_word(&owned);
    let word2 = get_first_word(literal);  // BROKEN: won't compile with &String

    println!("Word 1: {}", word1);
    println!("Word 2: {}", word2);
    println!("Challenge 3 PASSED!");
}

// BROKEN: Change &String to &str to accept both String refs and string literals
fn get_first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    &s[..]
}

// ============================================================================
// CHALLENGE 4: Array Slices
// Task: Work with slices of arrays and vectors
// Hint: Same syntax as string slices: &arr[start..end]
// ============================================================================
fn challenge_4() {
    println!("--- Challenge 4: Array Slices ---");

    let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // TODO: Create slices for:
    let first_three = &numbers[..0];    // BROKEN: should be [1, 2, 3]
    let middle = &numbers[..0];         // BROKEN: should be [4, 5, 6, 7]
    let last_two = &numbers[..0];       // BROKEN: should be [9, 10]

    println!("First three: {:?}", first_three);
    println!("Middle: {:?}", middle);
    println!("Last two: {:?}", last_two);

    // Uncomment after fixing:
    // assert_eq!(first_three, &[1, 2, 3]);
    // assert_eq!(middle, &[4, 5, 6, 7]);
    // assert_eq!(last_two, &[9, 10]);

    println!("Challenge 4 PASSED!");
}

// ============================================================================
// CHALLENGE 5: Slice Safety - The Compiler Protects You!
// Task: Understand why slices prevent bugs
// This shows how slices stay connected to their source
// ============================================================================
fn challenge_5() {
    println!("--- Challenge 5: Slice Safety ---");

    let mut s = String::from("hello world");

    let word = first_word_safe(&s);  // immutable borrow via slice
    
    println!("The first word is: {}", word);
    // BROKEN: This line causes an error - why?
    // Hint: We have an immutable borrow (word), can't mutate s
    s.clear();  // mutable borrow - clears the string

    // This would be a bug without the borrow checker!
    // 'word' would point to invalid memory

    println!("Challenge 5 PASSED!");
}

fn first_word_safe(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}
