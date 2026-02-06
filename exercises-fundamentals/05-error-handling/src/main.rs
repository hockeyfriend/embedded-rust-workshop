fn main() {
    println!("Error Handling Exercise");

    // TODO: Handle Option types
    let numbers = vec![10, 20, 30];
    let index = 1;

    match get_element(&numbers, index) {
        Some(value) => println!("Found value: {}", value),
        None => println!("Index out of bounds"),
    }

    // TODO: Handle Result types
    let result = divide_numbers(10, 2);
    match result {
        //
    }

    // TODO: Use unwrap_or and unwrap_or_else
    let safe_value = get_element(&numbers, 5);
    println!("Safe value: {}", safe_value);

    // TODO: Use map and and_then
    let doubled = get_element(&numbers, index).map(|x| x * 2);
    println!("Doubled: {:?}", doubled);

    // TODO: Use ? operator in a function
    match complex_calculation(10, 2, 1) {
        Ok(result) => println!("Complex calculation: {}", result),
        Err(e) => println!("Error in calculation: {}", e),
    }
}

// TODO: Implement function returning Option
fn get_element(vec: &Vec<i32>, index: usize) -> Option<&i32> {
    // Return element at index or None if out of bounds
}

// TODO: Implement function returning Result
fn divide_numbers(a: i32, b: i32) -> Result<i32, String> {
    // Return division result or error if division by zero
}

// TODO: Implement function using ? operator
fn complex_calculation(a: i32, b: i32, index: usize) -> Result<i32, String> {
    // 1. Divide a by b
    // 2. Get element at index from vec [result, result*2, result*3]
    // 3. Return the element multiplied by 2
    // Use ? operator to handle errors
}

// TODO: Define custom error type
#[derive(Debug)]
enum ValidationError {
    EmptyInput,
    TooShort,
    NotNumeric,
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationError::EmptyInput => write!(f, "Input cannot be empty"),
            ValidationError::TooShort => write!(f, "Input must be at least 3 characters"),
            ValidationError::NotNumeric => write!(f, "Input must contain only numbers"),
        }
    }
}

// TODO: Implement validation function
fn validate_user_input(input: &str) -> Result<(), ValidationError> {
    // Validate that input:
    // 1. Is not empty
    // 2. Is at least 3 characters long
    // 3. Contains only numeric characters
}
