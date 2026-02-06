fn main() {
    let mut data = String::from("Rust Workshop");
    // TODO: Fix borrowing issues
    let word = extract_first_word(&data);
    let modified = append_exclamation(&mut data);
    println!("First word: {}", word);
    println!("Modified: {}", modified);
    println!("Original: {}", data); // This should work!
                                    // TODO: Fix the reference issue
    let numbers = vec![10, 20, 30, 40];
    let sum = sum_first_half(&numbers);
    let max = find_max(&numbers);
    println!("Sum: {}, Max: {}", sum, max);
}

fn extract_first_word(text: &String) -> &str {
    // TODO: Extract first word without taking ownership
    // Handle edge cases
    "" // Placeholder
}

fn append_exclamation(text: &mut String) -> String {
    // TODO: Append "!" and return the modified string
    // Don't take ownership
    String::new() // Placeholder
}

fn sum_first_half(nums: &Vec<i32>) -> i32 {
    // TODO: Sum first half of the vector
    0 // Placeholder
}

fn find_max(nums: &Vec<i32>) -> i32 {
    // TODO: Find maximum value
    0 // Placeholder
}
