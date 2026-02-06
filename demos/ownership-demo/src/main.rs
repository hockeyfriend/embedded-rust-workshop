fn main() {
    println!("=== Ownership Demo ===\n");
    
    // Demo 1: Basic ownership transfer
    println!("1. Basic Ownership Transfer:");
    let s1 = String::from("Hello");
    let s2 = s1; // Move ownership
    println!("s2: {}", s2);
    // println!("s1: {}", s1); // This would cause a compile error!
    println!("✓ Ownership moved from s1 to s2\n");
    
    // Demo 2: Copy vs Clone
    println!("2. Copy vs Clone:");
    let x = 5;
    let y = x; // Copy (i32 implements Copy)
    println!("x: {}, y: {}", x, y); // Both are valid
    
    let s3 = String::from("World");
    let s4 = s3.clone(); // Explicit clone
    println!("s3: {}, s4: {}", s3, s4); // Both are valid
    println!("✓ i32 copies, String needs explicit clone\n");
    
    // Demo 3: Functions and ownership
    println!("3. Functions and Ownership:");
    let s = String::from("Function demo");
    takes_ownership(s.clone());
    println!("Still have s: {}", s); // Only cloned version was moved
    
    let returned_string = gives_ownership();
    println!("Got ownership of: {}", returned_string);
    println!("✓ Functions can take and give ownership\n");
    
    // Demo 4: Multiple ownership transfer
    println!("4. Multiple Ownership Transfer:");
    let mut vec = vec![1, 2, 3];
    println!("Original vec: {:?}", vec);
    
    let sum = calculate_sum_and_return(vec);
    println!("Sum: {}, but vec is no longer accessible", sum);
    // println!("vec: {:?}", vec); // This would fail!
    
    let vec2 = vec![4, 5, 6];
    let (sum2, returned_vec) = calculate_sum_keep(vec2);
    println!("Sum: {}, and we still have vec: {:?}", sum2, returned_vec);
    println!("✓ Demonstrating how to return ownership\n");
    
    // Demo 5: Ownership rules in practice
    println!("5. Ownership Rules in Practice:");
    
    let data = String::from("Important data");
    let processor = DataProcessor::new(data);
    processor.process();
    // Original data string is no longer accessible here
    println!("✓ Data ownership transferred to DataProcessor\n");
}

fn takes_ownership(some_string: String) {
    println!("Function received: {}", some_string);
}

fn gives_ownership() -> String {
    let some_string = String::from("Hello from function");
    some_string // Return ownership
}

fn calculate_sum_and_return(numbers: Vec<i32>) -> i32 {
    numbers.iter().sum() // Takes ownership but doesn't return it
}

fn calculate_sum_keep(numbers: Vec<i32>) -> (i32, Vec<i32>) {
    let sum = numbers.iter().sum();
    (sum, numbers) // Return both sum and original vector
}

struct DataProcessor {
    data: String,
}

impl DataProcessor {
    fn new(data: String) -> Self {
        DataProcessor { data }
    }
    
    fn process(&self) {
        println!("Processing: {}", self.data);
    }
}