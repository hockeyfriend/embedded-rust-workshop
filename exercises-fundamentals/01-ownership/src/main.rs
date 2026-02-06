fn main() {
    println!("Ownership Exercise");

    let s1 = String::from("Hello");
    let s2 = s1;

    // TODO: Fix the error below by understanding ownership
    println!("s1: {}", s1);
    println!("s2: {}", s2);

    let message = String::from("Hello, workshop!");
    // TODO: Fix the ownership issues below
    let greeting = extract_greeting(message);
    println!("Original message: {}", message);
    println!("Extracted greeting: {}", greeting);

    // Challenge: Make this code compile without cloning
    let vec1 = vec![1, 2, 3];
    let vec2 = vec1;
    let sum = calculate_sum(&vec2);
    println!("Sum: {}", sum);
    //println!("Original vector: {:?}", vec1); // This should work after fixing
}

// TODO: Implement this function
fn calculate_sum(numbers: &Vec<i32>) -> i32 {
    // Implement sum calculation without taking ownership
    0
}

fn extract_greeting(text: String) -> String {
    // TODO: Extract just the first word and return it
    // Also return the original string somehow
    String::from("Hello") // Placeholder
}

fn takes_ownership(s: String) {
    println!("String: {}", s);
}

fn gives_ownership() -> String {
    // Return a new String
    String::from("Returned value")
}
