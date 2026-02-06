fn main() {
    println!("Borrowing Exercise");

    let mut s = String::from("hello");

    // TODO: Fix the borrowing issues in the following code
    let r1 = &s;
    let r2 = &s;
    println!("r1: {}, r2: {}", r1, r2);

    // This causes an error - fix it!
    let r3 = &mut s;
    println!("r3: {}", r3);

    // TODO: Create a function that takes an immutable reference
    let len = string_length(&s);
    println!("Length of '{}': {}", s, len);

    // TODO: Create a function that takes a mutable reference
    append_world(&mut s);
    println!("After append: {}", s);

    // TODO: Fix the dangling reference issue
    let reference_to_nothing = dangling_reference();
    println!("Reference: {}", reference_to_nothing);
}

// TODO: Implement this function
fn string_length(s: &String) -> usize {
    // Return the length of the string without taking ownership
    0
}

// TODO: Implement this function
fn append_world(s: &mut String) {
    // Append " world" to the string
}

// TODO: Fix this function to avoid dangling reference
fn dangling_reference() -> &String {
    let s = String::from("Hello");
    &s // This will cause a dangling reference!
}

// Challenge: Implement a function that returns the longer of two string slices
fn longer_string<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    // Return the longer string slice
    // Think about lifetime annotations!
    ""
}
